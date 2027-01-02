//! **Text and fonts as a document holds them** (DESIGN
//! `[variables.text]`, `crates/editor-core/VARIABLES.md` VR3): the values
//! of the kinds [`crate::VarKind::Text`] and [`crate::VarKind::Font`].

use core::fmt;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};
pub use text_outlines::ReaderId;

use crate::MintId;

/// **The identity of one character of a text** (`names/README.md`, N1):
/// minted from the document's mint chain when the character is written,
/// never reused and unique across the document, so what one letter draws
/// keeps its name while other letters of the text are edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CharId(pub MintId);

/// **A string, and an identity for each of its characters**
/// ([`crate::VarDef::Text`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    chars: String,
    ids: Vec<CharId>,
}

impl Text {
    /// `chars`, whose characters are `ids`: the edit door's, once it has
    /// minted them.
    pub(crate) fn new(chars: String, ids: Vec<CharId>) -> Self {
        Self { chars, ids }
    }

    /// The string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.chars
    }

    /// The identity of each character, in the string's order.
    #[must_use]
    pub fn ids(&self) -> &[CharId] {
        &self.ids
    }

    /// **The identities that `chars` keeps when it is written over this**:
    /// those of the beginning and the end that the two have in common, the
    /// beginning first. A character between them has none, and is minted.
    fn kept_by(&self, chars: &str) -> Vec<Option<CharId>> {
        let held: Vec<char> = self.chars.chars().collect();
        let new: Vec<char> = chars.chars().collect();
        let same = |pair: &(&char, &char)| pair.0 == pair.1;
        let start = held.iter().zip(&new).take_while(same).count();
        let end = (held[start..].iter().rev().zip(new[start..].iter().rev()))
            .take_while(same)
            .count();
        let old = |at| self.ids.get(at).copied();
        (0..new.len())
            .map(|at| {
                let back = new.len() - at;
                if at < start {
                    old(at)
                } else if back <= end {
                    old(self.ids.len() - back)
                } else {
                    None
                }
            })
            .collect()
    }
}

/// **A text as an edit writes it** ([`crate::VarDecl::Text`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextDecl {
    /// The string.
    pub chars: String,
    /// Which characters are the old ones: for each, the identity that it
    /// keeps, or none for a new one. Where this is `None` the string keeps
    /// the identities of the beginning and the end that it has in common
    /// with the text it replaces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ids: Option<Vec<Option<CharId>>>,
}

impl TextDecl {
    /// What each character keeps, written over `held`.
    pub(crate) fn kept(&self, held: Option<&Text>) -> Result<Vec<Option<CharId>>, TextIdFault> {
        let characters = self.chars.chars().count();
        let Some(ids) = &self.ids else {
            return Ok(held.map_or_else(|| vec![None; characters], |t| t.kept_by(&self.chars)));
        };
        if ids.len() != characters {
            return Err(TextIdFault::Count {
                characters,
                given: ids.len(),
            });
        }
        let known = |id| held.is_some_and(|text| text.ids.contains(&id));
        admit(ids.iter().flatten().copied(), known, &mut BTreeSet::new())?;
        Ok(ids.clone())
    }
}

impl<T: Into<String>> From<T> for TextDecl {
    fn from(chars: T) -> Self {
        Self {
            chars: chars.into(),
            ids: None,
        }
    }
}

/// The minted-id rule ([`crate::mint::admit_ids`]) over characters.
fn admit(
    ids: impl IntoIterator<Item = CharId>,
    known: impl Fn(CharId) -> bool,
    seen: &mut BTreeSet<CharId>,
) -> Result<(), TextIdFault> {
    use crate::mint::IdFault;
    crate::mint::admit_ids(ids, known, seen).map_err(|fault| match fault {
        IdFault::Unknown(id) => TextIdFault::NotThisTexts { id },
        IdFault::Repeated(id) => TextIdFault::Repeated { id },
    })
}

impl Text {
    /// **What no edit writes in this text**, read from a file: `known` says
    /// whether the document minted an identity as a character's, and `seen`
    /// holds those of the texts before it.
    pub(crate) fn fault(
        &self,
        known: impl Fn(CharId) -> bool,
        seen: &mut BTreeSet<CharId>,
    ) -> Option<TextIdFault> {
        let characters = self.chars.chars().count();
        if self.ids.len() != characters {
            return Some(TextIdFault::Count {
                characters,
                given: self.ids.len(),
            });
        }
        admit(self.ids.iter().copied(), known, seen).err()
    }
}

