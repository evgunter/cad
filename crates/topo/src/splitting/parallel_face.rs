//! **A face decided parallel to the split plane over the whole face**
//! ([`ParallelFace`]), and the one door that decides it
//! ([`face_alignment`]).
//!
//! A verdict that a face lies in the plane, or that the plane grazes a
//! curved wall, is used over the face: the face goes with its material
//! as a wall of one side, or the section does not run along the contact.
//! So it is levered at the face's reach from the vertex it is read at
//! ([`FaceReach`]), never at the reach of a bound of the corner there:
//! a bound's reach says how far the corner's neighbourhood runs, and a
//! tilt in the band at that length can stand the face's far side well
//! off the plane.
//!
//! The reach is read from both sides (`crates/geom-core/README.md`,
//! "Float rounding", a verdict's lever arm). The parallel verdict acts
//! on a Zero, so it is decided at the reach from above; a face read
//! clear of the plane claims a definite sign, decided at the reach from
//! below. A tilt that is neither straddles the band and refuses.
//!
//! This module holds the verdict, the reach and the door, and nothing
//! else: the verdict's field is private to it, so [`face_alignment`] is
//! its only mint, and the reach's fields are, so a reach is built only
//! from a face ([`FaceReach::from_vertex`]).

use geom_brep::{NormalAlignment, OutwardNormal, ParallelSense};
use geom_core::{Band, Decide, Decided, Indeterminate, Lever, MarginDiag, Real, Sign, UnitVec3};

use super::PlaneSide;
use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::face_reach::{UncoveredFace, face_extent};
use crate::live::{BoundaryMember, Proven};

/// The row the face's parallelism to the split plane is decided on: the
/// sine between the two normals, levered at the face's reach.
pub(super) const COPLANAR: &str = "split_sector_coplanar";

/// The row a tilt in the band at the face's reach from below and past it
/// at the reach from above refuses on.
pub(super) const COPLANAR_STRADDLE: &str = "split_sector_coplanar_straddle";

/// **How far a face reaches from one of its vertices, from both sides**:
/// from above, its cover's far distance ([`face_extent`]); from below,
/// the farthest of its boundary edges' reaches, each read from below,
/// every one a distance to a point of the face. Built only from the
/// face.
#[derive(Clone, Copy, Debug)]
pub(super) struct FaceReach<T: Real> {
    below: Lever<T>,
    above: Lever<T>,
}

impl<T: Decide> FaceReach<T> {
    /// The reach of `face` from `vertex`, a vertex of it.
    ///
    /// # Errors
    ///
    /// [`UncoveredFace`], as [`face_extent`].
    ///
    /// # Panics
    ///
    /// Where the face has a cover and no boundary edge with one: a face's
    /// cover is read off its boundary edges' (`crate::cover::face_cover`).
    pub(super) fn from_vertex(
        body: &Body<T>,
        vertex: VertexKey,
        face: FaceKey,
        band: Band,
    ) -> Result<Self, UncoveredFace> {
        let above = face_extent(body, vertex, face, band)?;
        let pivot = body.resolve_vertex_point(vertex, Proven);
        let below = body
            .proven_face(face)
            .boundary()
            .filter_map(|member| match member {
                // A lone vertex is a point of the face no edge reaches;
                // leaving it out reads the reach from below still.
                BoundaryMember::Isolated { .. } => None,
                // Null scaffolding holds no point of the face to read.
                BoundaryMember::Edge { edge, .. } => {
                    crate::cover::edge_reach_bounds(body, edge, pivot)
                        .map(geom_brep::LeverBounds::below)
                }
            })
            .reduce(Lever::max)
            .unwrap_or_else(|| {
                unreachable!(
                    "{face:?} has a cover, read off its boundary edges' covers, and no boundary \
                     edge with one"
                )
            });
        Ok(Self { below, above })
    }

    /// The reach from above: the lever of a Zero acted on over the face.
    pub(super) fn above(&self) -> Lever<T> {
        self.above
    }
}

