//! A reader's answer, held to the form that `font-readers/CALL.md` gives it.
//! What departs from that is [`Refusal::Broken`].

use std::ops::Range;

use crate::{Contour, Glyph, Line, Refusal, Segment};

const REFUSAL: u32 = 1;
const UNITS_PER_EM: u32 = 2;
const CAPITAL_HEIGHT: u32 = 3;
const FRACTION: u32 = 4;
const GLYPHS: u32 = 5;

pub(crate) fn read(answer: &[u8], text: &str) -> Result<Line, Refusal> {
    line(answer, text).unwrap_or(Err(Refusal::Broken {
        what: "its answer is not what the call says",
    }))
}

fn line(answer: &[u8], text: &str) -> Option<Result<Line, Refusal>> {
    let read = |rest, unit| Reader { rest, text, unit };
    let mut fields = read(answer, 1.0);
    let mut found = [None; 5];
    let mut last = 0;
    while !fields.rest.is_empty() {
        let (tag, len) = (fields.word()?, fields.word()?);
        if tag <= last {
            return None;
        }
        let field = fields.bytes(len as usize)?;
        *found.get_mut(tag as usize - 1)? = Some(field);
        last = tag;
    }
    let field = |tag: u32| found[tag as usize - 1];
    if let Some(refusal) = field(REFUSAL) {
        let alone = answer.len() == refusal.len() + 8;
        return alone.then_some(Err(read(refusal, 1.0).all(Reader::refusal)?));
    }
    let units_per_em = read(field(UNITS_PER_EM)?, 1.0).all(Reader::word)?;
    let fraction = read(field(FRACTION)?, 1.0).all(Reader::word)?;
    if units_per_em == 0 || fraction > 32 {
        return None;
    }
    let unit = 1.0 / (1u64 << fraction) as f64;
    let capital_height = match field(CAPITAL_HEIGHT) {
        None => None,
        Some(height) => {
            let height = read(height, unit).all(Reader::number)?;
            Some(height).filter(|&height| height > 0.0).map(Some)?
        }
    };
    let glyphs = read(field(GLYPHS)?, unit).all(|glyphs| glyphs.list(Reader::glyph))?;
    if !cover(&glyphs, text) {
        return None;
    }
    Some(Ok(Line {
        units_per_em,
        capital_height,
        glyphs,
    }))
}

/// The characters that the call names as line breaks.
fn breaks_line(c: char) -> bool {
    matches!(c, '\u{a}'..='\u{d}' | '\u{1c}'..='\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Whether the glyphs' letters cover the text, each range the same as the one
/// before it or next to it, one way all along the line. That holds of text
/// that runs one way, and every reader that is listed refuses the rest. Where
/// no letter gave a glyph there is nothing to cover.
fn cover(glyphs: &[Glyph], text: &str) -> bool {
    let mut from: Vec<_> = glyphs.iter().map(|glyph| &glyph.from).collect();
    if from.first().is_some_and(|first| first.start != 0) {
        from.reverse();
    }
    let mut last = &(0..0);
    let follows = from.iter().all(|&next| {
        let follows = next == last || next.start == last.end;
        last = next;
        follows
    });
    glyphs.is_empty() || follows && last.end == text.len()
}

struct Reader<'a> {
    rest: &'a [u8],
    text: &'a str,
    /// What a number counts, in the font's units.
    unit: f64,
}

impl<'a> Reader<'a> {
    /// What `read` makes of the field, which has to be all of it.
    fn all<T>(mut self, read: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        read(&mut self).filter(|_| self.rest.is_empty())
    }

    fn bytes(&mut self, len: usize) -> Option<&'a [u8]> {
        let (bytes, rest) = self.rest.split_at_checked(len)?;
        self.rest = rest;
        Some(bytes)
    }

    fn word(&mut self) -> Option<u32> {
        let (word, rest) = self.rest.split_first_chunk()?;
        self.rest = rest;
        Some(u32::from_le_bytes(*word))
    }

    /// Exact: the count is under 2^53 and the unit is a power of two.
    fn number(&mut self) -> Option<f64> {
        let (count, rest) = self.rest.split_first_chunk()?;
        self.rest = rest;
        let count = i64::from_le_bytes(*count);
        (count.unsigned_abs() < 1 << 53).then_some(count as f64 * self.unit)
    }

    fn point(&mut self) -> Option<[f64; 2]> {
        Some([self.number()?, self.number()?])
    }

    fn points<const N: usize>(&mut self) -> Option<[[f64; 2]; N]> {
        let mut points = [[0.0; 2]; N];
        for point in &mut points {
            *point = self.point()?;
        }
        Some(points)
    }

    /// A count, and that many. Nothing is set aside for the count before the
    /// items are there.
    fn list<T>(&mut self, item: impl Fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        (0..self.word()?).map(|_| item(self)).collect()
    }

    /// Some of the text, and not none.
    fn letters(&mut self) -> Option<Range<usize>> {
        let from = self.word()? as usize..self.word()? as usize;
        let letters = self.text.get(from.clone())?;
        (!letters.is_empty()).then_some(from)
    }

    /// A byte of the text that starts a character.
    fn place(&mut self) -> Option<usize> {
        let at = self.word()? as usize;
        self.text.get(at..)?.chars().next().map(|_| at)
    }

    fn glyph(&mut self) -> Option<Glyph> {
        Some(Glyph {
            glyph: self.word()?,
            from: self.letters()?,
            place: self.point()?,
            advance: self.point()?,
            contours: self.list(Self::contour)?,
        })
    }

    fn contour(&mut self) -> Option<Contour> {
        let start = self.point()?;
        let segments = self.list(Self::segment)?;
        let end = match *segments.last()? {
            Segment::Line(end) | Segment::Quadratic([_, end]) | Segment::Cubic([_, _, end]) => end,
        };
        (end == start).then_some(Contour { start, segments })
    }

    fn segment(&mut self) -> Option<Segment> {
        match self.word()? {
            1 => self.point().map(Segment::Line),
            2 => self.points().map(Segment::Quadratic),
            3 => self.points().map(Segment::Cubic),
            _ => None,
        }
    }

    fn refusal(&mut self) -> Option<Refusal> {
        Some(match self.word()? {
            // 1 and 2 say that this crate asked wrongly, and it asks nothing
            // that a published reader does not know.
            3 => Refusal::NotAFont,
            4 => Refusal::Collection,
            5 => {
                let character = char::from_u32(self.word()?)?;
                let at = self.place()?;
                (self.text[at..].starts_with(character))
                    .then_some(Refusal::NoCharacter { character, at })?
            }
            6 => Refusal::NoOutline {
                glyph: self.word()?,
                from: self.letters()?,
            },
            7 => Refusal::LeavesNothing {
                from: self.letters()?,
            },
            8 => Refusal::NumberDoesNotFit {
                glyph: self.word()?,
                from: self.letters()?,
            },
            9 => {
                let at = self.place()?;
                (self.text[at..].starts_with(breaks_line)).then_some(Refusal::LineBreak { at })?
            }
            10 => Refusal::RunsBothWays { at: self.place()? },
            11 => Refusal::LibraryLimit,
            _ => return None,
        })
    }
}
