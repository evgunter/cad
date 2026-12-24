//! From a font and a text to a line of glyphs.

use std::ops::Range;

use skrifa::raw::TableProvider;
use skrifa::{FontRef, MetadataProvider};

use crate::answer::{Glyph, Line, Refusal};
use crate::library::{self, Set, Shaper};
use crate::outline::{self, Fault, number, sum};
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
    let mut runs = library::scripts(text);
    if leftwards {
        runs.reverse();
    }
    let (mut glyphs, mut pen) = (vec![], [0, 0]);
    for run in runs {
        let sets = shaper
            .shape(text, run.clone(), leftwards)
            .ok_or(Refusal::LibraryLimit)?;
        set(&font, text, run.1, &sets, &mut pen, &mut glyphs)?;
    }
    Ok(Line {
        units_per_em: units_per_em.into(),
        capital_height: capital_height(&font),
        glyphs,
    })
}

/// Sets one piece's glyphs from `pen` on.
fn set(
    font: &FontRef<'_>,
    text: &str,
    run: Range<usize>,
    sets: &[Set],
    pen: &mut [i64; 2],
    glyphs: &mut Vec<Glyph>,
) -> Result<(), Refusal> {
    let outlines = font.outline_glyphs();
    let first = glyphs.len();
    for (set, from) in sets.iter().zip(letters(run.clone(), sets)) {
        let glyph = set.glyph;
        if glyph == 0 {
            return Err(missing(font, text, from));
        }
        let contours = outline::outline(&outlines, glyph).map_err(|fault| match fault {
            Fault::None => Refusal::NoOutline {
                glyph,
                from: from.clone(),
            },
            Fault::Number => Refusal::NumberDoesNotFit {
                glyph,
                from: from.clone(),
            },
        })?;
        let unfit = || Refusal::NumberDoesNotFit {
            glyph,
            from: from.clone(),
        };
        let add = |a: [i64; 2], b: [i32; 2]| {
            let [x, y] = b.map(|units| number(units.into()));
            Some([sum(a[0], x?)?, sum(a[1], y?)?])
        };
        let place = add(*pen, set.shift).ok_or_else(unfit)?;
        *pen = add(*pen, set.advance).ok_or_else(unfit)?;
        let advance = add([0, 0], set.advance).ok_or_else(unfit)?;
        glyphs.push(Glyph {
            glyph,
            from,
            place,
            advance,
            contours,
        });
    }
    all_show(font, text, run, sets, &glyphs[first..])
}

/// The letters that each glyph came from: from where its own start to where
/// the next letter of the piece does.
fn letters(run: Range<usize>, sets: &[Set]) -> impl Iterator<Item = Range<usize>> {
    let mut starts: Vec<usize> = sets.iter().map(|set| set.at).collect();
    starts.sort_unstable();
    starts.dedup();
    sets.iter().map(move |set| {
        let after = starts.partition_point(|&start| start <= set.at);
        // What stands before the first glyph's letter went into it.
        let start = if after <= 1 { run.start } else { set.at };
        start..starts.get(after).copied().unwrap_or(run.end)
    })
}

/// The character that the font does not have, where shaping `from` gave the
/// glyph that stands for a missing one.
fn missing(font: &FontRef<'_>, text: &str, from: Range<usize>) -> Refusal {
    let mut letters = text[from.clone()].char_indices();
    let has = |c: char| nominal(font, c).is_some();
    let first = letters.clone().next();
    match letters.find(|&(_, c)| text::shows(c) && !has(c)).or(first) {
        Some((at, character)) => Refusal::NoCharacter {
            character,
            at: from.start + at,
        },
        None => Refusal::LeavesNothing { from },
    }
}

fn nominal(font: &FontRef<'_>, c: char) -> Option<u32> {
    let glyph = font.charmap().map(c)?.to_u32();
    (glyph != 0).then_some(glyph)
}

/// Refuses where a letter that should show leaves nothing.
///
/// A blank glyph is not always that. A letter can be set in several glyphs,
/// one of them blank. And a font for programs draws `->` as one arrow in the
/// second glyph and blanks the first, so a blank may stand where a glyph that
/// it is joined to has its ink. A letter's own glyph is neither.
fn all_show(
    font: &FontRef<'_>,
    text: &str,
    run: Range<usize>,
    sets: &[Set],
    glyphs: &[Glyph],
) -> Result<(), Refusal> {
    let shown = |from: &Range<usize>| text[from.clone()].chars().filter(|&c| text::shows(c));
    if glyphs.is_empty() && shown(&run).next().is_some() {
        return Err(Refusal::LeavesNothing { from: run });
    }
    // Each says it of the letters before it in the text, which stand to its
    // right in text that runs leftwards.
    let joined = |left: usize| {
        let (a, b) = (&glyphs[left].from, &glyphs[left + 1].from);
        a == b || sets[if a.start < b.start { left + 1 } else { left }].joined
    };
    for (at, glyph) in glyphs.iter().enumerate() {
        if !glyph.contours.is_empty() || shown(&glyph.from).next().is_none() {
            continue;
        }
        let own = shown(&glyph.from).any(|c| nominal(font, c) == Some(glyph.glyph));
        let first = (0..at).rev().take_while(|&left| joined(left)).last();
        let last = (at..glyphs.len() - 1)
            .take_while(|&left| joined(left))
            .last();
        let around = &glyphs[first.unwrap_or(at)..=last.map_or(at, |left| left + 1)];
        let excused = |other: &Glyph| {
            !other.contours.is_empty() && (other.from == glyph.from || inks(other, glyph))
        };
        if own || !around.iter().any(excused) {
            return Err(Refusal::LeavesNothing {
                from: glyph.from.clone(),
            });
        }
    }
    Ok(())
}

/// Whether `inked` reaches over a quarter of the width that `blank` takes. In
/// a thin font an arrow reaches over less than half, and the stroke that joins
/// one Arabic letter to the next reaches over less than a tenth.
fn inks(inked: &Glyph, blank: &Glyph) -> bool {
    let points = inked
        .contours
        .iter()
        .flat_map(|contour| &contour.segments)
        .flatten();
    let across = points.map(|&[x, _]| inked.place[0].saturating_add(x));
    let (low, high) = across.fold((i64::MAX, i64::MIN), |(low, high), x| {
        (low.min(x), high.max(x))
    });
    let ends = [
        blank.place[0],
        blank.place[0].saturating_add(blank.advance[0]),
    ];
    let (left, right) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
    let over = high.min(right).saturating_sub(low.max(left));
    over >= 0 && over >= (right - left) / 4
}

/// What the font states, or the top of its `H` where it states nothing.
fn capital_height(font: &FontRef<'_>) -> Option<i64> {
    let stated = font.os2().ok().and_then(|os2| os2.s_cap_height());
    if let Some(height) = stated.filter(|&height| height > 0) {
        return number(height.into());
    }
    let contours = outline::outline(&font.outline_glyphs(), nominal(font, 'H')?).ok()?;
    let ends = contours
        .iter()
        .flat_map(|contour| &contour.segments)
        .filter_map(|s| s.last());
    ends.map(|&[_, y]| y).max().filter(|&top| top > 0)
}
