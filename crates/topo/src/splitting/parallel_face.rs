//! **A face decided parallel to the split plane over the whole face**
//! ([`ParallelFace`]), and the one door that decides it
//! ([`face_alignment`]).
//!
//! A verdict that a face lies in the plane, or that the plane grazes a
//! curved wall, is used over the face: the face goes with its material
//! as a wall of one side, or the section does not run along the contact.
//! So it is levered at the face's reach from the vertex it is read at
//! ([`FaceReach`]), never at the reach of a bound of the corner there.
//!
//! The door reads the sine between the two normals at two lengths: the
//! face's far distance from the vertex from above, where it decides the
//! Zero, and from below, where it decides the definite sign; a tilt that
//! is neither straddles the band and refuses. The Zero is sound over the
//! face: no point of it is displaced by more than the sine times its far
//! distance. The definite sign is not shown to be: a far distance from
//! the vertex is no lower bound on how far a turn about an axis through
//! the vertex displaces the face, so a face long along that axis reads
//! oblique, or in the band, with every point of it within the band of
//! the plane
//! (`work/lever/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`).
//!
//! This module holds the verdict, the reach and the door: the verdict's
//! field is private to it, and the reach is built only from a sector of a
//! star ([`SectorReach::of`]), with that sector's normal.

use geom_brep::{NormalAlignment, OutwardNormal, ParallelSense};
use geom_core::{
    Band, Decide, Indeterminate, Lever, MarginDiag, Real, SettledSign, Sign, UnitVec3,
};

use crate::PlaneSide;
use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};
use crate::face_reach::{UncoveredFace, face_extent};
use crate::live::Proven;
use crate::star::{Star, StarFace};

geom_core::decisions! {
    /// Whether a face is parallel to the split plane.
    pub enum SplitFaceRead {
        /// The face is parallel to the plane.
        ///
        /// The row a parallelism to the split plane is decided on:
        /// the sine between the two normals. [`face_alignment`]
        /// levers it at a face's reach; `rules::apex_reading` at a
        /// bound's, for a cone's ruling out of its apex.
        Coplanar,
        /// That parallelism's two readings disagree.
        CoplanarStraddle,
    }
}

/// **How far a sector's face reaches from the star's vertex, from both
/// sides, with its outward normal there**: from above, its cover's far
/// distance ([`face_extent`]); from below, its boundary's reach
/// ([`boundary_reach_below_past_scaffolding`](crate::cover::boundary_reach_below_past_scaffolding)).
/// Built only from a sector of a star ([`SectorReach::of`]), so the
/// normal and the reach are one sector's.
#[derive(Clone, Copy, Debug)]
pub(super) struct FaceReach<T: Real> {
    below: Lever<T>,
    above: Lever<T>,
    normal: OutwardNormal<T>,
}

/// **A sector's reach, as its face stands at the vertex**: a face with a
/// tangent plane there ([`FaceReach`]), or a cone's apex, which has none
/// and is read along its rulings (`rules::apex_reading`), with its face's
/// reach from above.
#[derive(Clone, Copy, Debug)]
pub(super) enum SectorReach<T: Real> {
    /// A tangent plane at the vertex.
    Tangent(FaceReach<T>),
    /// The vertex is the apex of the face's cone.
    Apex {
        /// The face's reach from above.
        above: Lever<T>,
        /// The apex.
        apex: crate::sector_face::ConeApex<T>,
    },
}

impl<T: geom_brep::ScalarLanes> SectorReach<T> {
    /// The reach of `star`'s sector `k`'s face from the star's vertex.
    ///
    /// # Errors
    ///
    /// [`FaceUnreached::Uncovered`], as [`face_extent`];
    /// [`FaceUnreached::Boundary`], as
    /// [`boundary_reach_below_past_scaffolding`](crate::cover::boundary_reach_below_past_scaffolding):
    /// the split reads a face whose boundary holds the null edges it
    /// minted at earlier vertices.
    pub(super) fn of(
        body: &Body<T>,
        star: &Star<T>,
        k: usize,
        band: Band,
    ) -> Result<Self, FaceUnreached> {
        let (vertex, sector) = (star.vertex, &star.sectors[k]);
        let (below, above) = reaches(body, vertex, sector.face, band)?;
        Ok(match sector.at {
            StarFace::Tangent(normal) => Self::Tangent(FaceReach {
                below,
                above,
                normal,
            }),
            StarFace::Apex(apex) => Self::Apex { above, apex },
        })
    }

    /// The face's reach from above: the lever of a Zero acted on over the
    /// face.
    pub(super) fn above(&self) -> Lever<T> {
        match self {
            Self::Tangent(reach) => reach.above,
            Self::Apex { above, .. } => *above,
        }
    }
}

