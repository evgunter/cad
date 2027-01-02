//! **The reading half of a variable's wire**: [`Var`] and [`VarDef`]
//! derive `Serialize` alone, as [`crate::Doc`] does, since a document
//! spells a font by its hashes, and what reads that spelling has no font
//! until it has the font's bytes. So the form without them is this module's,
//! and [`SavedVar::with`] is the one way from it to a variable.

use std::collections::BTreeMap;

use crate::text::{File, FileHash, Font, SpelledFont};
use crate::var::{Pick, Select, Var, VarDef, VarId, VarKind};

/// A [`Var`] as a file spells it, field for field.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields, expecting = "struct Var")]
pub(super) struct SavedVar {
    kind: VarKind,
    def: SavedDef,
}

/// A [`VarDef`] as a file spells it, arm for arm, but for a font.
#[derive(serde::Deserialize)]
#[serde(expecting = "enum VarDef")]
enum SavedDef {
    Free(crate::FreeVar),
    Defined(crate::Expr),
    Output { node: crate::RecipeNodeId, port: u8 },
    Select(Select),
    Pose(crate::pose::PoseDef),
    Pose2(crate::pose2::Pose2Def),
    Pick(Pick),
    Source(crate::BodyRead<VarId>),
    Index(crate::var::Index),
    Sketched(crate::Sketched),
    Threads(crate::ThreadTable),
    Size(crate::SizeDef),
    Text(crate::Text),
    Font(SpelledFont),
}

impl SavedVar {
    /// The file that it names.
    pub(super) fn file(&self) -> Option<FileHash> {
        match &self.def {
            SavedDef::Font(font) => Some(font.file),
            SavedDef::Free(_)
            | SavedDef::Defined(_)
            | SavedDef::Output { .. }
            | SavedDef::Select(_)
            | SavedDef::Pose(_)
            | SavedDef::Pose2(_)
            | SavedDef::Pick(_)
            | SavedDef::Source(_)
            | SavedDef::Index(_)
            | SavedDef::Sketched(_)
            | SavedDef::Threads(_)
            | SavedDef::Size(_)
            | SavedDef::Text(_) => None,
        }
    }

    /// The variable, with the file that it names from `files`, or the name
    /// of the one that `files` lacks.
    pub(super) fn with(self, files: &BTreeMap<FileHash, File>) -> Result<Var, FileHash> {
        let def = match self.def {
            SavedDef::Free(free) => VarDef::Free(free),
            SavedDef::Defined(expr) => VarDef::Defined(expr),
            SavedDef::Output { node, port } => VarDef::Output { node, port },
            SavedDef::Select(select) => VarDef::Select(select),
            SavedDef::Pose(def) => VarDef::Pose(def),
            SavedDef::Pose2(def) => VarDef::Pose2(def),
            SavedDef::Pick(pick) => VarDef::Pick(pick),
            SavedDef::Source(body) => VarDef::Source(body),
            SavedDef::Index(index) => VarDef::Index(index),
            SavedDef::Sketched(number) => VarDef::Sketched(number),
            SavedDef::Threads(table) => VarDef::Threads(table),
            SavedDef::Size(size) => VarDef::Size(size),
            SavedDef::Text(text) => VarDef::Text(text),
            SavedDef::Font(SpelledFont { reader, file }) => VarDef::Font(Font {
                reader: text_outlines::ReaderId(reader.0),
                file: files.get(&file).cloned().ok_or(file)?,
            }),
        };
        Ok(Var::saved(self.kind, def))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The arms of `VarDef`, by name. The match takes every arm, so an arm
    /// that is not listed here does not compile.
    macro_rules! arms {
        ($($arm:ident),* $(,)?) => {
            const ARMS: &[&str] = &[$(stringify!($arm)),*];

            fn _every_arm_is_listed(def: &VarDef) {
                match def {
                    $(VarDef::$arm { .. } => {})*
                }
            }
        };
    }

    arms![
        Free, Defined, Output, Select, Pose, Pose2, Pick, Source, Index, Sketched, Threads, Size,
        Text, Font,
    ];

    /// An arm that [`SavedDef`] lacks compiles, and every saved file that
    /// holds one is refused. An arm that it has takes the payload of
    /// `VarDef`'s, or [`SavedVar::with`] does not compile.
    #[test]
    fn a_saved_definition_has_every_arm_of_a_definition() {
        for arm in ARMS {
            let error = serde_json::from_str::<SavedDef>(&format!("{{\"{arm}\":false}}"))
                .err()
                .map(|error| error.to_string())
                .unwrap_or_default();
            assert!(
                !error.contains("unknown variant"),
                "`SavedDef` lacks the arm `{arm}` of `VarDef`: {error}"
            );
        }
        assert!(
            serde_json::from_str::<SavedDef>("{\"NoArm\":false}")
                .is_err_and(|error| error.to_string().contains("unknown variant")),
            "the words that the loop looks for"
        );
    }
}
