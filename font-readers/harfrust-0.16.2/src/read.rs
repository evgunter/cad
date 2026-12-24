//! From a font and a text to a line of glyphs.

use std::ops::Range;

use skrifa::raw::TableProvider;
use skrifa::{FontRef, MetadataProvider};

use crate::answer::{Glyph, Line, Refusal};
use crate::library::{self, Set, Shaper};
use crate::outline::{self, FINEST, Fault, Outlines, sum, units};
use crate::request::Request;
use crate::text;

pub(crate) fn read(Request { font: bytes, text }: Request<'_>) -> Result<Line, Refusal> {
    if bytes.starts_with(b"ttcf") {
        return Err(Refusal::Collection);
    }
    let font = FontRef::new(bytes).map_err(|_| Refusal::NotAFont)?;
    let units_per_em = font.head().map_or(0, |head| head.units_per_em());
    let shaper = Shaper::new(bytes).ok_or(Refusal::NotAFont)?;
    if units_per_em == 0 {
        return Err(Refusal::NotAFont);
    }
    let leftwards = text::runs_leftwards(text)?;
    let own = Own {
        outlines: Outlines::new(&font, units_per_em),
        font,
        text,
    };

    let mut runs = library::scripts(text);
    if leftwards {
        runs.reverse();
    }
    let mut sets = vec![];
    for run in runs {
        // A run can give none, where the font's rules take its letters out.
        let set = shaper.shape(text, run, leftwards);
        sets.extend(set.ok_or(Refusal::LibraryLimit)?);
    }
    let from = letters(text.len(), &sets);
    let gone = sets.iter().zip(&from).filter(|(set, _)| set.glyph == 0);
    if let Some((_, from)) = gone.min_by_key(|(_, from)| from.start) {
        return Err(own.missing(from.clone()));
    }
    let glyphs = place(&own, &sets, from)?;
    all_show(&own, &sets, &glyphs)?;
    Ok(Line {
        units_per_em: units_per_em.into(),
        capital_height: capital_height(&own),
        glyphs,
    })
}

/// The letters that each glyph came from: from where its own start to where
/// the next letter that has a glyph does. So a letter with none is in the
/// range of the one before it, and the ranges cover the text.
fn letters(end: usize, sets: &[Set]) -> Vec<Range<usize>> {
    let mut starts: Vec<usize> = sets.iter().map(|set| set.at).collect();
    starts.sort_unstable();
    starts.dedup();
    let letters = |set: &Set| {
        let after = starts.partition_point(|&start| start <= set.at);
        let start = if after == 1 { 0 } else { set.at };
        start..starts.get(after).copied().unwrap_or(end)
    };
    sets.iter().map(letters).collect()
}

fn place(own: &Own<'_>, sets: &[Set], from: Vec<Range<usize>>) -> Result<Vec<Glyph>, Refusal> {
    let mut pen = [0, 0];
    let place = |(set, from): (&Set, Range<usize>)| {
        let glyph = set.glyph;
        let contours = own.outlines.outline(glyph).map_err(|fault| match fault {
            Fault::None => Refusal::NoOutline {
                glyph,
                from: from.clone(),
            },
            Fault::Number => Refusal::NumberDoesNotFit {
                glyph,
                from: from.clone(),
            },
        })?;
        let add = |a: [i64; 2], b: [i32; 2]| {
            let [x, y] = b.map(units);
            Some([sum(a[0], x?)?, sum(a[1], y?)?])
        };
        let placed = add(pen, set.shift).zip(add(pen, set.advance));
        let ((place, end), advance) =
            placed
                .zip(add([0, 0], set.advance))
                .ok_or_else(|| Refusal::NumberDoesNotFit {
                    glyph,
                    from: from.clone(),
                })?;
        pen = end;
        Ok(Glyph {
            glyph,
            from,
            place,
            advance,
            contours,
        })
    };
    sets.iter().zip(from).map(place).collect()
}

