//! **A version of a document**: its canonical bytes, and the files that
//! they name.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::Tol;

use super::{PersistError, canonical_bytes, loaded, parse_body, whole_files};
use crate::ident::{ContentPin, DocumentId};
use crate::program::ProfileDoc;
use crate::text::{File, FileHash};

/// **A version of a document, whole**: its canonical bytes
/// ([`canonical_bytes`]), their pin, and each file that they name, whose
/// bytes they do not hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pin: ContentPin,
    bytes: Vec<u8>,
    files: BTreeMap<FileHash, File>,
}

impl Version {
    /// The version that `doc` is.
    ///
    /// # Errors
    ///
    /// [`canonical_bytes`]'s, and [`PersistError::FileMismatched`] for a
    /// file whose bytes are not its own.
    pub fn of(doc: &ProfileDoc, tol: Tol) -> Result<Self, PersistError> {
        let bytes = canonical_bytes(doc, tol)?;
        Ok(Self {
            pin: ContentPin::of_bytes(&bytes),
            bytes,
            files: whole_files(doc.files())?,
        })
    }

    /// The version that `bytes` are, with its files from `files`
    /// ([`files_named`] says which).
    ///
    /// # Errors
    ///
    /// [`PersistError::FileMissing`], naming one that `files` lacks, and
    /// [`PersistError::FileMismatched`] for one whose bytes are not its own.
    pub fn of_bytes(
        bytes: Vec<u8>,
        files: &BTreeMap<FileHash, File>,
    ) -> Result<Self, PersistError> {
        let files = files_named(&bytes)
            .into_iter()
            .map(|file| match files.get(&file) {
                Some(held) => Ok((file, held.clone())),
                None => Err(PersistError::FileMissing { file }),
            })
            .collect::<Result<_, _>>()
            .and_then(whole_files)?;
        Ok(Self {
            pin: ContentPin::of_bytes(&bytes),
            bytes,
            files,
        })
    }

    /// Its pin.
    #[must_use]
    pub fn pin(&self) -> ContentPin {
        self.pin
    }

    /// Its canonical bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The files that it names, each once, by name.
    #[must_use]
    pub fn files(&self) -> &BTreeMap<FileHash, File> {
        &self.files
    }

    /// Loads it as document `id`: its bytes leave the id out, so whoever
    /// holds them says whose version they are. The same door sequence as
    /// [`super::load`], over the save text that it and that id spell.
    ///
    /// # Errors
    ///
    /// [`super::load`]'s; bytes that are not a JSON object refuse as the
    /// body they spell does.
    pub fn load(&self, id: DocumentId, tol: Tol) -> Result<ProfileDoc, PersistError> {
        let text = String::from_utf8_lossy(&self.bytes);
        // Canonical bytes are a compact object with its keys sorted and the
        // `id` key removed; key order is no part of what a reader takes.
        let fields = text.strip_prefix('{').unwrap_or(&text);
        let body = format!("{{\"snapshot\":{{\"id\":\"{id}\",{fields}}}\n");
        let doc = parse_body(&body)?.snapshot.into_unchecked(&self.files)?;
        loaded(id, doc, tol)
    }
}

/// **The files that canonical bytes name**, read without loading the
/// document: none for bytes that spell no document, which a load refuses.
#[must_use]
pub fn files_named(bytes: &[u8]) -> BTreeSet<FileHash> {
    // The variables' definitions and nothing else of a document: serde
    // passes over every key that a struct here does not name.
    #[derive(serde::Deserialize)]
    struct Vars {
        vars: BTreeMap<String, Var>,
    }
    #[derive(serde::Deserialize)]
    struct Var {
        def: Def,
    }
    #[derive(serde::Deserialize)]
    struct Def {
        #[serde(rename = "Font")]
        font: Option<Font>,
    }
    #[derive(serde::Deserialize)]
    struct Font {
        file: FileHash,
    }
    serde_json::from_slice::<Vars>(bytes).map_or_else(
        |_| BTreeSet::new(),
        |doc| {
            (doc.vars.into_values())
                .filter_map(|var| Some(var.def.font?.file))
                .collect()
        },
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::{DocEdit, Font, VarDecl, VarName};

    /// **No door that writes takes a file under a name that is not its
    /// own**: a store would put it over the good one, and every older
    /// version that names that would be lost.
    #[test]
    fn a_file_whose_bytes_are_not_its_own_is_not_written() {
        let tol = Tol::witness();
        let name = FileHash::of_bytes(b"one font");
        let holding = |file| {
            let edit = DocEdit::DeclareVar {
                name: VarName::from_static("face"),
                def: VarDecl::Font(Font {
                    reader: crate::ReaderId([7; 32]),
                    file,
                }),
            };
            crate::apply(&ProfileDoc::empty_derived("hollow", tol), &edit, tol)
                .unwrap()
                .doc
        };
        let refused = PersistError::FileMismatched { file: name };
        let hollow = File::named(name, b"");
        let doc = holding(hollow.clone());
        assert_eq!(super::super::save(&doc, tol).unwrap_err(), refused);
        assert_eq!(Version::of(&doc, tol).unwrap_err(), refused);
        let good = Version::of(&holding(File::new(*b"one font")), tol).unwrap();
        let files = BTreeMap::from([(name, hollow)]);
        assert_eq!(
            Version::of_bytes(good.bytes().to_vec(), &files).unwrap_err(),
            refused
        );
    }
}
