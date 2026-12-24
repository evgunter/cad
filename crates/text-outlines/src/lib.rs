//! A font and a string, turned into the outlines of its letters, the same on
//! every machine and in every later version of the kernel.
//!
//! The work is a *reader*'s: a font library built as one WebAssembly file,
//! named by the hash of its bytes. This crate carries the published readers
//! and runs the one that a document names. `README.md` beside this says why,
//! and `font-readers/CALL.md` what a reader is asked and answers.
//!
//! ```
//! let font = include_bytes!("../tests/fonts/Cantarell-Regular.otf");
//! let line = text_outlines::outlines(text_outlines::newest(), font, "R2")?;
//! assert_eq!(line.glyphs.len(), 2);
//! assert_eq!(line.glyphs[1].from, 1..2);
//! // A place is in the font's units; this many of them are one em.
//! assert_eq!(line.units_per_em, 1000);
//! # Ok::<(), text_outlines::Refusal>(())
//! ```

// Every library root carries it (scripts/gates/conic-centre-reads.sh).
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

mod answer;
mod readers;
mod refusal;
mod run;
#[cfg(test)]
mod tests;

use std::ops::Range;

pub use readers::{NotAReaderId, ReaderId, newest, published};
pub use refusal::{Cap, Refusal};

/// A string as one line of glyphs. Every number is in the font's units, need
/// not be a whole one, is exactly what the reader says, and is measured from the line's origin with
/// `x` to the right and `y` up.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// The font's units to an em.
    pub units_per_em: u32,
    /// How tall the font's capitals are, where it says or has an `H`.
    pub capital_height: Option<f64>,
    /// In the order in which they stand from left to right, for text that
    /// runs from right to left too.
    pub glyphs: Vec<Glyph>,
}

/// One glyph where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    /// The font's own number for it.
    pub glyph: u32,
    /// The bytes of the string that it came from. The glyphs of one letter
    /// share them, so this alone does not name a glyph. A glyph that joins
    /// letters has those of all of them, and the glyphs cover the string: a
    /// letter that the font's own rules take out is with the one before it.
    pub from: Range<usize>,
    /// Its origin, with kerning and every shift in it.
    pub place: [f64; 2],
    /// From where the line had got to before it to where it gets after. The
    /// sum over the line is the line's own advance.
    pub advance: [f64; 2],
    /// Its outline, from its own origin. What is inside is where the winding
    /// number of these together is not 0. A space has none, and so has a
    /// letter that the font's own rules leave blank, since the next one is
    /// drawn over its place.
    pub contours: Vec<Contour>,
}

/// A closed outline: its last segment ends at its start.
#[derive(Clone, Debug, PartialEq)]
pub struct Contour {
    /// Where it starts.
    pub start: [f64; 2],
    /// At least one.
    pub segments: Vec<Segment>,
}

/// A Bézier curve from where the one before it ended, as the font states it.
/// Its points can all be one point, and so can a whole contour's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    /// To this point.
    Line([f64; 2]),
    /// By one control point to the last.
    Quadratic([[f64; 2]; 2]),
    /// By two control points to the last.
    Cubic([[f64; 2]; 3]),
}

/// What `reader` makes of `text` in `font`, a font file's bytes. `""` gives
/// no glyphs, and the font's measures.
///
/// # Errors
///
/// A [`Refusal`]. No font and no string makes this panic. A letter that the
/// font has no shape for is refused, and never left out.
pub fn outlines(reader: ReaderId, font: &[u8], text: &str) -> Result<Line, Refusal> {
    readers::find(reader)?.outlines(font, text)
}

/// Probe door (review only).
pub mod probe {
    use crate::{Line, Refusal, answer, run};
    /// Runs any module.
    pub fn module(file: &[u8], request: &[u8], steps: u64, memory: usize, text: usize) -> Result<Vec<u8>, Refusal> {
        let m = run::translate(file)?;
        run::answer_to(&m, run::Caps { steps, steps_for_a_byte: 4_000_000, memory, table: 10_000, answer: 64 << 20 }, request, text)
    }
    /// Reads any answer.
    pub fn read(bytes: &[u8], text: &str) -> Result<Line, Refusal> { answer::read(bytes, text) }
    /// The request.
    pub fn request(font: &[u8], text: &str) -> Vec<u8> { run::request(font, text) }
}
