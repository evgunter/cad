//! **A side of a plane** ([`PlaneSide`]), and which one a bound of a
//! vertex's star leaves into ([`bound_side`]): the reading the split's
//! neighbourhood and [`crate::vertex_section`] share.

use geom_core::{Band, Decide, Indeterminate};

use crate::body::Body;
use crate::bound_side::{BoundSide, BoundSupport, Descent, Side};
use crate::entity::VertexKey;
use crate::star::Bound;

/// A trilean side verdict against the split plane (the classification
/// currency of the whole reduction; `comp`'s −1/0/+1 as a typed enum).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneSide {
    /// Definitely on the negative side of the plane.
    Below,
    /// Coincident with the plane (|margin| ≤ ε — structural/declared
    /// coincidence lands here; near-misses escalate instead, F6).
    On,
    /// Definitely on the positive side.
    Above,
}

impl geom_core::k_stats::Answer for PlaneSide {
    /// The sign [`PlaneSide::of_sign`] reads it from.
    fn says(self) -> geom_core::k_stats::Says {
        match self {
            Self::Below => geom_core::Sign::Negative,
            Self::On => geom_core::Sign::Zero,
            Self::Above => geom_core::Sign::Positive,
        }
        .says()
    }
}

impl PlaneSide {
    /// The side of the plane that a bound leaves to.
    const fn of_side(side: Side) -> Self {
        match side {
            Side::Below => Self::Below,
            Side::Above => Self::Above,
        }
    }

    /// The side a decided offset's sign names: the one reading of a
    /// sign as a side of a plane.
    #[must_use]
    pub const fn of_sign(sign: geom_core::Sign) -> Self {
        match sign {
            geom_core::Sign::Negative => Self::Below,
            geom_core::Sign::Zero => Self::On,
            geom_core::Sign::Positive => Self::Above,
        }
    }

    /// The side as the star's cut reads it ([`crate::star::apart`]):
    /// `Some(true)` above, `Some(false)` below, `None` on the plane.
    #[must_use]
    pub const fn strict(self) -> Option<bool> {
        match self {
            Self::Below => Some(false),
            Self::On => None,
            Self::Above => Some(true),
        }
    }

    /// The side as a refusal names it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Below => "below",
            Self::On => "on",
            Self::Above => "above",
        }
    }

    /// The side across the plane; `On` stays `On`.
    #[must_use]
    pub(crate) fn opposite(self) -> Self {
        match self {
            Self::Below => Self::Above,
            Self::On => Self::On,
            Self::Above => Self::Below,
        }
    }
}

/// **An edge's side of the plane at the vertex, read over the edge's own
/// length.** How its line stands farther out is another question, which the
/// corner beside it asks at its face's reach ([`crate::corner_pass`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EdgeSide {
    /// It leaves to this side: a line's far end is there, or a curve's tangent.
    Off(Side),
    /// It is held in the plane to first order as far as it runs, and bends to
    /// this side of it, or stays. A short edge is held at any bearing.
    Held(PlaneSide),
}

impl EdgeSide {
    /// The side it leaves to, by its bend where it is held.
    pub(crate) fn class(self) -> PlaneSide {
        match self {
            Self::Off(side) => PlaneSide::of_side(side),
            Self::Held(class) => class,
        }
    }
}

/// Why [`bound_side`] read no side: the far vertex's (`far`'s), or an
/// escalated reading, which the caller names its sector for.
#[derive(Debug)]
pub(crate) enum EntryFault<E> {
    /// The far vertex's side did not read.
    Far(E),
    /// A curved edge's reading lies in the band.
    Undecided(Indeterminate),
}

/// **Which side of the plane a bound of `vertex`'s star leaves into**:
/// its class before rules (a) and (b), the one reading the split's
/// neighbourhood and [`crate::vertex_section`] both take.
///
/// - A LINE edge: its far vertex's side (`far`); a straight edge's
///   interior is the chord.
/// - A curved edge: through the one reading of a bound's side
///   ([`crate::bound_side::read_plane_side`]), at first order levered at
///   its reach, and one order down where that ties, by which side it bends
///   to. The far vertex misleads on conics: a belly arc between ON vertices
///   departs into its own side while both endpoints read On.
///   Post-root-insertion the interior is sign-constant (every interior
///   crossing was split out), so the departure IS the interior side. An
///   edge that rides the plane, or whose descent reads nothing past its
///   tie, reads On.
///
/// An edge held in the plane is told apart from one off it ([`EdgeSide`]).
pub(crate) fn bound_side<T: Decide, E>(
    body: &Body<T>,
    bound: &Bound<T>,
    reference: geom_brep::ReferenceNormal<T>,
    far: impl FnOnce(VertexKey) -> Result<PlaneSide, E>,
    band: Band,
) -> Result<EdgeSide, EntryFault<E>> {
    if let BoundSupport::Chord { .. } = bound.support() {
        return far(body.proven_half_edge_end(bound.he))
            .map(|class| match class {
                PlaneSide::Below => EdgeSide::Off(Side::Below),
                PlaneSide::Above => EdgeSide::Off(Side::Above),
                PlaneSide::On => EdgeSide::Held(PlaneSide::On),
            })
            .map_err(EntryFault::Far);
    }
    match crate::bound_side::read_plane_side(bound.dir.get(), bound.support(), reference, band) {
        Ok(BoundSide::Off(side)) => Ok(EdgeSide::Off(side)),
        Ok(tied @ BoundSide::Tied(_)) => Ok(EdgeSide::Held(side_of(tied))),
        Err(fault) => Err(EntryFault::Undecided(fault.diag())),
    }
}

/// The side of the plane that a bound's reading says.
pub(crate) fn side_of(read: BoundSide) -> PlaneSide {
    match read {
        BoundSide::Off(side) | BoundSide::Tied(Descent::Leaves(side)) => PlaneSide::of_side(side),
        BoundSide::Tied(Descent::Rides | Descent::Unresolved(_)) => PlaneSide::On,
    }
}
