//! The published readers. One is added and none is ever changed or removed,
//! since documents name them.

use std::fmt;
use std::str::FromStr;
use std::sync::OnceLock;

use wasmi::Module;

use crate::{Line, Refusal, run};

/// The name of a reader: the SHA-256 of its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderId(pub [u8; 32]);

impl fmt::Display for ReaderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

/// Text that is not the name of a reader: 64 digits of 0 to 9 and a to f.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAReaderId;

impl fmt::Display for NotAReaderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a font reader's name is 64 digits of 0 to 9 and a to f")
    }
}

impl std::error::Error for NotAReaderId {}

/// From the text that `Display` writes, and no other spelling of it.
impl FromStr for ReaderId {
    type Err = NotAReaderId;

    fn from_str(hex: &str) -> Result<Self, NotAReaderId> {
        parse(hex).ok_or(NotAReaderId)
    }
}

/// A reader's file, which is translated for the interpreter once in a
/// process.
pub(crate) struct Reader {
    pub(crate) id: ReaderId,
    pub(crate) file: &'static [u8],
    module: OnceLock<Module>,
}

impl Reader {
    pub(crate) const fn new(id: ReaderId, file: &'static [u8]) -> Self {
        Self {
            id,
            file,
            module: OnceLock::new(),
        }
    }

    pub(crate) fn outlines(&self, font: &[u8], text: &str) -> Result<Line, Refusal> {
        let module = match self.module.get() {
            Some(module) => module,
            None => {
                let module = run::translate(self.file)?;
                self.module.get_or_init(|| module)
            }
        };
        run::run(module, run::CAPS, font, text)
    }
}

/// harfrust 0.16.2 and skrifa 0.50.0 (`font-readers/harfrust-0.16.2`).
static PUBLISHED: [Reader; 1] = [Reader::new(
    hash("bb1601b3178c2b532ba432e2fb63a82844d04cfcf476ee66f4769e1f47df8c49"),
    include_bytes!(
        "../readers/bb1601b3178c2b532ba432e2fb63a82844d04cfcf476ee66f4769e1f47df8c49.wasm"
    ),
)];

/// The reader that new text is written with.
#[must_use]
pub fn newest() -> ReaderId {
    PUBLISHED[PUBLISHED.len() - 1].id
}

/// Every reader that this kernel runs, oldest first.
pub fn published() -> impl Iterator<Item = ReaderId> {
    PUBLISHED.iter().map(|reader| reader.id)
}

pub(crate) fn find(id: ReaderId) -> Result<&'static Reader, Refusal> {
    PUBLISHED
        .iter()
        .find(|reader| reader.id == id)
        .ok_or(Refusal::ReaderNotPublished { reader: id })
}

/// The name of a reader that is written in this crate.
pub(crate) const fn hash(hex: &str) -> ReaderId {
    match parse(hex) {
        Some(id) => id,
        // Misspelt, which stops the build where it is a constant.
        None => unreachable!(),
    }
}

const fn parse(hex: &str) -> Option<ReaderId> {
    const fn digit(c: u8) -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            _ => None,
        }
    }
    let hex = hex.as_bytes();
    if hex.len() != 64 {
        return None;
    }
    let mut bytes = [0; 32];
    let mut i = 0;
    while i < 32 {
        let (Some(high), Some(low)) = (digit(hex[2 * i]), digit(hex[2 * i + 1])) else {
            return None;
        };
        bytes[i] = high << 4 | low;
        i += 1;
    }
    Some(ReaderId(bytes))
}
