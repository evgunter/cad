//! **A face against the split plane** ([`face_alignment`]), read by the
//! claims over an extent (`geom_brep::claim`, `crates/geom-core/README.md`,
//! "The consumed extent"), the face's region
//! (`crate::face_reach::face_region`) held against the plane:
//!
//! - **a face in the plane, whatever its kind** ([`ParallelFace`]): every
//!   point of the face within the band of the plane, an `AllZero` of its
//!   region. The face goes with its material as a wall of one side, so
//!   the claim is about every point of it. It is asked once a face
//!   ([`FaceClaims`]), ahead of every reading of the face at a vertex;
//! - **a curved wall tangent to the plane at the vertex**
//!   ([`TangentAtVertex`]): the sine between the plane's normal and the
//!   wall's outward normal at the vertex, levered at the face's reach,
//!   decided zero. A claim about the wall's tangent plane there, not
//!   about the wall; [`face_alignment`] never reads a plane face so, nor
//!   a wall in the plane;
//! - **a face clear of the plane** ([`ClearFace`]): a point known on the
//!   face's region standing past the band, a `SomeNonzero`, with its side.
//!   A curved wall is read clear only where its tangent plane at the
//!   vertex is not parallel to the plane besides.
//!
//! [`COPLANAR`] names two readings, by what it decides: how far any point of a
//! face stands off the plane, for the first; the sine of a curved wall's
//! normal, for the second, which a wall in the plane never comes to.
//!
//! Neither is in band, and refused. The refusal names the row it was read
//! on: a plane face's under [`COPLANAR`] (its stand-off range reaching
//! past `ε` and not past `Kε`) or [`COPLANAR_FLOOR`] (past `Kε` and its
//! floor in the band); a curved wall's under [`COPLANAR`] (its normal's
//! sine in the band), [`CLEAR`] (a point known on it read in the band,
//! and none past it) or [`COPLANAR_STRADDLE`] (every point known on it
//! read zero, its sine apart).
//!
//! This module holds the verdicts, the reach and the door: each verdict's
//! fields are private to it, and the reach is built only from a sector of
//! a star ([`SectorReach::of`]), with that sector's normal.

use std::sync::Arc;

use geom_brep::claim::{All, AllRefused, AllZero, SomeNonzero, SomeRefused};
use geom_brep::{NormalAlignment, OutwardNormal, ParallelSense, Reach};
use geom_core::{Band, Decide, Decided, Indeterminate, Lever, MarginDiag, NonzeroSign, Real, Sign};
use slotmap::SecondaryMap;

use super::{PlaneSide, SplitPlane};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::face_reach::{FaceRegionUnread, UncoveredFace, face_extent, face_region};
use crate::sector_face::SectorCarrier;
use crate::star::{Star, StarFace};

/// The row a face is read in the split plane or along it on: the far end
/// of any face's stand-off range ([`FaceClaims`]); and, of a face not in
/// the plane, the sine between a curved wall's normal at the vertex and
/// the plane's, and `rules::apex_reading`'s sine along a bound out of a
/// cone's apex.
pub(super) const COPLANAR: &str = "split_sector_coplanar";

/// The row a face's stand-off range's floor is decided on.
const COPLANAR_FLOOR: &str = "split_sector_coplanar_floor";

/// The row a point known on a face is read clear of the plane on.
const CLEAR: &str = "split_sector_clear";

/// The row a face whose normal reads apart from the plane's, with no
/// known point of it read past the band, refuses on.
pub(super) const COPLANAR_STRADDLE: &str = "split_sector_coplanar_straddle";

/// **Every point of a face against the split plane**: the face's region,
/// and what the All door proved over it, or its refusal in band.
#[derive(Debug)]
pub(super) struct FaceClaim<T: Real> {
    region: Arc<Reach<T>>,
    claim: Result<All<T>, Indeterminate>,
}

impl<T: Real> FaceClaim<T> {
    /// The face's region.
    pub(super) fn region(&self) -> &Reach<T> {
        &self.region
    }

    /// The claim that the face lies in the plane, where it was proved.
    pub(super) fn in_plane(&self) -> Option<&AllZero<T>> {
        match &self.claim {
            Ok(All::Zero(claim)) => Some(claim),
            Ok(All::Nonzero(_)) | Err(_) => None,
        }
    }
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