/// **Why the identities of a text's characters were refused**, at an edit
/// or at a load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextIdFault {
    /// There is not one for each character.
    Count {
        /// How many characters the text has.
        characters: usize,
        /// How many were given.
        given: usize,
    },
    /// One that is no character's of this text.
    NotThisTexts {
        /// It.
        id: CharId,
    },
    /// One that stands for two characters.
    Repeated {
        /// It.
        id: CharId,
    },
}

impl fmt::Display for TextIdFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Count { characters, given } => write!(
                f,
                "it has {characters} characters and {given} identities for them, and each \
                 character has one"
            ),
            Self::NotThisTexts { id } => {
                write!(f, "the identity {id} is no character's of it")
            }
            Self::Repeated { id } => {
                write!(f, "the identity {id} stands for two characters")
            }
        }
    }
}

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
/// document, and their hash. Two are equal when their hashes are.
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
}

impl PartialEq for File {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
    }
}

impl Eq for File {}

/// Its name and its size, since its bytes say nothing to a person.
impl fmt::Debug for File {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "File({}, {} bytes)", self.hash, self.bytes.len())
    }
}

/// **A font** ([`crate::VarDef::Font`]): a font file, and the exact version
/// of the library that reads it, so what a string means in it stays the
/// same.
///
/// A document spells it by its two hashes, so its canonical bytes and its
/// pin do too. A saved file has the font's bytes once, beside the document
/// ([`crate::persist::save`]).
///
/// Neither an edit nor a load asks whether this program has the reader or
/// whether the reader can read the file: what draws with it does (DESIGN
/// `[recipe.doors]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Font {
    /// The reader.
    pub reader: ReaderId,
    /// The font file.
    pub file: File,
}

impl Font {
    /// The font file `bytes`, read by the newest reader.
    #[must_use]
    pub fn new(bytes: impl Into<Arc<[u8]>>) -> Self {
        Self {
            reader: text_outlines::newest(),
            file: File::new(bytes),
        }
    }

    /// **The font of straight lines that ships with the program**: the
    /// printable characters of ASCII, and `°`, `±`, `×`, `Ø` and `µ`.
    #[must_use]
    pub fn straight() -> Self {
        Self::new(text_outlines::STRAIGHT)
    }

    /// Its file's bytes from `files`, or the name of the file that it lacks.
    pub(crate) fn fill(&mut self, files: &BTreeMap<FileHash, File>) -> Result<(), FileHash> {
        let hash = self.file.hash;
        self.file = files.get(&hash).cloned().ok_or(hash)?;
        Ok(())
    }
}

/// A font by its hashes, as a document spells it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spelled {
    reader: FileHash,
    file: FileHash,
}

impl Serialize for Font {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        Spelled {
            reader: FileHash(self.reader.0),
            file: self.file.hash,
        }
        .serialize(ser)
    }
}

/// Without its file's bytes, which the load that reads this puts in
/// ([`Font::fill`]). Nothing else reads one from its spelling: an edit
/// spells a font [`whole`].
impl<'de> Deserialize<'de> for Font {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let Spelled { reader, file } = Spelled::deserialize(de)?;
        Ok(Self {
            reader: ReaderId(reader.0),
            file: File {
                hash: file,
                bytes: Arc::new([]),
            },
        })
    }
}

/// A font with its file's bytes, as an edit spells it.
pub(crate) mod whole {
    use super::{Deserialize, Deserializer, File, FileHash, Font, ReaderId, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Whole {
        reader: FileHash,
        #[serde(with = "crate::persist::base64")]
        bytes: Vec<u8>,
    }

    pub(crate) fn serialize<S: Serializer>(font: &Font, ser: S) -> Result<S::Ok, S::Error> {
        Whole {
            reader: FileHash(font.reader.0),
            bytes: font.file.bytes.to_vec(),
        }
        .serialize(ser)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>, F: From<Font>>(
        de: D,
    ) -> Result<F, D::Error> {
        let Whole { reader, bytes } = Whole::deserialize(de)?;
        Ok(Font {
            reader: ReaderId(reader.0),
            file: File::new(bytes),
        }
        .into())
    }
}

impl<P> crate::Doc<P> {
    /// **The files that the document holds**, each once, by name.
    #[must_use]
    pub fn files(&self) -> BTreeMap<FileHash, File> {
        self.vars
            .values()
            .filter_map(|var| var.def().font())
            .map(|font| (font.file.hash, font.file.clone()))
            .collect()
    }
}