/// How a face's outward normal stands against the split plane's, over
/// the face ([`face_alignment`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum FaceAlignment<T: Real> {
    /// Definitely not parallel: the sine between them, levered at the
    /// face's reach from below, decided past the band. Carries that
    /// reading.
    Oblique(MarginDiag),
    /// Parallel over the face.
    Parallel(ParallelFace<T>),
}

/// **A face whose outward normal is parallel to the split plane's over
/// the whole face**: the sine between them, levered at the face's reach
/// from above, decided zero. It carries that verdict with the plane
/// normal, the arm and the band it was decided against
/// ([`geom_brep::ParallelNormal`]).
///
/// Only [`face_alignment`] makes one, from a reach read off the face,
/// so a parallelism decided at a corner's arm is not one:
///
/// ```compile_fail,E0451
/// let _ = topo::splitting::parallel_face::ParallelFace::<f64> {
///     normal: unimplemented!(),
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct ParallelFace<T: Real> {
    normal: geom_brep::ParallelNormal<T>,
}

impl<T: Decide> ParallelFace<T> {
    /// Which side of the plane the face's material lies on, with the sense
    /// margin it was decided on: the F3 sense of `dir = +n_SP` against the
    /// face (`rules`' module docs), `Exits` ⇒ Below.
    ///
    /// Exactly one of the two vectors carries an orientation (S10), and
    /// the types say which. The face's normal is its outward normal,
    /// minted from chart × sense in `crate::sector_face::resolve`, so the
    /// verdict inverts on a reversed face. The split plane's normal
    /// DEFINES the Above/Below convention and carries no sense to thread,
    /// so it travels as a bare vector in the `dir` slot.
    pub(super) fn material_side(self) -> Result<(PlaneSide, MarginDiag), Indeterminate> {
        let (sense, margin) = self
            .normal
            .sense()
            .map_err(|escalation| escalation.diag())?;
        let side = match sense {
            ParallelSense::Exits => PlaneSide::Below,
            ParallelSense::Enters => PlaneSide::Above,
        };
        Ok((side, margin))
    }

    /// The sine margin the parallel verdict was decided on.
    pub(super) fn margin(&self) -> MarginDiag {
        self.normal.margin()
    }

    /// The band the parallel verdict was decided against.
    pub(super) fn band(&self) -> Band {
        self.normal.band()
    }
}

/// **Whether a face's outward normal is parallel to the split plane's
/// over the face**: the sine between `outward` and `plane_normal`
/// ([`COPLANAR`]), levered at `reach`, the face's from the vertex the
/// normal is read at. Parallel where it decides zero at the reach from
/// above; oblique where it decides past the band at the reach from
/// below. `outward` is the face's tangent plane's normal at that vertex,
/// or at a cone's apex the normal along a ruling out of it.
///
/// # Errors
///
/// The funnel's [`Indeterminate`] for a sine in the band at either
/// reach, and the two reaches' straddle of it ([`COPLANAR_STRADDLE`]):
/// zero at the reach from below, past the band at the reach from above.
pub(super) fn face_alignment<T: Decide>(
    reach: &FaceReach<T>,
    plane_normal: UnitVec3<T>,
    outward: OutwardNormal<T>,
    band: Band,
) -> Result<FaceAlignment<T>, Indeterminate> {
    let at = |arm| geom_brep::normal_alignment(COPLANAR, plane_normal.get(), outward, arm, band);
    let upper = match at(reach.above)? {
        NormalAlignment::Parallel(normal) => {
            return Ok(FaceAlignment::Parallel(ParallelFace { normal }));
        }
        NormalAlignment::Oblique(upper) => upper,
    };
    match at(reach.below)? {
        NormalAlignment::Oblique(sine) => Ok(FaceAlignment::Oblique(sine)),
        NormalAlignment::Parallel(lower) => Err(geom_core::k_stats::straddle(
            COPLANAR_STRADDLE,
            Decided {
                sign: Sign::Zero,
                margin: lower.margin(),
            },
            Decided {
                sign: Sign::Positive,
                margin: upper,
            },
            band,
        )),
    }
}