/// Refuses where the font has no shape to give for a letter that should show.
///
/// What a font's own rule leaves blank is what the font says, and stands: the
/// first glyphs of an arrow that `->` makes, whose ink is all in the last. So
/// a blank refuses where it is a letter's own glyph, where the letter's own
/// glyph is blank as well, and where it stands for several letters at once
/// with nothing beside it that could be drawn for them.
fn all_show(own: &Own<'_>, sets: &[Set], glyphs: &[Glyph]) -> Result<(), Refusal> {
    let shows: Vec<bool> = glyphs.iter().map(|g| outline::shows(&g.contours)).collect();
    let one_letter = |left: usize| glyphs[left].from == glyphs[left + 1].from;
    // Each glyph says it of the letters before it in the text, which stand to
    // its right in text that runs leftwards.
    let joined = |left: usize| {
        let after = glyphs[left].from.start < glyphs[left + 1].from.start;
        one_letter(left) || sets[left + usize::from(after)].joined
    };
    // Whether a glyph shows that is linked to the one `at`, by one or more.
    let shown = |at: usize, linked: &dyn Fn(usize) -> bool| {
        let left = (0..at).rev().take_while(|&left| linked(left));
        let right = (at..glyphs.len() - 1).take_while(|&left| linked(left));
        left.chain(right.map(|left| left + 1)).any(|at| shows[at])
    };
    for (at, glyph) in glyphs.iter().enumerate().filter(|&(at, _)| !shows[at]) {
        let letters: Vec<char> = own.shown(&glyph.from).collect();
        let itself = |&c: &char| own.glyph(c) == Some(glyph.glyph);
        let no_shape = letters.iter().any(itself)
            || (!letters.is_empty() && !shown(at, &one_letter))
                && (letters.iter().any(|&c| own.is_blank(c))
                    || letters.len() > 1 && !shown(at, &joined));
        if no_shape {
            return Err(Refusal::LeavesNothing {
                from: glyph.from.clone(),
            });
        }
    }
    Ok(())
}

/// What the font has for each character of the text by itself.
struct Own<'a> {
    font: FontRef<'a>,
    outlines: Outlines<'a>,
    text: &'a str,
}

impl Own<'_> {
    /// The glyph that the font's character map gives.
    fn glyph(&self, c: char) -> Option<u32> {
        let glyph = self.font.charmap().map(c)?.to_u32();
        (glyph != 0).then_some(glyph)
    }

    /// Whether the font has a glyph for the character, and no shape in it.
    fn is_blank(&self, c: char) -> bool {
        let outline = |glyph| self.outlines.outline(glyph);
        self.glyph(c)
            .is_some_and(|glyph| !outline(glyph).is_ok_and(|outline| outline::shows(&outline)))
    }

    /// The characters there that should show.
    fn shown(&self, from: &Range<usize>) -> impl Iterator<Item = char> {
        let letters = self.text[from.clone()].chars();
        letters.filter(|&c| text::shows(c))
    }

    /// The character that the font does not have, where shaping `from` gave
    /// the glyph that stands for a missing one.
    fn missing(&self, from: Range<usize>) -> Refusal {
        let mut letters = self.text[from.clone()].char_indices();
        let first = letters.clone().next();
        let lacks = |&(_, c): &(usize, char)| text::shows(c) && self.glyph(c).is_none();
        match letters.find(lacks).or(first) {
            Some((at, character)) => Refusal::NoCharacter {
                character,
                at: from.start + at,
            },
            None => Refusal::LeavesNothing { from },
        }
    }
}

/// What the font states, or the top of its `H` where it states nothing.
fn capital_height(own: &Own<'_>) -> Option<i64> {
    let stated = own.font.os2().ok().and_then(|os2| os2.s_cap_height());
    if let Some(height) = stated.filter(|&height| height > 0) {
        return units(height.into());
    }
    let contours = own.outlines.outline(own.glyph('H')?).ok()?;
    let ends = contours
        .iter()
        .flat_map(|contour| &contour.segments)
        .filter_map(|s| s.last());
    // Past 2^20 units it would not fit every fraction, and is no height.
    ends.map(|&[_, y]| y)
        .max()
        .filter(|top| (1..1 << (FINEST + 20)).contains(top))
}
