//! N2 discriminators (spec D3): the NAMED margined trilean predicates
//! (`name_frag_*` through `k_stats`) that tell fragments apart against
//! recipe-covariant references. Geometry enters as
//! VERDICTS only — no values, no bare indices, ever, in a name.
//! In-band margins escalate typed (never a silent pick); genuinely
//! undiscriminated siblings get the N2 tie mark at the table.

use geom_core::{Band, Tol};

use super::emit::NamingError;

/// The classification band (kernel-ambient tolerance) the naming layer
/// decides on.
pub(crate) fn band(tol: Tol) -> Result<Band, NamingError> {
    Ok(Band::linear(tol)?)
}

geom_core::decisions! {
    /// **What the naming layer decides**: where a point of a result lies
    /// against an edge its name is read off.
    pub enum NameRead {
        /// Whether a point of a union's result lies on a member edge or
        /// at a member vertex, and at which end (`emit_union`'s
        /// `Flush`).
        ///
        /// **A discriminator** ([`NameRead::discriminates`]), unlike
        /// [`NameRead::ChordOnRim`]. Its verdicts decide which member
        /// edge a finished edge is a piece of, and which member vertex
        /// or edge a finished vertex is named for, so they enter the
        /// name, and a flip of one is an N2 discriminator flip.
        /// `resolve`'s ladder reads such a flip on the path as the
        /// name's own.
        OnMemberEdge,
        /// Whether a boolean's chord between two faces of one operand
        /// lies within an edge those faces share (`emit_topo`'s
        /// `chord_within`) — the rim a merged pair's key side reads it
        /// through to, an unmerged pair's one shared rim, or, where the
        /// pair shares several edges, each of them in turn
        /// (`rim_holding`). On a straight rim it places the chord's ends
        /// on the rim's segment; on a curved one it orders them along
        /// the carrier (`Track::cover_as`).
        ///
        /// **No discriminator, and that is a choice with a cost.** A
        /// discriminator is the fragment QUALIFIER vocabulary:
        /// `resolve`'s diagnosis ladder reads its flip as the name's own
        /// discriminator changing sign. This decision is not a qualifier
        /// — its verdict picks which shared edge a chord descends to,
        /// and adds nothing to the name's qualifiers — so it stays out.
        /// The cost: when its flip is what makes a chord's name vanish
        /// or move (the chord leaves its rim and the emitter refuses, or
        /// lands in another shared edge), the ladder ranks that flip as
        /// a generic one rather than as the name's own.
        ChordOnRim,
        /// Whether a stretch of a region the boolean lost runs beside an
        /// edge of a piece of the face that held it (`borders`'
        /// `runs_beside`), so that the wall there may be cited.
        ///
        /// **A discriminator** ([`NameRead::discriminates`]): it decides
        /// which walls a `Borders` qualifier holds.
        BesideLost,
    }
}

impl NameRead {
    /// Whether it is an N2 discriminator: a decision whose verdict
    /// enters the name as a fragment's own qualifier.
    pub(crate) const fn discriminates(self) -> bool {
        match self {
            Self::OnMemberEdge | Self::BesideLost => true,
            Self::ChordOnRim => false,
        }
    }
}

/// What each of the naming layer's decisions decides, in the words a
/// refusal or a diagnosis states in place of the predicate's name
/// (which is routing, kept to `Debug`): a clause with no colon or dash
/// of its own.
pub(crate) const DECISION_WORDS: &[(geom_core::Predicate, &str)] = &[
    (
        NameRead::OnMemberEdge.erased(),
        "a point's place along an edge",
    ),
    (
        NameRead::ChordOnRim.erased(),
        "whether a chord lies on its rim",
    ),
    (
        NameRead::BesideLost.erased(),
        "whether an edge runs along a region the boolean lost",
    ),
    (
        crate::pose::SelectionRead::Offset.erased(),
        "how a selection's stated length compares with an entity's offset from a plane",
    ),
    (
        crate::pose::SelectionRead::OffsetStraddle.erased(),
        "how a selection's stated length compares with an entity's offset from a plane",
    ),
    (
        crate::pose::SelectionRead::FaceLean.erased(),
        "which way a face leans against a pull direction",
    ),
    (
        crate::pose::SelectionRead::FaceLeanStraddle.erased(),
        "which way a face leans against a pull direction",
    ),
];