    /// `face`'s claim, asked on first call: under [`COPLANAR`] and
    /// [`COPLANAR_FLOOR`].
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
                [COPLANAR, COPLANAR_FLOOR],
                self.band,
            ) {
                Ok(all) => Ok(all),
                Err(AllRefused::InBand(diag)) => Err(diag),
                Err(AllRefused::Disjoint(_)) => unreachable!(
                    "all_points_as reads the cover's own range alone, with no tilt to miss it"
                ),
                Err(AllRefused::NoRegion | AllRefused::NoBound) => unreachable!(
                    "a face's region holds its cover, and a plane's stand-off has a range over \
                     any cover"
                ),
            };
            self.read
                .insert(face, Arc::new(FaceClaim { region, claim }));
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
/// normal there, its reach from the vertex (its cover's far distance,
/// [`face_extent`]), its region with that region's claim against the plane
/// ([`FaceClaims`]), and whether it is a plane. Built
/// only from a sector of a star ([`SectorReach::of`]), so the normal and
/// the face are one sector's.
#[derive(Clone, Debug)]
pub(super) struct FaceReach<T: Real> {
    above: Lever<T>,
    normal: OutwardNormal<T>,
    claimed: Arc<FaceClaim<T>>,
    plane: bool,
}

/// **A sector's reach, as its face stands at the vertex**: a face with a
/// tangent plane there ([`FaceReach`]), or a cone's apex, which has none
/// and is read along its rulings (`rules::apex_reading`), with its face's
/// reach and claim.
#[derive(Clone, Debug)]
pub(super) enum SectorReach<T: Real> {
    /// A tangent plane at the vertex.
    Tangent(FaceReach<T>),
    /// The vertex is the apex of the face's cone.
    Apex {
        /// The face's reach from the vertex.
        above: Lever<T>,
        /// The apex.
        apex: crate::sector_face::ConeApex<T>,
        /// The face's region and its claim against the plane.
        claimed: Arc<FaceClaim<T>>,
    },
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
        Ok(match sector.at {
            StarFace::Tangent(normal) => Self::Tangent(FaceReach {
                above,
                normal,
                claimed,
                plane: sector.carrier == SectorCarrier::Plane,
            }),
            StarFace::Apex(apex) => Self::Apex {
                above,
                apex,
                claimed,
            },
        })
    }
}

impl<T: Real> SectorReach<T> {
    /// The face's reach from the vertex: the lever of a Zero acted on
    /// over the face.
    pub(super) fn above(&self) -> Lever<T> {
        match self {
            Self::Tangent(reach) => reach.above,
            Self::Apex { above, .. } => *above,
        }
    }

    /// The face's region with its claim against the plane.
    fn claimed(&self) -> &FaceClaim<T> {
        match self {
            Self::Tangent(FaceReach { claimed, .. }) | Self::Apex { claimed, .. } => claimed,
        }
    }

    /// The face's region.
    pub(super) fn region(&self) -> &Reach<T> {
        self.claimed().region()
    }

    /// The claim that the face lies in the plane, where it was proved.
    pub(super) fn in_plane(&self) -> Option<&AllZero<T>> {
        self.claimed().in_plane()
    }
}