/// `face`'s reach from `vertex`, from below and from above.
fn reaches<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    vertex: VertexKey,
    face: FaceKey,
    band: Band,
) -> Result<(Lever<T>, Lever<T>), FaceUnreached> {
    let above = face_extent(body, vertex, face, band).map_err(FaceUnreached::Uncovered)?;
    let pivot = body.resolve_vertex_point(vertex, Proven);
    // cover-reader: two-sided — the boundary's reach from the vertex, read from below, is the face's reach from below, which levers the split's coplanarity sine where it reads the two normals apart (a definite sign at that lever, not shown of the face): on a line or circle edge the bound is the cover's own and exact, elsewhere the samples, so a looser cover could only lengthen an exact kind's arm and read a definite sign sooner
    let below = crate::cover::boundary_reach_below_past_scaffolding(body, face, pivot)
        .map_err(|why| FaceUnreached::Boundary { face, why })?;
    Ok((below, above))
}

impl<T: geom_brep::ScalarLanes> FaceReach<T> {
    /// The reach of `face`, of outward normal `normal`, from `vertex`, one of
    /// its boundary's.
    ///
    /// # Errors
    ///
    /// As [`SectorReach::of`].
    pub(super) fn of(
        body: &Body<T>,
        vertex: VertexKey,
        (face, normal): (FaceKey, OutwardNormal<T>),
        band: Band,
    ) -> Result<Self, FaceUnreached> {
        let (below, above) = reaches(body, vertex, face, band)?;
        Ok(Self {
            below,
            above,
            normal,
        })
    }
}

impl<T: Real> FaceReach<T> {
    /// The face's reach from below, a length that some point of its boundary
    /// stands off the vertex.
    pub(super) fn below(&self) -> Lever<T> {
        self.below
    }

    /// The face's outward normal at the vertex.
    pub(super) fn normal(&self) -> OutwardNormal<T> {
        self.normal
    }
}

/// Why a face has no reach from one of its vertices
/// ([`SectorReach::of`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum FaceUnreached {
    /// The face has no cover, so no reach from above.
    Uncovered(UncoveredFace),
    /// The face's boundary gives no reach from below.
    Boundary {
        /// The face.
        face: FaceKey,
        /// Why.
        why: crate::cover::BoundaryReachUnread,
    },
}

impl From<FaceUnreached> for super::SplitReduceError {
    fn from(unreached: FaceUnreached) -> Self {
        match unreached {
            FaceUnreached::Uncovered(UncoveredFace { face, why }) => {
                Self::UncoveredFace { face, why }
            }
            FaceUnreached::Boundary { face, why } => Self::FaceReachUnread { face, why },
        }
    }
}

/// How a face's outward normal stands against the split plane's, over
/// the face ([`face_alignment`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum FaceAlignment<T: Real> {
    /// The two normals read apart: the sine between them, levered at the
    /// face's reach from below, decided past the band. Carries that
    /// reading. Not shown of the face (module docs): a face long along
    /// the turn's axis reads so with every point within the band of the
    /// plane.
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
        material_side(self.normal)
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
/// over the face**: the sine between the face's outward normal at the
/// vertex and `plane_normal` (`SplitFaceRead::Coplanar`), levered at `reach`, the
/// face's from that vertex, the normal and the reach one sector's.
/// Parallel where it decides zero at the reach from above; oblique where
/// it decides past the band at the reach from below (module docs, on what
/// the oblique reading does not show).
///
/// # Errors
///
/// The funnel's [`Indeterminate`] for a sine in the band at either
/// reach, and the two reaches' straddle of it (`SplitFaceRead::CoplanarStraddle`).
pub(super) fn face_alignment<T: Decide>(
    reach: &FaceReach<T>,
    plane_normal: UnitVec3<T>,
    band: Band,
) -> Result<FaceAlignment<T>, Indeterminate> {
    let outward = reach.normal;
    let at = |arm| {
        geom_brep::normal_alignment(
            SplitFaceRead::Coplanar,
            plane_normal.get(),
            outward,
            arm,
            band,
        )
        .map_err(geom_core::Escalation::erased)
    };
    let upper = match at(reach.above)? {
        NormalAlignment::Parallel(normal) => {
            return Ok(FaceAlignment::Parallel(ParallelFace { normal }));
        }
        NormalAlignment::Oblique(upper) => upper,
    };
    match at(reach.below)? {
        NormalAlignment::Oblique(sine) => Ok(FaceAlignment::Oblique(sine)),
        NormalAlignment::Parallel(lower) => Err(geom_core::k_stats::straddle(
            SplitFaceRead::CoplanarStraddle,
            SettledSign {
                sign: Sign::Zero,
                margin: lower.margin(),
            },
            SettledSign {
                sign: Sign::Positive,
                margin: upper,
            },
            band,
        )
        .erased()),
    }
}

/// Which side of the split plane the material of a face lies on, its
/// outward normal decided parallel to the plane's (`normal`): the sense
/// of `dir = +n_SP` against the face, `Exits` ⇒ Below.
pub(super) fn material_side<T: Decide>(
    normal: geom_brep::ParallelNormal<T>,
) -> Result<(PlaneSide, MarginDiag), Indeterminate> {
    let (sense, margin) = normal.sense().map_err(|escalation| escalation.diag())?;
    let side = match sense {
        ParallelSense::Exits => PlaneSide::Below,
        ParallelSense::Enters => PlaneSide::Above,
    };
    Ok((side, margin))
}
