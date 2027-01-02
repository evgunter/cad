//! **A side of a plane** ([`PlaneSide`]), and which one a bound of a
//! vertex's star leaves into ([`bound_side`]): the reading the split's
//! neighbourhood and [`crate::vertex_section`] share.

use geom_core::{Band, Decide};

use crate::body::Body;
use crate::bound_side::{BoundSide, BoundSupport, Descent, Side, Unread};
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

/// Why [`bound_side`] read no side: the far vertex's (`far`'s), or an
/// bound's own ([`Unread`]), which the caller names its sector for.
#[derive(Debug)]
pub(crate) enum EntryFault<E> {
    /// The far vertex's side did not read.
    Far(E),
    /// The bound's own reading gave no side.
    Unread(Unread),
}

/// **Which side of the plane a bound of `vertex`'s star leaves into**:
/// its class before rules (a) and (b), the one reading the split's
/// neighbourhood and [`crate::vertex_section`] both take.
///
/// - A bound beside a face proved in the plane (`in_plane`, asked by
///   `FaceClaims::beside`): On, every point of it being a point of that
///   face. An edge's far vertex is one too, so one recorded off the plane
///   (`far`) disagrees, and refuses ([`Unread::EndsOff`]).
/// - A LINE edge: its far vertex's side (`far`); a straight edge's
///   interior is the chord.
/// - Every other bound, a curved edge or a divider: through the one
///   reading of a bound's side ([`crate::bound_side::read_plane_side`]),
///   at first order levered at its reach, and one order down where that
///   ties: a curved edge by which side it bends to, a divider by its
///   face's normal section along it. The far vertex misleads on conics:
///   a belly arc between ON vertices departs into its own side while
///   both endpoints read On. Post-root-insertion the interior is
///   sign-constant (every interior crossing was split out), so the
///   departure IS the interior side. A bound that rides the plane, or
///   whose descent reads nothing past its tie, reads On.
pub(crate) fn bound_side<T: Decide, E>(
    body: &Body<T>,
    bound: &Bound<T>,
    (reference, in_plane): (geom_brep::ReferenceNormal<T>, bool),
    far: impl FnOnce(VertexKey) -> Result<PlaneSide, E>,
    band: Band,
) -> Result<PlaneSide, EntryFault<E>> {
    bound_reading(body, bound, (reference, in_plane), far, band).map(|(side, _)| side)
}

/// [`bound_side`], and whether an `On` is a descent that read nothing
/// past its tie ([`Descent::Unresolved`]) rather than one that rides the
/// plane: rule (b) sends such a divider by the claim over its face.
pub(crate) fn bound_reading<T: Decide, E>(
    body: &Body<T>,
    bound: &Bound<T>,
    (reference, in_plane): (geom_brep::ReferenceNormal<T>, bool),
    far: impl FnOnce(VertexKey) -> Result<PlaneSide, E>,
    band: Band,
) -> Result<(PlaneSide, bool), EntryFault<E>> {
    if in_plane {
        if bound.real() {
            let end = body.proven_half_edge_end(bound.he);
            if far(end).map_err(EntryFault::Far)? != PlaneSide::On {
                return Err(EntryFault::Unread(Unread::EndsOff(end)));
            }
        }
        return Ok((PlaneSide::On, false));
    }
    if let BoundSupport::Chord { .. } = bound.support() {
        return far(body.proven_half_edge_end(bound.he))
            .map(|side| (side, false))
            .map_err(EntryFault::Far);
    }
    match crate::bound_side::read_plane_side(bound.dir.get(), bound.support(), reference, band) {
        Ok(BoundSide::Off(Side::Below) | BoundSide::Tied(Descent::Leaves(Side::Below))) => {
            Ok((PlaneSide::Below, false))
        }
        Ok(BoundSide::Off(Side::Above) | BoundSide::Tied(Descent::Leaves(Side::Above))) => {
            Ok((PlaneSide::Above, false))
        }
        Ok(BoundSide::Tied(Descent::Rides)) => Ok((PlaneSide::On, false)),
        Ok(BoundSide::Tied(Descent::Unresolved(_))) => Ok((PlaneSide::On, true)),
        Err(fault) => Err(EntryFault::Unread(Unread::InBand(fault.diag()))),
    }
}
