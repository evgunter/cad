//! **What a shell opens**: the faces, and the mode that says how a wall
//! ends beside one (`crates/geom-brep/README.md`, O4 *Opened*).

use crate::entity::FaceKey;

/// **How the walls of an opened shell end beside an opened face**
/// (`crates/geom-brep/README.md`, O4 *Opened*). The author says it, and
/// nothing here has a default: the geometry does not settle it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpeningMode {
    /// Each wall ends where it meets the opened face, so every rim lies in
    /// that face.
    Flat,
    /// Each wall ends straight in from the edge it shares with the opened
    /// face, square to itself, or on the opened face if it comes to that
    /// first.
    Square,
    /// Each wall ends where it meets the opened face moved in as well, as
    /// it does in the closed shell.
    Mitred,
}

impl OpeningMode {
    /// Every mode.
    pub const ALL: [Self; 3] = [Self::Flat, Self::Square, Self::Mitred];

    /// The mode's one word, as a refusal, a document and a panel say it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Square => "square",
            Self::Mitred => "mitred",
        }
    }

    /// The mode `word` says ([`Self::word`]).
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.word() == word)
    }

    /// Whether [`crate::shell_open`] builds this mode. One it does not
    /// refuses [`crate::ShellError::ModeNotBuilt`].
    #[must_use]
    pub const fn is_built(self) -> bool {
        match self {
            Self::Flat => true,
            Self::Square | Self::Mitred => false,
        }
    }
}

impl core::fmt::Display for OpeningMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.word())
    }
}

/// **The faces a shell opens, and the mode its walls end in beside them.**
/// The two are one value at every layer, so an opening without a mode
/// cannot be stated, and neither can a closed shell with one: a closed
/// shell has no `Opening`.
///
/// `F` is how a layer holds the faces, and holds at least one: keys or
/// names in [`OpenFaces`], or a document's read of a selection.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Opening<F = OpenFaces<FaceKey>> {
    /// The faces opened.
    pub faces: F,
    /// How the walls end beside them.
    pub mode: OpeningMode,
}

impl<K> Opening<OpenFaces<K>> {
    /// The opening of `faces` in `mode`. An array of none does not compile
    /// ([`OpenFaces`]).
    #[must_use]
    pub fn of<const N: usize>(faces: [K; N], mode: OpeningMode) -> Self {
        Self {
            faces: faces.into(),
            mode,
        }
    }

    /// The opening of a list that may be empty, `None` where it is: that
    /// shell is closed, and has no mode.
    #[must_use]
    pub fn of_list(faces: Vec<K>, mode: OpeningMode) -> Option<Self> {
        OpenFaces::new(faces).map(|faces| Self { faces, mode })
    }
}

/// **The faces a shell opens**, in the order they were designated: one or
/// more.
///
/// ```compile_fail,E0080
/// use topo::{FaceKey, OpenFaces};
/// let none: OpenFaces<FaceKey> = OpenFaces::from([]);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OpenFaces<K>(Vec<K>);

impl<K> OpenFaces<K> {
    /// `faces`, or `None` where there are none.
    #[must_use]
    pub fn new(faces: Vec<K>) -> Option<Self> {
        (!faces.is_empty()).then_some(Self(faces))
    }

    /// The faces.
    #[must_use]
    pub fn into_vec(self) -> Vec<K> {
        self.0
    }
}

impl<K, const N: usize> From<[K; N]> for OpenFaces<K> {
    fn from(faces: [K; N]) -> Self {
        const { assert!(N > 0, "an opening opens at least one face") }
        Self(faces.into())
    }
}

impl<K> core::ops::Deref for OpenFaces<K> {
    type Target = [K];

    fn deref(&self) -> &[K] {
        &self.0
    }
}
