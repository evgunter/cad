//! **The files that a document holds**: a font's (DESIGN
//! `[variables.text]`) and an import's (`[import.document]`), each named by
//! the hash of its bytes.

use core::fmt;
use std::collections::BTreeMap;
use std::sync::Arc;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};

/// **The name of a file that a document holds**: the SHA-256 of its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileHash(pub [u8; 32]);

impl FileHash {
    /// The name of the file `bytes`.
    #[must_use]
    pub fn of_bytes(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }

    /// 64 lowercase hex digits.
    #[must_use]
    pub fn hex(&self) -> String {
        crate::ContentPin(self.0).hex()
    }

    /// From the text that [`Self::hex`] gives, and no other spelling.
    #[must_use]
    pub fn parse_hex(text: &str) -> Option<Self> {
        crate::ContentPin::parse_hex(text).map(|pin| Self(pin.0))
    }
}

impl fmt::Display for FileHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hex())
    }
}

impl Serialize for FileHash {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        ser.serialize_str(&self.hex())
    }
}

impl<'de> Deserialize<'de> for FileHash {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let text = String::deserialize(de)?;
        Self::parse_hex(&text)
            .ok_or_else(|| D::Error::custom("a file's name is 64 digits of 0 to 9 and a to f"))
    }
}

/// **A file that a document holds**: its bytes, shared by every copy of the
/// document, and their hash. Two are equal when their hashes are. A font
/// ([`crate::Font`]) and an import ([`crate::Node::Import`]) each hold one.
///
/// Any bytes stand in one. Whether they read as what the document takes them
/// for, whatever reads them says.
///
/// A document spells it by its hash, so its canonical bytes and its pin do
/// too, and a saved file has the bytes once, beside the document
/// ([`crate::persist::save`]). So it serializes and does not deserialize,
/// since its hash alone is no file: a load puts the bytes in
/// ([`crate::persist::load`]), and an edit spells it whole ([`whole`]).
///
/// ```compile_fail,E0277
/// let _: editor_core::File = serde_json::from_str("\"\"").unwrap();
/// ```
#[derive(Clone)]
pub struct File {
    hash: FileHash,
    bytes: Arc<[u8]>,
}

impl File {
    /// The file `bytes`.
    #[must_use]
    pub fn new(bytes: impl Into<Arc<[u8]>>) -> Self {
        let bytes = bytes.into();
        Self {
            hash: FileHash::of_bytes(&bytes),
            bytes,
        }
    }

    /// Its name.
    #[must_use]
    pub fn hash(&self) -> FileHash {
        self.hash
    }

    /// Its bytes.
    #[must_use]
    pub fn bytes(&self) -> &Arc<[u8]> {
        &self.bytes
    }

    /// `bytes` under the name `hash`, whether or not they hash to it.
    #[cfg(test)]
    pub(crate) fn named(hash: FileHash, bytes: &[u8]) -> Self {
        Self {
            hash,
            bytes: bytes.into(),
        }
    }
}

impl PartialEq for File {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
    }
}

impl Eq for File {}

impl Serialize for File {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        self.hash.serialize(ser)
    }
}

/// Its name and its size, since its bytes say nothing to a person.
impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "File({}, {} bytes)", self.hash, self.bytes.len())
    }
}

/// **A file by its bytes**, in base64, as an edit spells it: the document
/// that the edit is applied to may not hold it.
pub(crate) mod whole {
    use super::{Deserializer, File, Serializer};

    pub(crate) fn serialize<S: Serializer>(file: &File, ser: S) -> Result<S::Ok, S::Error> {
        crate::persist::base64::serialize(file.bytes(), ser)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<File, D::Error> {
        crate::persist::base64::deserialize(de).map(File::new)
    }
}

/// A file that is spelled [`whole`], for the field that holds one.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Whole(#[serde(with = "whole")] pub(crate) File);

impl<P> crate::Doc<P> {
    /// **The files that the document holds**, each once, by name: its
    /// fonts' and its imports'.
    #[must_use]
    pub fn files(&self) -> BTreeMap<FileHash, File> {
        let fonts = self.vars.values().filter_map(|var| var.def().file());
        let imports = self.nodes.values().filter_map(crate::Node::file);
        (fonts.chain(imports))
            .map(|file| (file.hash, file.clone()))
            .collect()
    }
}
