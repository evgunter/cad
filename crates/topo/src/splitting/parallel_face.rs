//! **A face against the split plane**, read by the claims over an extent
//! (`geom_brep::claim`, `crates/geom-core/README.md`, "The consumed
//! extent"), the face's region (`crate::face_reach::face_region`) held
//! against the plane:
//!
//! - **a face in the plane, whatever its kind** ([`ParallelFace`]): every
//!   point of the face within the band of the plane, an `AllZero` of its
//!   region. The face goes with its material as a wall of one side, so
//!   the claim is about every point of it. It is asked once a face
//!   ([`FaceClaims`]), ahead of every other reading of the face at a
//!   vertex ([`SectorReach::in_plane_face`]);
//! - **a face on one side of the plane or on it**
//!   ([`SectorReach::on_side`]): an `AllOnSideOrZero` of its region, asked
//!   of a face beside an entry that has no side of its own;
//! - **a point known on a face past the band**, a `SomeNonzero`: it shows
//!   that the face is not in the plane, and which side it is not all on.
//!
//! A face that is neither proved in the plane nor shown off it at a known
//! point is in band, and refused on the row its stand-off range was read
//! on: [`SplitFaceRead::Coplanar`] (reaching past `ε` and not past `Kε`) or
//! [`SplitFaceRead::CoplanarFloor`] (past `Kε`, its floor in the band). No reading here
//! takes the wall's tangent plane for the wall.
//!
//! This module holds the claims, the reach and the door: a
//! [`ParallelFace`]'s fields are private to it, and the reach is built
//! only from a sector of a star ([`SectorReach::of`]), with that sector's
//! normal.

use std::sync::Arc;

use geom_brep::claim::{All, AllOnSideOrZero, AllRefused, AllZero, OnSideRefused, SomeNonzero};
use geom_brep::{OutwardNormal, ParallelSense, Reach};
use geom_core::{
    Band, Decide, Indeterminate, Lever, Margin, MarginDiag, NonzeroSign, Point3, Real, UnitVec3,
    Vec3,
};
use slotmap::SecondaryMap;

use super::SplitPlane;
use crate::PlaneSide;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::face_reach::{FaceRegionUnread, UncoveredFace, face_extent, face_region};
use crate::star::{Star, StarFace};

geom_core::decisions! {
    /// Where a face at a vertex on the split plane lies against the plane.
    pub enum SplitFaceRead {
        /// Every point of the face is in the plane: the far end of its
        /// stand-off range.
        Coplanar,
        /// Every point of the face stands clear of the plane: the range's
        /// floor.
        CoplanarFloor,
        /// A point known on the face stands clear of the plane.
        Clear,
        /// Every point of the face is on one side of the plane or on it:
        /// how far its range reaches off that side.
        OnSide,
        /// A spline wall's tangent plane at the vertex is the split plane:
        /// the sine between the two normals, over the face's reach from
        /// above.
        SplineTangent,
    }
}

/// **Every point of a face against the split plane**: the face's region,
/// and what the All door proved over it, or its refusal in band, with the
/// plane and the band it was asked at.
#[derive(Debug)]
pub(super) struct FaceClaim<T: Real> {
    region: Arc<Reach<T>>,
    against: geom::Surface<T>,
    band: Band,
    claim: Result<All<T>, Indeterminate>,
}

impl<T: Real> FaceClaim<T> {
    /// The claim that the face lies in the plane, where it was proved.
    pub(super) fn in_plane(&self) -> Option<&AllZero<T>> {
        match &self.claim {
            Ok(All::Zero(claim)) => Some(claim),
            Ok(All::Nonzero(_)) | Err(_) => None,
        }
    }
}

impl<T: Decide> FaceClaim<T> {
    /// The points known on the face that stand past the band, each a
    /// [`SomeNonzero`] with its side.
    fn known_off(&self) -> impl Iterator<Item = SomeNonzero<T>> + '_ {
        self.region.known().iter().filter_map(|&point| {
            geom_brep::claim::some_point_as(
                &self.region,
                point,
                &self.against,
                SplitFaceRead::Clear,
                self.band,
            )
            .ok()
        })
    }

    /// **The face on `side` of the plane or on it, over its region**
    /// ([`SplitFaceRead::OnSide`]).
    fn on_side(&self, side: NonzeroSign) -> Result<AllOnSideOrZero<T>, OffSide> {
        geom_brep::claim::all_points_on_side_as(
            &self.region,
            &self.against,
            side,
            SplitFaceRead::OnSide,
            self.band,
        )
        .map_err(|refused| {
            let across = self.known_off().find(|at| at.side() == Some(side.flip()));
            match (across, refused) {
                (Some(at), _) => OffSide::Across(at.margin()),
                (None, OnSideRefused::InBand(diag)) => OffSide::InBand(diag),
                (None, OnSideRefused::NotProved(margin)) => OffSide::Unproved(margin),
                (None, OnSideRefused::NoRegion | OnSideRefused::NoBound) => unreachable!(
                    "a face's region holds its cover, and a plane's stand-off has a range over \
                     any cover"
                ),
            }
        })
    }
}

