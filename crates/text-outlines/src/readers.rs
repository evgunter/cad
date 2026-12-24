//! The published readers. One is added and none is ever changed or removed,
//! since documents name them.

use std::fmt;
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

/// A reader from its hash, which is the name of its file.
macro_rules! reader {
    ($directory:literal, $hash:literal) => {
        $crate::readers::Reader::new(
            $crate::readers::hash($hash),
            include_bytes!(concat!($directory, $hash, ".wasm")),
        )
    };
}
#[cfg(test)]
pub(crate) use reader;

/// harfrust 0.16.2 and skrifa 0.50.0 (`font-readers/harfrust-0.16.2`).
static PUBLISHED: [Reader; 1] = [reader!(
    "../readers/",
    "117c95e6e875b69731a9d1b44a66d901c219abe001a6d23aec88472f02132ae2"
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

pub(crate) fn find(id: &ReaderId) -> Result<&'static Reader, Refusal> {
    PUBLISHED
        .iter()
        .find(|reader| reader.id == *id)
        .ok_or(Refusal::ReaderNotPublished { reader: *id })
}

pub(crate) const fn hash(hex: &str) -> ReaderId {
    const fn digit(c: u8) -> u8 {
        match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'f' => c - b'a' + 10,
            _ => unreachable!(),
        }
    }
    let hex = hex.as_bytes();
    let mut bytes = [0; 32];
    let mut i = 0;
    while i < 32 {
        bytes[i] = digit(hex[2 * i]) << 4 | digit(hex[2 * i + 1]);
        i += 1;
    }
    ReaderId(bytes)
}
