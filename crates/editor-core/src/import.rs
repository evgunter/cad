//! **What an import states** (DESIGN `[import.document]`): the file itself
//! ([`ImportFile`]) and how it is read ([`ImportUncertainty`]), the fields
//! of [`crate::Node::Import`], with the id that says which file it is
//! ([`FileId`]).

use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};

use crate::mint::MintId;

/// **Which file an import holds** (`names/README.md`, N1): minted from the
/// document's mint chain ([`crate::mint::Mint`]) by the edit that puts the
/// file there, an `InsertNode` or a `ReplaceImportFile`, and never reused.
/// Every name of an imported cell spells it, so one entity number in two
/// files is two names. A change of how the file is read keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FileId(pub MintId);

impl FileId {
    /// The file id with mint ordinal `ordinal` and digest head `digest`
    /// ([`MintId::new`]).
    #[must_use]
    pub const fn new(ordinal: u32, digest: u64) -> Self {
        Self(MintId::new(ordinal, digest))
    }
}

/// **A file held by a document, byte for byte**: what an import is built
/// from. Its bytes are shared, so copying a document copies no file.
///
/// Any bytes stand in one. A file that does not read is a valid document
/// whose import refuses ([`crate::eval::NodeErrorKind::Import`]).
///
/// On the wire a file whose bytes are UTF-8, as a STEP file's nearly
/// always are, is `{"text": …}`, and any other is `{"hex": …}`, so a saved
/// document stays readable and no byte is lost.
#[derive(Clone)]
pub struct ImportFile {
    bytes: Arc<[u8]>,
    /// The SHA-256 of `bytes`.
    hash: [u8; 32],
}

impl ImportFile {
    /// The file that holds `bytes`.
    #[must_use]
    pub fn new(bytes: impl Into<Arc<[u8]>>) -> Self {
        let bytes = bytes.into();
        let hash = Sha256::digest(&bytes).into();
        Self { bytes, hash }
    }

    /// The file's bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The SHA-256 of its bytes: what a content key reads in place of them.
    #[must_use]
    pub fn hash(&self) -> [u8; 32] {
        self.hash
    }
}

impl PartialEq for ImportFile {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
            && (Arc::ptr_eq(&self.bytes, &other.bytes) || self.bytes == other.bytes)
    }
}

impl Eq for ImportFile {}

/// Its length and the head of its hash, and not its bytes.
impl core::fmt::Debug for ImportFile {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("ImportFile(")?;
        for byte in &self.hash[..6] {
            write!(f, "{byte:02x}")?;
        }
        write!(f, ", {} bytes)", self.bytes.len())
    }
}

/// A file as the wire spells it ([`ImportFile`]'s docs).
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum FileWire<'a> {
    /// The bytes, which are UTF-8.
    Text(std::borrow::Cow<'a, str>),
    /// The bytes in hexadecimal.
    #[serde(with = "crate::persist::hexbytes")]
    Hex(Vec<u8>),
}

impl Serialize for ImportFile {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        match core::str::from_utf8(&self.bytes) {
            Ok(text) => FileWire::Text(text.into()),
            Err(_) => FileWire::Hex(self.bytes.to_vec()),
        }
        .serialize(ser)
    }
}

impl<'de> Deserialize<'de> for ImportFile {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        Ok(Self::new(match FileWire::deserialize(de)? {
            FileWire::Text(text) => text.into_owned().into_bytes(),
            FileWire::Hex(bytes) => bytes,
        }))
    }
}

/// **The coincidence distance an import reads its file at** (DESIGN
/// `[import]`, ε_in): which of the file's points are one point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ImportUncertainty<S = crate::VarId> {
    /// Each part at the uncertainty the file declares for it. A file that
    /// declares none refuses.
    Declared,
    /// Every part at this length ([`crate::SlotId::ImportUncertainty`]),
    /// whatever the file declares.
    Written(S),
}

impl<S> ImportUncertainty<S> {
    /// **This in another slot form** ([`crate::Node::try_map_slots`]'s
    /// rule).
    ///
    /// # Errors
    ///
    /// `f`'s.
    pub fn try_map_slots<S2, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
    ) -> Result<ImportUncertainty<S2>, E> {
        Ok(match self {
            Self::Declared => ImportUncertainty::Declared,
            Self::Written(length) => ImportUncertainty::Written(f(length)?),
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::ImportFile;

    /// Every byte comes back, in the readable spelling where there is one.
    #[test]
    fn a_file_is_saved_byte_for_byte() {
        for (bytes, spelled) in [
            (b"ISO-10303-21;\r\n'\"\\'\n\0".to_vec(), "{\"text\":"),
            (Vec::new(), "{\"text\":\"\"}"),
            // A name in ISO 8859-1, which some writers put in a file.
            (b"'Geh\xe4use'".to_vec(), "{\"hex\":\"27476568e475736527\"}"),
        ] {
            let file = ImportFile::new(bytes.clone());
            let text = serde_json::to_string(&file).unwrap();
            assert!(text.starts_with(spelled), "{text}");
            let back: ImportFile = serde_json::from_str(&text).unwrap();
            assert_eq!(back, file);
            assert_eq!(back.bytes(), bytes);
        }
        assert_ne!(ImportFile::new(*b"a"), ImportFile::new(*b"b"));
    }
}