/// Why a face is not claimed on one side of the plane
/// ([`SectorReach::on_side`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum OffSide {
    /// A point known on it stands past the band on the other side.
    Across(MarginDiag),
    /// How far its range reaches off the side lies in the band.
    InBand(Indeterminate),
    /// Its range reaches past the band off the side, and no point known on
    /// it stands there: a bound, which shows no point.
    Unproved(MarginDiag),
}

/// **The faces of one split's body against its plane, each asked once.**
/// The vertex sections ([`crate::vertex_section::read_sections`]), the
/// crossing insertion (`classify::insert_crossings`), the neighbourhood's
/// bounds (`neighborhood::classify`) and rule (a) read the one answer
/// kept here. It is about the face's points, which the
/// split's own insertions (vertices on its edges, null edges) leave
/// where they are, so an answer read before one holds after it. The
/// points known on the face are more after the first
/// ([`Self::reread_regions`]).
#[derive(Debug)]
pub(super) struct FaceClaims<T: Real> {
    against: geom::Surface<T>,
    band: Band,
    read: SecondaryMap<FaceKey, Arc<FaceClaim<T>>>,
}

impl<T: geom_brep::ScalarLanes> FaceClaims<T> {
    /// No face asked yet, against `plane` at `band`.
    pub(super) fn new(plane: &SplitPlane<T>, band: Band) -> Self {
        Self {
            against: plane.surface(),
            band,
            read: SecondaryMap::new(),
        }
    }

    /// `face`'s claim, asked on first call: under [`SplitFaceRead::Coplanar`] and
    /// [`SplitFaceRead::CoplanarFloor`].
    ///
    /// # Errors
    ///
    /// [`FaceRegionUnread`], as [`face_region`].
    fn of(
        &mut self,
        body: &Body<T>,
        face: FaceKey,
    ) -> Result<&Arc<FaceClaim<T>>, FaceRegionUnread> {
        if !self.read.contains_key(face) {
            let region = face_region(body, face, self.band)?;
            let claim = match geom_brep::claim::all_points_as(
                &region,
                &self.against,
                [SplitFaceRead::Coplanar, SplitFaceRead::CoplanarFloor],
                self.band,
            ) {
                Ok(all) => Ok(all),
                Err(AllRefused::InBand(diag)) => Err(diag),
                Err(AllRefused::MissInBand(_) | AllRefused::Disjoint(_)) => unreachable!(
                    "all_points_as reads the cover's own range alone, with no tilt to miss it"
                ),
                Err(AllRefused::NoRegion | AllRefused::NoBound) => unreachable!(
                    "a face's region holds its cover, and a plane's stand-off has a range over \
                     any cover"
                ),
            };
            let claim = FaceClaim {
                region,
                against: self.against.clone(),
                band: self.band,
                claim,
            };
            self.read.insert(face, Arc::new(claim));
        }
        Ok(&self.read[face])
    }

    /// **Each face's region read again, its claim kept**, once the crossing
    /// insertion has put its vertices on `body`: they move no point of a
    /// face, so its claim stands, but each splits an edge, whose pieces'
    /// middles are points known on the face that the whole edge's were
    /// not. A face whose region no longer reads is asked anew.
    pub(super) fn reread_regions(&mut self, body: &Body<T>) {
        let band = self.band;
        self.read.retain(|face, read| {
            let Ok(region) = face_region(body, face, band) else {
                return false;
            };
            *read = Arc::new(FaceClaim {
                region,
                against: read.against.clone(),
                band: read.band,
                claim: read.claim.clone(),
            });
            true
        });
    }

    /// **Whether what lies between the faces `beside` lies in the plane by
    /// a claim of one**: the margin the first of them proved in the plane
    /// was proved at. Every point of an edge between two faces, or of a
    /// direction drawn in one, is a point of each. A face whose region
    /// does not read claims nothing: the reading that needs its reach
    /// refuses it ([`SectorReach::of`]).
    pub(super) fn beside(&mut self, body: &Body<T>, beside: [FaceKey; 2]) -> Option<MarginDiag> {
        beside.into_iter().find_map(|face| {
            self.of(body, face)
                .ok()?
                .in_plane()
                .map(geom_brep::claim::AllZero::margin)
        })
    }
}

