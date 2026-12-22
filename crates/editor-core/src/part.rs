//! The document seam (ASSEMBLY-DESIGN A2/A4; ASM-2A D-3): the door an
//! instantiate node reaches another document through.
//!
//! Evaluation is a KERNEL-layer service and knows nothing about files,
//! directories or workspaces. What it needs at the seam is exactly one
//! capability — turn a [`DocRef`] into the document it pins — so that
//! is the whole trait. The document layer implements it (`Workspace`);
//! kernel-layer tests implement it with a stub. An evaluation carrying
//! NO resolver refuses instantiate nodes typed rather than pretending
//! a part is empty.
//!
//! **Verification lives behind the door, and its VERDICT comes back
//! through it.** A11/A4 make the pin the version: a resolver hands back
//! a document only when the bytes hash to the pin the reference names.
//! The kernel does not re-check that (it would be the same computation,
//! done twice, in the layer that owns neither the file nor the store) —
//! it classifies the refusal, which is why [`ResolveFault`] exists: the
//! three seam failures ASSEMBLY-DESIGN singles out are separately
//! observable without the kernel importing the document layer's error
//! type.

use crate::ident::DocRef;
use crate::program::ProfileDoc;
use geom_core::Tol;

/// Which seam rule a resolution failed (A2/A4). The classification is
/// the RESOLVER's — it is the layer that knows why — and it exists so
/// the two ratified seam refusals stay distinguishable from ordinary
/// "no such document" at the point a caller catches them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ResolveFault {
    /// A4's version gate: the store holds no version of the document
    /// whose bytes hash to the reference's pin. References are never
    /// retargeted silently; moving the pin is its own recorded edit.
    NotHeld,
    /// A2's ε seam: the referenced document's recorded ε disagrees with
    /// the committed process ε, so every predicate below it would
    /// decide at the wrong tolerance.
    EpsilonSeam,
    /// Anything else the store refuses: unknown id, unreadable file,
    /// unparseable or invalid document.
    Unresolved,
}

/// What to do about [`ResolveFault::NotHeld`], whichever door reached
/// the part: bring the version into the store, or move the pin onto a
/// version it holds by the recorded edit.
pub const NOT_HELD_RECOURSE: &str = "save the document that pins it from a folder whose store \
     holds that version, which copies the version here, or, if a version this store holds is \
     intended, record the \"accept updated version\" edit (DocEdit::UpdateReference); references \
     are never retargeted silently";

/// What to do about [`ResolveFault::EpsilonSeam`], whichever door
/// reached the part: a document keeps the ε it was written at, a
/// process holds one, and the recorded-ε edit moves a part onto another
/// while it keeps its id.
pub(crate) const EPSILON_SEAM_RECOURSE: &str = "open the part in a process at its own tolerance, \
     record the edit that sets this process's tolerance, save it over its file, then accept its \
     updated version here";

// The human-readable rendering (LIB-DOORS F6 shape): the classification
// on its own, in the same seam vocabulary the evaluation layer's
// `PartFault` uses when it has the resolver's message to append. Only
// the two RATIFIED seam refusals carry a recourse — a pin moves by its
// own recorded edit, a process holds one ε — because the third arm's
// remedy is store-level detail this layer deliberately does not model
// and [`ResolveFailure`] carries instead.
//
// No `Error` impl: neither [`ResolveFailure`] nor the evaluation
// layer's fault type has one, and a classification is not the error.
impl core::fmt::Display for ResolveFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotHeld => f.write_str(
                "the referenced version is not held — the store holds no version of the \
                 document whose bytes hash to the reference's pin; references are never \
                 retargeted silently, so moving the pin is its own recorded edit",
            ),
            Self::EpsilonSeam => f.write_str(
                "the referenced document's recorded tolerance disagrees with this process's — \
                 every predicate below it would decide at the wrong tolerance; one process, \
                 one ε",
            ),
            Self::Unresolved => f.write_str(
                "the reference did not resolve — an unknown id, an unreadable file, or a \
                 document that would not parse",
            ),
        }
    }
}

/// A typed resolution failure: the classified fault, plus the
/// resolver's own sentence (which carries the store-level detail and
/// recourse the kernel deliberately does not model), each node it names
/// mentioned in the document it is a node of.
#[derive(Debug, Clone)]
pub struct ResolveFailure {
    /// Which seam rule failed.
    pub fault: ResolveFault,
    /// The resolver's human-readable diagnosis.
    pub message: crate::Sentence,
}

impl ResolveFailure {
    /// A failure of `fault` with the resolver's own diagnosis.
    pub fn new(fault: ResolveFault, message: impl Into<crate::Sentence>) -> Self {
        Self {
            fault,
            message: message.into(),
        }
    }

    /// [`ResolveFault::Unresolved`], with the diagnosis.
    pub fn unresolved(message: impl Into<crate::Sentence>) -> Self {
        Self::new(ResolveFault::Unresolved, message)
    }

    /// [`ResolveFault::NotHeld`], with the diagnosis.
    pub fn not_held(message: impl Into<crate::Sentence>) -> Self {
        Self::new(ResolveFault::NotHeld, message)
    }
}

impl core::fmt::Display for ResolveFailure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// The document seam: [`DocRef`] → the document it pins.
///
/// `Send + Sync` because evaluation may run its nodes under rayon;
/// `Debug` because [`crate::EvalOptions`] carries one and every option
/// struct in this crate is inspectable.
pub trait PartResolver: core::fmt::Debug + Send + Sync {
    /// Resolves a reference to the document it pins.
    ///
    /// # Errors
    ///
    /// [`ResolveFailure`] — the implementation's own refusal,
    /// classified by [`ResolveFault`]. A document is returned ONLY if
    /// it hashes to the reference's pin.
    fn resolve(&self, doc_ref: &DocRef, tol: Tol) -> Result<ProfileDoc, ResolveFailure>;
}
