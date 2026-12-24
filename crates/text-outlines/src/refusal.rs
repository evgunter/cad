//! Why there are no outlines.

use std::fmt;
use std::ops::Range;

use crate::ReaderId;

/// Why a string has no outlines. A place in the string is a byte of it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refusal {
    /// This version of the program does not have the reader.
    ReaderNotPublished {
        /// The one asked for.
        reader: ReaderId,
    },
    /// The bytes are no font that the reader can read.
    NotAFont,
    /// The file is a collection of fonts, and not one.
    Collection,
    /// The font does not have a character.
    NoCharacter {
        /// The first one in the string that it lacks.
        character: char,
        /// Where that is.
        at: usize,
    },
    /// The font has a glyph for these letters, and no outline that can be
    /// read: it is damaged, or its letters are pictures.
    NoOutline {
        /// The font's number for the glyph.
        glyph: u32,
        /// The letters.
        from: Range<usize>,
    },
    /// These letters should show, and the font has no shape for them: their
    /// own glyphs are blank, or enclose nothing.
    LeavesNothing {
        /// The letters.
        from: Range<usize>,
    },
    /// A glyph has a number that is too large, or finer than the reader
    /// answers in.
    NumberDoesNotFit {
        /// The font's number for the glyph.
        glyph: u32,
        /// The letters that it is for.
        from: Range<usize>,
    },
    /// The string holds a line break.
    LineBreak {
        /// Where it is.
        at: usize,
    },
    /// Part of the string runs from left to right and part from right to
    /// left, as digits in Hebrew do.
    RunsBothWays {
        /// Where the way first changes.
        at: usize,
    },
    /// The font asks for more work than its library allows.
    LibraryLimit,
    /// The reader was stopped at a cap, which stands several times above what
    /// any of the fonts tried needs.
    Capped(Cap),
    /// The reader failed on this font, and gave no answer.
    Trapped,
    /// The reader did not keep to the call. This is a fault of the reader and
    /// not of the font.
    Broken {
        /// What it did.
        what: &'static str,
    },
}

/// What a reader may use, for one string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Cap {
    /// Steps of the interpreter. A longer string is given more.
    Steps,
    /// Memory, the font's own bytes and the outlines included.
    Memory,
    /// Calls within calls.
    Depth,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReaderNotPublished { reader } => write!(
                f,
                "this version of the program does not have the font reader {reader}, which the text was written with"
            ),
            Self::NotAFont => f.write_str("the file is not a font that can be read"),
            Self::Collection => {
                f.write_str("the file is a collection of fonts; one font of it is needed")
            }
            Self::NoCharacter { character, at } => {
                let code = u32::from(*character);
                write!(f, "the font does not have ")?;
                // A mark or a control would not show on its own.
                if character.is_alphanumeric() || character.is_ascii_punctuation() {
                    write!(f, "'{character}' ")?;
                }
                write!(f, "(U+{code:04X}), at byte {at}")
            }
            Self::NoOutline { glyph, from } => write!(
                f,
                "the font has no outline that can be read for the letters at bytes {} to {} (its glyph {glyph})",
                from.start, from.end
            ),
            Self::LeavesNothing { from } => write!(
                f,
                "the font draws nothing for the letters at bytes {} to {}",
                from.start, from.end
            ),
            Self::NumberDoesNotFit { glyph, from } => write!(
                f,
                "a number is out of range in the font's glyph {glyph}, for the letters at bytes {} to {}",
                from.start, from.end
            ),
            Self::LineBreak { at } => write!(f, "the text has a line break, at byte {at}"),
            Self::RunsBothWays { at } => write!(
                f,
                "the text runs from left to right in one part and from right to left in another, from byte {at} on"
            ),
            Self::LibraryLimit => {
                f.write_str("the font asks for more work than the font library allows")
            }
            Self::Capped(cap) => write!(
                f,
                "reading the text in this font was stopped: it passed the limit on {}",
                match cap {
                    Cap::Steps => "steps",
                    Cap::Memory => "memory",
                    Cap::Depth => "calls within calls",
                }
            ),
            Self::Trapped => f.write_str("the font reader failed on this font"),
            Self::Broken { what } => write!(f, "the font reader is faulty: {what}"),
        }
    }
}

impl std::error::Error for Refusal {}
