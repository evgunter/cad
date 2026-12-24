//! What a reader says, and the record that says it.

use std::ops::Range;

use crate::outline::Contour;

/// Every number is a count of 2^-16 of a font unit. A font's outline program
/// can write down no finer number.
pub(crate) const FRACTION: u32 = 16;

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

pub(crate) fn line(line: &Line) -> Vec<u8> {
    let mut out = Record::default();
    out.field(2, |out| out.word(line.units_per_em));
    if let Some(height) = line.capital_height {
        out.field(3, |out| out.numbers(&[height]));
    }
    out.field(4, |out| out.word(FRACTION));
    out.field(5, |out| {
        out.word(line.glyphs.len() as u32);
        for glyph in &line.glyphs {
            out.word(glyph.glyph);
            out.word(glyph.from.start as u32);
            out.word(glyph.from.end as u32);
            out.numbers(&glyph.place);
            out.numbers(&glyph.advance);
            out.word(glyph.contours.len() as u32);
            for contour in &glyph.contours {
                out.numbers(&contour.start);
                out.word(contour.segments.len() as u32);
                for segment in &contour.segments {
                    out.word(segment.len() as u32);
                    segment.iter().for_each(|point| out.numbers(point));
                }
            }
        }
    });
    out.0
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
