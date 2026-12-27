//! **Which side of a plane a bound of a vertex's star leaves into**, the
//! reading the split's neighbourhood and [`crate::vertex_section`] share.

use geom_core::{Band, Decide, Indeterminate};

use crate::PlaneSide;
use crate::body::Body;
use crate::bound_side::{BoundSide, BoundSupport, Descent, Side};
use crate::entity::VertexKey;
use crate::star::Bound;

/// Why [`bound_side`] read no side: the far vertex's (`far`'s), or an
/// escalated reading, which the caller names its sector for.
#[derive(Debug)]
pub(crate) enum EntryFault<E> {
    /// The far vertex's side did not read.
    Far(E),
    /// A curved edge's or a divider's reading lies in the band.
    Undecided(Indeterminate),
}

/// **Which side of the plane a bound of `vertex`'s star leaves into**:
/// its class before rules (a) and (b), the one reading the split's
/// neighbourhood and [`crate::vertex_section`] both take.
///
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
    reference: geom_brep::ReferenceNormal<T>,
    far: impl FnOnce(VertexKey) -> Result<PlaneSide, E>,
    band: Band,
) -> Result<PlaneSide, EntryFault<E>> {
    bound_reading(body, bound, reference, far, band).map(|(side, _)| side)
}

/// [`bound_side`], and whether an `On` is a descent that read nothing
/// past its tie ([`Descent::Unresolved`]) rather than one that rides the
/// plane: rule (b) reads such a divider as main's first order left it,
/// by its wall.
pub(crate) fn bound_reading<T: Decide, E>(
    body: &Body<T>,
    bound: &Bound<T>,
    reference: geom_brep::ReferenceNormal<T>,
    far: impl FnOnce(VertexKey) -> Result<PlaneSide, E>,
    band: Band,
) -> Result<(PlaneSide, bool), EntryFault<E>> {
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
        Err(fault) => Err(EntryFault::Undecided(fault.diag())),
    }
}
