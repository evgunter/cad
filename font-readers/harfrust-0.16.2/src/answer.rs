//! What a reader says, and the record that says it.

use std::ops::Range;

use crate::outline::{Contour, FINEST};

/// Its numbers, like every number outside [`line()`], count 2^-32 of a font
/// unit.
pub(crate) struct Line {
    pub(crate) units_per_em: u32,
    pub(crate) capital_height: Option<i64>,
    pub(crate) glyphs: Vec<Glyph>,
}

pub(crate) struct Glyph {
    pub(crate) glyph: u32,
    pub(crate) from: Range<usize>,
    pub(crate) place: [i64; 2],
    pub(crate) advance: [i64; 2],
    pub(crate) contours: Vec<Contour>,
}

pub(crate) enum Refusal {
    Malformed,
    UnknownField { tag: u32 },
    NotAFont,
    Collection,
    NoCharacter { character: char, at: usize },
    NoOutline { glyph: u32, from: Range<usize> },
    LeavesNothing { from: Range<usize> },
    NumberDoesNotFit { glyph: u32, from: Range<usize> },
    LineBreak { at: usize },
    RunsBothWays { at: usize },
    LibraryLimit,
}

pub(crate) fn refusal(refusal: Refusal) -> Vec<u8> {
    // A request's length is a `u32`, and so is every place in its text.
    let words = match refusal {
        Refusal::Malformed => vec![1],
        Refusal::UnknownField { tag } => vec![2, tag],
        Refusal::NotAFont => vec![3],
        Refusal::Collection => vec![4],
        Refusal::NoCharacter { character, at } => vec![5, character as u32, at as u32],
        Refusal::NoOutline { glyph, from } => vec![6, glyph, from.start as u32, from.end as u32],
        Refusal::LeavesNothing { from } => vec![7, from.start as u32, from.end as u32],
        Refusal::NumberDoesNotFit { glyph, from } => {
            vec![8, glyph, from.start as u32, from.end as u32]
        }
        Refusal::LineBreak { at } => vec![9, at as u32],
        Refusal::RunsBothWays { at } => vec![10, at as u32],
        Refusal::LibraryLimit => vec![11],
    };
    let mut out = Record::default();
    out.field(1, |out| words.iter().for_each(|&word| out.word(word)));
    out.0
}

/// The record of a line, in the coarsest fraction that says every number.
///
/// # Errors
///
/// [`Refusal::NumberDoesNotFit`], for the first glyph with a number that is
/// too large in that fraction.
pub(crate) fn line(line: &Line) -> Result<Vec<u8>, Refusal> {
    let bits = line
        .glyphs
        .iter()
        .flat_map(numbers)
        .chain(line.capital_height)
        .fold(0, |bits, number| bits | number);
    let spare = bits.trailing_zeros().min(FINEST);
    let unfit = |number: i64| (number >> spare).unsigned_abs() >= 1 << 53;
    if let Some(glyph) = line.glyphs.iter().find(|glyph| numbers(glyph).any(unfit)) {
        return Err(Refusal::NumberDoesNotFit {
            glyph: glyph.glyph,
            from: glyph.from.clone(),
        });
    }
    let mut out = Record::default();
    let scaled = |numbers: &[i64]| -> Vec<i64> { numbers.iter().map(|n| n >> spare).collect() };
    out.field(2, |out| out.word(line.units_per_em));
    if let Some(height) = line.capital_height {
        out.field(3, |out| out.numbers(&scaled(&[height])));
    }
    out.field(4, |out| out.word(FINEST - spare));
    out.field(5, |out| {
        out.word(line.glyphs.len() as u32);
        for glyph in &line.glyphs {
            out.word(glyph.glyph);
            out.word(glyph.from.start as u32);
            out.word(glyph.from.end as u32);
            out.numbers(&scaled(&glyph.place));
            out.numbers(&scaled(&glyph.advance));
            out.word(glyph.contours.len() as u32);
            for contour in &glyph.contours {
                out.numbers(&scaled(&contour.start));
                out.word(contour.segments.len() as u32);
                for segment in &contour.segments {
                    out.word(segment.len() as u32);
                    out.numbers(&scaled(segment.as_flattened()));
                }
            }
        }
    });
    Ok(out.0)
}

fn numbers(glyph: &Glyph) -> impl Iterator<Item = i64> {
    let points = glyph.contours.iter().flat_map(|contour| {
        let ends = contour.segments.iter().flatten();
        std::iter::once(&contour.start).chain(ends)
    });
    [&glyph.place, &glyph.advance]
        .into_iter()
        .chain(points)
        .flatten()
        .copied()
}

#[derive(Default)]
struct Record(Vec<u8>);

impl Record {
    fn word(&mut self, word: u32) {
        self.0.extend(word.to_le_bytes());
    }

    fn numbers(&mut self, numbers: &[i64]) {
        numbers
            .iter()
            .for_each(|number| self.0.extend(number.to_le_bytes()));
    }

    fn field(&mut self, tag: u32, write: impl FnOnce(&mut Self)) {
        let mut field = Record::default();
        write(&mut field);
        self.word(tag);
        self.word(field.0.len() as u32);
        self.0.extend(field.0);
    }
}