/// **How a sector's face stands at the star's vertex**: its outward
/// normal there, or its cone's apex, which has none ([`StarFace`]); its
/// reach from the vertex (its cover's far distance, [`face_extent`]); and
/// its region with that region's claim against the plane
/// ([`FaceClaims`]). Built only from a sector of a star
/// ([`SectorReach::of`]), so the normal and the face are one sector's.
#[derive(Clone, Debug)]
pub(super) struct SectorReach<T: Real> {
    above: Lever<T>,
    at: StarFace<T>,
    claimed: Arc<FaceClaim<T>>,
}

impl<T: geom_brep::ScalarLanes> SectorReach<T> {
    /// The reach of `star`'s sector `k`'s face from the star's vertex,
    /// with its claim off `claims`.
    ///
    /// # Errors
    ///
    /// [`FaceUnreached::Uncovered`], as [`face_extent`];
    /// [`FaceUnreached::NotAPoint`], as [`face_region`].
    pub(super) fn of(
        body: &Body<T>,
        star: &Star<T>,
        k: usize,
        claims: &mut FaceClaims<T>,
        band: Band,
    ) -> Result<Self, FaceUnreached> {
        let (vertex, sector) = (star.vertex, &star.sectors[k]);
        let face = sector.face;
        let above = face_extent(body, vertex, face, band).map_err(FaceUnreached::Uncovered)?;
        let unread = |why| match why {
            FaceRegionUnread::Uncovered(uncovered) => FaceUnreached::Uncovered(uncovered),
            FaceRegionUnread::NotAPoint { face } => FaceUnreached::NotAPoint { face },
        };
        let claimed = Arc::clone(claims.of(body, face).map_err(unread)?);
        Ok(Self {
            above,
            at: sector.at,
            claimed,
        })
    }
}

impl<T: Real> SectorReach<T> {
    /// The face's reach from the vertex: the lever of a Zero acted on
    /// over the face.
    pub(super) fn above(&self) -> Lever<T> {
        self.above
    }

    /// How the face stands at the vertex.
    pub(super) fn at(&self) -> &StarFace<T> {
        &self.at
    }

    /// The face's region.
    pub(super) fn region(&self) -> &Reach<T> {
        &self.claimed.region
    }

    /// **How far the face reaches from the line through `at` along
    /// `ruling`, and how far from `at` along it**, each the farthest any
    /// of its cover's points stands: the levers of a Zero acted on over the
    /// face.
    pub(super) fn cover_across_and_along(
        &self,
        at: Point3<T>,
        ruling: UnitVec3<T>,
    ) -> (Lever<T>, Lever<T>) {
        let Some(reach) = self.region().cover_across_and_along(at, ruling) else {
            unreachable!("a face's region holds its cover");
        };
        reach
    }
}

impl<T: Decide> SectorReach<T> {
    /// **Whether the face lies in the split plane** (module docs), read at
    /// the vertex, with its normal there: at a cone's apex the one along
    /// `ruling`, a bound of the sector.
    ///
    /// # Errors
    ///
    /// The claim's own refusal, where the face is not proved in the plane
    /// and no point known on it stands past the band.
    pub(super) fn in_plane_face(
        &self,
        ruling: Vec3<T>,
        plane: &SplitPlane<T>,
    ) -> Result<Option<ParallelFace<T>>, Indeterminate> {
        match &self.claimed.claim {
            Ok(All::Zero(claim)) => Ok(Some(ParallelFace {
                claim: claim.clone(),
                normal: self.at.normal_along(ruling),
                arm: self.above,
                plane_normal: plane.normal,
            })),
            Ok(All::Nonzero(_)) => Ok(None),
            Err(in_band) if self.claimed.known_off().next().is_none() => Err(*in_band),
            Err(_) => Ok(None),
        }
    }