impl<T: Real> FaceReach<T> {
    /// The face's outward normal at the vertex.
    pub(super) fn normal(&self) -> OutwardNormal<T> {
        self.normal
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

/// How a face stands against the split plane ([`face_alignment`]).
#[derive(Clone, Debug)]
pub(super) enum FaceAlignment<T: Real> {
    /// A point known on the face stands past the band.
    Clear(ClearFace<T>),
    /// A face in the plane, of any kind.
    InPlane(ParallelFace<T>),
    /// A curved wall tangent to the plane at the vertex.
    Tangent(TangentAtVertex<T>),
}

/// **A face in the split plane, whatever its kind**: every point of the
/// face's region within the band of the plane, an [`AllZero`] of it, with
/// the face's outward normal at the vertex (at a cone's apex, along a
/// ruling out of it) and its reach from the vertex, which its material
/// side is read at ([`Self::material_side`]).
///
/// Only an `AllZero` of the face makes one ([`face_alignment`],
/// [`ParallelFace::at_an_apex`]). Its fields are private, so no code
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
///
/// A curved wall's tangency at a vertex is a type of its own, not one
/// (stable reports E0308, "mismatched types", and that error alone):
///
/// ```compile_fail,E0308
/// use topo::splitting::parallel_face::{ParallelFace, TangentAtVertex};
/// fn in_plane(wall: TangentAtVertex<f64>) -> ParallelFace<f64> {
///     wall
/// }
/// ```
#[derive(Clone, Debug)]
pub struct ParallelFace<T: Real> {
    claim: AllZero<T>,
    normal: OutwardNormal<T>,
    arm: Lever<T>,
    plane_normal: geom_core::UnitVec3<T>,
}

impl<T: Decide> ParallelFace<T> {
    /// A cone's face `claim`ed in `plane`, read at its apex: its normal is
    /// the one along `ruling`, a bound of the sector, at the face's reach
    /// `arm`.
    pub(super) fn at_an_apex(
        claim: AllZero<T>,
        apex: &crate::sector_face::ConeApex<T>,
        ruling: geom_core::Vec3<T>,
        arm: Lever<T>,
        plane: &SplitPlane<T>,
    ) -> Self {
        Self {
            claim,
            normal: apex.normal_along(ruling),
            arm,
            plane_normal: plane.normal,
        }
    }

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

/// **A curved wall tangent to the split plane at a vertex**: the sine
/// between the wall's outward normal there and the plane's, levered at
/// the face's reach, decided zero ([`geom_brep::ParallelNormal`]). A
/// claim about the wall's tangent plane at the vertex, not about the wall;
/// what extent the contact is read over is not settled here.
///
/// Only this module makes one ([`wall_alignment`], which
/// [`face_alignment`] reads a curved wall through).
#[derive(Clone, Copy, Debug)]
pub struct TangentAtVertex<T: Real> {
    normal: geom_brep::ParallelNormal<T>,
}

impl<T: Decide> TangentAtVertex<T> {
    /// Which side of the plane the wall's material lies on at the vertex,
    /// with the sense margin it was decided on ([`material_side`]).
    pub(super) fn material_side(self) -> Result<(PlaneSide, MarginDiag), Indeterminate> {
        material_side(self.normal)
    }

    /// The sine margin the tangency was decided on.
    pub(super) fn margin(&self) -> MarginDiag {
        self.normal.margin()
    }

    /// The band the tangency was decided against.
    pub(super) fn band(&self) -> Band {
        self.normal.band()
    }
}

/// **A face clear of the split plane**: a point known on its region
/// standing past the band, a [`SomeNonzero`], the first such point on
/// each side of the plane that has one; with the tilt the clear verdict
/// read besides, where it read one (a curved wall's normal at the vertex,
/// or a cone's along a bound out of its apex, apart from the plane's).
#[derive(Clone, Debug)]
pub(super) struct ClearFace<T: Real> {
    below: Option<SomeNonzero<T>>,
    above: Option<SomeNonzero<T>>,
    tilt: Option<MarginDiag>,
}

impl<T: Real> ClearFace<T> {
    /// The claim of a point known on the face standing past the band on
    /// `side`; none where no known point was read there.
    pub(super) fn on(&self, side: PlaneSide) -> Option<&SomeNonzero<T>> {
        match side {
            PlaneSide::Below => self.below.as_ref(),
            PlaneSide::Above => self.above.as_ref(),
            PlaneSide::On => None,
        }
    }

    /// The tilt the clear verdict read besides, where it read one.
    pub(super) fn tilt(&self) -> Option<MarginDiag> {
        self.tilt
    }
}

/// Why no point known on a face was read clear of the plane
/// ([`clear_of`]): the first read in the band, and the first decided
/// Zero.
#[derive(Clone, Debug)]
pub(super) struct Unclear {
    in_band: Option<Indeterminate>,
    zero: Option<MarginDiag>,
}

impl Unclear {
    /// The refusal of a face whose normal read apart from the plane's at
    /// `tilt` with no known point of it past the band: a known point's
    /// read in the band, else the tilt and a known point's Zero
    /// straddling the band ([`COPLANAR_STRADDLE`]).
    pub(super) fn refusal(self, tilt: MarginDiag, band: Band) -> Indeterminate {
        match (self.in_band, self.zero) {
            (Some(diag), _) => diag,
            (None, Some(zero)) => geom_core::k_stats::straddle(
                COPLANAR_STRADDLE,
                Decided {
                    sign: Sign::Zero,
                    margin: zero,
                },
                Decided {
                    sign: Sign::Positive,
                    margin: tilt,
                },
                band,
            ),
            (None, None) => unreachable!(
                "a face's region knows at least the vertex the star is read at, and the Some \
                 door read it"
            ),
        }
    }
}

/// **The points known on `region` read against `plane`** by the Some
/// door ([`geom_brep::claim::some_point_as`], [`CLEAR`]): a [`ClearFace`]
/// holding the first point past the band on each side, or why none was.
pub(super) fn clear_of<T: Decide>(
    region: &Reach<T>,
    plane: &SplitPlane<T>,
    tilt: Option<MarginDiag>,
    band: Band,
) -> Result<ClearFace<T>, Unclear> {
    let against = plane.surface();
    let mut clear = ClearFace {
        below: None,
        above: None,
        tilt,
    };
    let mut unclear = Unclear {
        in_band: None,
        zero: None,
    };
    for &point in region.known() {
        match geom_brep::claim::some_point_as(region, point, &against, CLEAR, band) {
            Ok(claim) => {
                let slot = match claim.side() {
                    Some(NonzeroSign::Negative) => &mut clear.below,
                    Some(NonzeroSign::Positive) => &mut clear.above,
                    None => unreachable!(
                        "a point's stand-off from a plane is signed (`Cover::stand_off_range`)"
                    ),
                };
                slot.get_or_insert(claim);
            }
            Err(SomeRefused::InBand(diag)) => {
                unclear.in_band.get_or_insert(diag);
            }
            Err(SomeRefused::Zero(margin)) => {
                unclear.zero.get_or_insert(margin);
            }
            Err(SomeRefused::NotKnown | SomeRefused::NoDistance | SomeRefused::NothingShown(_)) => {
                unreachable!(
                    "a point the region lists is known on it, and its stand-off from a plane is \
                     signed"
                )
            }
        }
    }
    if clear.below.is_some() || clear.above.is_some() {
        Ok(clear)
    } else {
        Err(unclear)
    }
}

/// **How a face stands against the split plane** (module docs), its
/// region, normal and reach one sector's.
///
/// - A face of any kind every point of which is within the band
///   ([`FaceClaims`]): [`FaceAlignment::InPlane`].
/// - Any other plane face: [`FaceAlignment::Clear`] where the All door
///   proved it past the band, or the Some door does at a known point.
/// - Any other curved wall: the sine between its normal at the vertex and
///   the plane's, levered at its reach ([`COPLANAR`]):
///   [`FaceAlignment::Tangent`] where it decides zero; else the Some
///   door at its known points.
///
/// # Errors
///
/// The [`Indeterminate`] of a face in band, under the row it was read on:
///
/// - a plane face's stand-off range in the band with no known point past
///   it: the All door's, under [`COPLANAR`] (the range's far end in the
///   band) or [`COPLANAR_FLOOR`] (the far end past it, the floor in it);
/// - a curved wall's sine in the band, under [`COPLANAR`];
/// - a curved wall's sine past the band with no known point past it
///   ([`Unclear::refusal`]): a known point's read in the band, under
///   [`CLEAR`], else the sine and a known point's Zero, under
///   [`COPLANAR_STRADDLE`].
pub(super) fn face_alignment<T: Decide>(
    reach: &FaceReach<T>,
    plane: &SplitPlane<T>,
    band: Band,
) -> Result<FaceAlignment<T>, Indeterminate> {
    let region = reach.claimed.region();
    match &reach.claimed.claim {
        Ok(All::Zero(claim)) => Ok(FaceAlignment::InPlane(ParallelFace {
            claim: claim.clone(),
            normal: reach.normal,
            arm: reach.above,
            plane_normal: plane.normal,
        })),
        Ok(All::Nonzero(_)) | Err(_) if !reach.plane => wall_alignment(reach, plane, band),
        Ok(All::Nonzero(claim)) => {
            let mut clear = ClearFace {
                below: None,
                above: None,
                tilt: None,
            };
            let slot = match claim.side() {
                NonzeroSign::Negative => &mut clear.below,
                NonzeroSign::Positive => &mut clear.above,
            };
            *slot = region.known().iter().find_map(|&k| claim.at(k));
            Ok(FaceAlignment::Clear(clear))
        }
        Err(in_band) => clear_of(region, plane, None, band)
            .map(FaceAlignment::Clear)
            .map_err(|_| *in_band),
    }
}

/// **How a face stands against the split plane, read as a curved wall**
/// ([`face_alignment`]'s arm for one): tangent where the sine between its
/// normal at the vertex and the plane's, levered at its reach
/// ([`COPLANAR`]), decides zero; else clear at a known point past the
/// band.
///
/// # Errors
///
/// As [`face_alignment`]'s for a curved wall.
pub(super) fn wall_alignment<T: Decide>(
    reach: &FaceReach<T>,
    plane: &SplitPlane<T>,
    band: Band,
) -> Result<FaceAlignment<T>, Indeterminate> {
    let at = geom_brep::normal_alignment(
        COPLANAR,
        plane.normal.get(),
        reach.normal,
        reach.above,
        band,
    )?;
    let tilt = match at {
        NormalAlignment::Parallel(normal) => {
            return Ok(FaceAlignment::Tangent(TangentAtVertex { normal }));
        }
        NormalAlignment::Oblique(tilt) => tilt,
    };
    clear_of(reach.claimed.region(), plane, Some(tilt), band)
        .map(FaceAlignment::Clear)
        .map_err(|unclear| unclear.refusal(tilt, band))
}

/// Which side of the split plane a curved wall's material lies on, its
/// outward normal decided parallel to the plane's (`normal`): the sense
/// of `dir = +n_SP` against the wall, `Exits` ⇒ Below.
pub(super) fn material_side<T: Decide>(
    normal: geom_brep::ParallelNormal<T>,
) -> Result<(PlaneSide, MarginDiag), Indeterminate> {
    normal
        .sense()
        .map(side_of)
        .map_err(|escalation| escalation.diag())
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
