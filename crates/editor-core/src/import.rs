//! **What an import states beside its file** ([`crate::File`]; DESIGN
//! `[import.document]`): how the file is read ([`ImportUncertainty`]), and
//! the id that says which file it is ([`FileId`]), fields of
//! [`crate::Node::Import`].

use serde::{Deserialize, Serialize};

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

/// **The coincidence distance an import reads its file at** (DESIGN
/// `[import]`, ε_in): which of the file's points are one point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