    /// **Whether the face's tangent plane at the vertex is the split
    /// plane**, over the farthest the face reaches from there: what is asked
    /// of a spline wall alone, whose contact with the plane is refused. A
    /// reading past the band is no claim of the face, and nothing acts on it
    /// but the refusal it does not make.
    ///
    /// # Errors
    ///
    /// The sine's own refusal, in band.
    pub(super) fn tangent_at_the_vertex(
        &self,
        plane: &SplitPlane<T>,
        band: Band,
    ) -> Result<bool, Indeterminate> {
        let StarFace::Tangent(outward) = &self.at else {
            return Ok(false);
        };
        let sine = plane.normal.get().cross(outward.vec()).norm();
        geom_core::k_stats::decide_magnitude(
            SplitFaceRead::SplineTangent,
            Margin::levered(sine, self.above),
            band,
        )
        .map(|read| read == geom_core::k_stats::Magnitude::Zero)
        .map_err(geom_core::Escalation::erased)
    }

    /// **The face on `side` of the plane or on it, over its region**.
    /// `side` is not `On`.
    ///
    /// # Errors
    ///
    /// [`OffSide`].
    pub(super) fn on_side(&self, side: PlaneSide) -> Result<AllOnSideOrZero<T>, OffSide> {
        self.claimed.on_side(match side {
            PlaneSide::Below => NonzeroSign::Negative,
            PlaneSide::Above => NonzeroSign::Positive,
            PlaneSide::On => unreachable!("rule (b) asks a face of one side of the plane"),
        })
    }
}

/// Why a face has no reach from one of its vertices
/// ([`SectorReach::of`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum FaceUnreached {
    /// The face has no cover, so no reach and no region.
    Uncovered(UncoveredFace),
    /// A point of the face's boundary is not a finite number, so no point
    /// is known on its region.
    NotAPoint {
        /// The face.
        face: FaceKey,
    },
}

impl From<FaceUnreached> for super::SplitReduceError {
    fn from(unreached: FaceUnreached) -> Self {
        match unreached {
            FaceUnreached::Uncovered(UncoveredFace { face, why }) => {
                Self::UncoveredFace { face, why }
            }
            FaceUnreached::NotAPoint { face } => Self::FaceRegionUnread { face },
        }
    }
}

/// **A face in the split plane, whatever its kind**: every point of the
/// face's region within the band of the plane, an [`AllZero`] of it, with
/// the face's outward normal at the vertex (at a cone's apex, along a
/// ruling out of it) and its reach from the vertex, which its material
/// side is read at ([`Self::material_side`]).
///
/// Only an `AllZero` of the face makes one
/// ([`SectorReach::in_plane_face`]). Its fields are private, so no code
/// outside this module builds one, not even from another (stable reports
/// E0451, "fields `claim`, `normal`, `arm` and `plane_normal` of struct
/// `ParallelFace` are private", and that error alone; it does not check
/// the code a `compile_fail` block names):
///
/// ```compile_fail,E0451
/// use topo::splitting::parallel_face::ParallelFace;
/// fn copy(face: ParallelFace<f64>) -> ParallelFace<f64> {
///     ParallelFace { ..face }
/// }
/// ```
#[derive(Clone, Debug)]
pub struct ParallelFace<T: Real> {
    claim: AllZero<T>,
    normal: OutwardNormal<T>,
    arm: Lever<T>,
    plane_normal: UnitVec3<T>,
}

impl<T: Decide> ParallelFace<T> {
    /// Which side of the plane the face's material lies on, with the sense
    /// margin it was decided on: the F3 sense of `dir = +n_SP` against the
    /// face (`rules`' module docs), levered at the face's reach, at the
    /// band the face was claimed in the plane at. `Exits` ⇒ Below. A sense
    /// decided zero is a face too short to read it at this ε, and refuses.
    ///
    /// Exactly one of the two vectors carries an orientation (S10), and
    /// the types say which. The face's normal is its outward normal,
    /// minted from chart × sense in `crate::sector_face::resolve`, so the
    /// verdict inverts on a reversed face. The split plane's normal
    /// DEFINES the Above/Below convention and carries no sense to thread,
    /// so it travels as a bare vector in the `dir` slot.
    pub(super) fn material_side(&self) -> Result<(PlaneSide, MarginDiag), Indeterminate> {
        geom_brep::parallel_sense(
            self.plane_normal.get(),
            self.normal,
            self.arm,
            self.claim.band(),
        )
        .map(side_of)
        .map_err(|escalation| escalation.diag())
    }
}

/// The side of the plane a face's material lies on, by the sense of
/// `dir = +n_SP` against it: `Exits` ⇒ Below.
fn side_of((sense, margin): (ParallelSense, MarginDiag)) -> (PlaneSide, MarginDiag) {
    let side = match sense {
        ParallelSense::Exits => PlaneSide::Below,
        ParallelSense::Enters => PlaneSide::Above,
    };
    (side, margin)
}
