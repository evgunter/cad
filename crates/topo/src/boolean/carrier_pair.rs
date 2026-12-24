//! **The carrier-pair doors**: one cross-body face pair's carrier
//! verdict, on every kind the `Rest` table names ([`carrier_pair_relation`],
//! [`carrier_pair_decided`]), its planar restriction
//! ([`flush_pair_relation`]), the oriented descriptions they compare
//! ([`face_carrier_desc`](crate::face_normal::face_carrier_desc)) and the extent a verdict is consumed over
//! ([`pair_extent`]).

use geom_brep::{
    CarrierDesc, CarrierEqError, CarrierRelation, CarrierVerdict, ExtentBall, PairSide,
};
use geom_core::{Band, Decide, Point3};

use crate::Seat;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::face_normal::{face_plane, seated_carrier_desc};
use crate::face_reach::face_witnesses;
use crate::face_regions::{FaceRegions, face_ball};
use crate::live::BoundaryMember;

mod verdict;
use verdict::Over;
pub(in crate::boolean) use verdict::{CarrierUse, OneCarrierGlue};
pub use verdict::{FacesParted, UnpartedReading};
pub use verdict::{PairVerdict, SameCarrier};

geom_core::decisions! {
    /// What the face-pair door decides of a face against the other face's
    /// carrier.
    pub enum CarrierPairRead {
        /// Every point of the face lies on the carrier.
        EveryPoint,
        /// Every point of the face stands clear of the carrier.
        EveryFloor,
        /// A point known on the face stands clear of the carrier.
        SomePoint,
        /// A point looked for inside a plane face lies on the face's plane.
        InsidePoint,
    }
}

/// **The one flush-pair door**: the carrier ladder for a single
/// cross-body PLANAR face pair — [`carrier_pair_relation`] restricted
/// to two planes (descriptions through [`face_plane`], outward and
/// sense-folded, so REST contact is precisely the `SameOpposite`
/// verdict). It is that door, not a mirror of it: the
/// verdict, the `decide` sites and the lever are the ones every carrier
/// pair gets.
///
/// **This door has NO in-tree consumer.** Verify-at-use stopped
/// calling it at M9-1 and the flush detector followed when its scope
/// became the `Rest` ladder's; what to do about a published door with
/// no caller is `work/topo/flush-pair-relation-has-no-caller.md`.
///
/// `Err`: a face that is not a plane, which this door has no
/// description for ([`PairUnread::OutsideInventory`];
/// [`carrier_pair_relation`] is where a caller asks the same question
/// of any carrier the door reads), or whose extent cannot be read.
///
/// # Errors
///
/// [`PairUnread`], as above.
///
/// # Panics
///
/// Where a face resolves and its surface does not, or a link
/// [`carrier_pair_relation`] reads does not resolve: a torn surface is
/// not one outside the inventory.
pub fn flush_pair_relation<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> Result<Result<CarrierRelation, CarrierEqError>, PairUnread> {
    face_plane(a, fa).ok_or(PairUnread::OutsideInventory)?;
    face_plane(b, fb).ok_or(PairUnread::OutsideInventory)?;
    let read = carrier_pair_relation(a, fa, b, fb, band)?;
    Ok(read.map(|relation| {
        relation.unwrap_or_else(|| unreachable!("two planes' reading is a relation"))
    }))
}

/// Why a face pair has no carrier reading: the door's input, not a
/// verdict.
#[derive(Clone, Debug, PartialEq)]
pub enum PairUnread {
    /// A face's surface kind is outside the kinds the door describes
    /// ([`geom_brep::carrier_eq::INVENTORY`]) and the two are not both
    /// splines, or a key does not resolve: there is nothing to compare.
    OutsideInventory,
    /// The face's consumed extent cannot be read ([`pair_extent`]): its
    /// key does not resolve, its box has no claim to make (a pending
    /// face, a net that is not finite, a boundary edge with no sound box), or the ball
    /// around it does not read.
    Extent(PairSide),
    /// Two of the door's own readings of one face disagree: a point the
    /// placement door decided inside `face` (on `side`) stands past the
    /// band off the face's cover, which holds every point of the face
    /// ([`geom_brep::InsideRefused`]), or it or its gap is not a number. A body in
    /// mid-operation can hold such a face, so this is refused, not a
    /// panic. Two causes are known: a face whose sense and loop disagree,
    /// and a face whose boundary stands off its own carrier by more than
    /// the band.
    InsideDisagrees {
        /// The seat the face is on.
        side: PairSide,
        /// The face.
        face: FaceKey,
        /// How the two readings disagree.
        gap: Box<InsideGap>,
    },
}

/// How a point decided inside a face disagrees with the face's cover
/// ([`PairUnread::InsideDisagrees`]): the decision the refusal is, with
/// what it was decided on.
#[derive(Clone, Debug, PartialEq)]
pub enum InsideGap {
    /// The gap from the cover to the point is decided past the band: the
    /// one gap that is evidence the readings disagree.
    Past {
        /// The gap's margin, as its decision read it.
        gap: geom_core::MarginDiag,
        /// The point, with how it was placed.
        point: InsideWitness,
    },
    /// The gap is not a number.
    GapNotANumber {
        /// The refused reading of the gap.
        cause: geom_core::Indeterminate,
        /// The point, with how it was placed.
        point: InsideWitness,
    },
    /// The point is not a number: its coordinates as read.
    NotAPoint([geom_core::Told; 3]),
}

/// **A point the placement door decided inside a face**, as a refusal
/// quotes it ([`InsideGap`]): its coordinates, how it was placed, and the
/// margin that decided it on its plane, `None` on a curved face, whose
/// interior placement decides under its own rows.
#[derive(Clone, Debug, PartialEq)]
pub struct InsideWitness {
    /// The point's coordinates, as lengths.
    pub at: [geom_core::Told; 3],
    /// How it was placed in the face.
    pub placed: geom_brep::Placed,
    /// The margin that decided it on its plane.
    pub on_plane: Option<geom_core::MarginDiag>,
}

/// A point's coordinates, as a refusal tells them.
fn told_point<T: geom_core::Real>(p: geom_core::Point3<T>) -> [geom_core::Told; 3] {
    let length = |x: T| geom_core::Told::computed(&x, geom_core::Dimension::Length);
    [length(p.x), length(p.y), length(p.z)]
}

impl InsideGap {
    /// The refusal [`geom_brep::Reach::with_inside`] gave, as the pair's
    /// refusal quotes it.
    fn of<T: geom_core::Real>(refused: &geom_brep::InsideRefused<T>) -> Self {
        let witness = |point: &geom_brep::InsidePoint<T>| InsideWitness {
            at: told_point(point.point()),
            placed: point.how(),
            on_plane: point.margin(),
        };
        match refused {
            geom_brep::InsideRefused::NotAPoint(p) => Self::NotAPoint(told_point(*p)),
            geom_brep::InsideRefused::OffCover {
                point,
                gap: Ok(gap),
            } => Self::Past {
                gap: *gap,
                point: witness(point),
            },
            geom_brep::InsideRefused::OffCover {
                point,
                gap: Err(cause),
            } => Self::GapNotANumber {
                cause: *cause,
                point: witness(point),
            },
        }
    }
}

impl std::fmt::Display for InsideWitness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use geom_core::Tell;
        let n = geom_core::Notation::CANONICAL;
        let [x, y, z] = &self.at;
        write!(
            f,
            "the point ({}, {}, {})",
            x.told_in(n),
            y.told_in(n),
            z.told_in(n)
        )?;
        match (self.placed, self.on_plane) {
            (geom_brep::Placed::PlaneTrim, Some(margin)) => write!(
                f,
                ", decided on the face's plane at a margin of {margin} and held inside its boundary"
            ),
            (geom_brep::Placed::PlaneTrim, None) => {
                f.write_str(", decided on the face's plane and held inside its boundary")
            }
            (geom_brep::Placed::CurvedInterior, _) => {
                f.write_str(", placed by the curved face's interior placement")
            }
        }
    }
}

impl std::fmt::Display for InsideGap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use geom_core::Tell;
        match self {
            Self::Past { gap, point } => {
                write!(
                    f,
                    "{point}, stands off the face's cover by a gap decided past the band at {gap}"
                )
            }
            Self::GapNotANumber { cause, point } => {
                write!(
                    f,
                    "{point}: its gap to the face's cover is not a number ({cause})"
                )
            }
            Self::NotAPoint(at) => {
                let n = geom_core::Notation::CANONICAL;
                let [x, y, z] = at;
                write!(
                    f,
                    "the point ({}, {}, {}) is not a number",
                    x.told_in(n),
                    y.told_in(n),
                    z.told_in(n)
                )
            }
        }
    }
}

/// [`face_ball`] of a face read from another operand's frame: the ball
/// of its own cover, its centre mapped through the seat's motion.
fn seated_ball<T: geom_brep::ScalarLanes>(
    seat: Seat<'_, T>,
    face: FaceKey,
    band: Band,
) -> Option<ExtentBall<T>> {
    let ball = face_ball(seat.body(), face, band)?;
    Some(seat.motion().map_or(ball, |m| ball.moved(m)))
}

/// **A face pair's consumed extent** ([`geom_brep::ConsumedExtent`]), as
/// the carrier doors read it: one ball enclosing both faces
/// ([`pair_extent`]) for a verdict consumed on each, or, for a touch, the
/// ball about the two faces' meet ([`super::tangent_extent`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct PairExtent<T: geom_core::Real> {
    /// The ball the verdict is read over.
    pub(crate) reach: ExtentBall<T>,
    /// A glued tangency's shared run off its kept locus, the arm its
    /// second order is levered at ([`geom_brep::shared_run()`]); `None`
    /// for every other pair.
    pub(in crate::boolean) across: Option<super::GluedRun<T>>,
}

impl<T: geom_core::Real> PairExtent<T> {
    /// The extent as the ladder reads it.
    pub(crate) fn consumed(&self) -> geom_brep::ConsumedExtent<T> {
        geom_brep::ConsumedExtent::new(self.reach)
    }
}

/// [`PairExtent`] of `fa` on `a` and `fb` on `b`. Read on the operands
/// at rest: mid-operation, a face whose boundary carries null
/// scaffolding has no box to read, and the sites there take a glued
/// pair's extent from [`super::GluedPairs::reach_of`].
///
/// # Errors
///
/// The face whose extent cannot be read ([`PairUnread::Extent`]).
pub(crate) fn pair_extent<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> Result<PairExtent<T>, PairSide> {
    seated_extent((Seat::own(a), fa), (Seat::own(b), fb), band)
}

/// [`pair_extent`] of two faces each read from its seat.
fn seated_extent<T: geom_brep::ScalarLanes>(
    (a, fa): (Seat<'_, T>, FaceKey),
    (b, fb): (Seat<'_, T>, FaceKey),
    band: Band,
) -> Result<PairExtent<T>, PairSide> {
    let ball_a = seated_ball(a, fa, band).ok_or(PairSide::First)?;
    let ball_b = seated_ball(b, fb, band).ok_or(PairSide::Second)?;
    // Two readable balls enclose readably short of overflow, which the
    // larger reach is what tips; the second face takes the blame
    // rather than neither.
    let reach = ExtentBall::enclosing(&[ball_a, ball_b])
        .and_then(ExtentBall::readable)
        .ok_or(PairSide::Second)?;
    Ok(PairExtent {
        reach,
        across: None,
    })
}

/// **The one carrier-pair door**: [`flush_pair_relation`] for every
/// carrier kind the `Rest` table names.
///
/// Descriptions through [`face_carrier_desc`](crate::face_normal::face_carrier_desc), and each face's
/// region through [`crate::face_reach::face_region`]: a coincidence is
/// one where every point of each face is decided Zero against the other
/// face's carrier ([`verdict`]'s door). The operation's glue door reads
/// its pairs here, and so do the census and the merge.
///
/// Two spline faces are read on their nets; `None` where that does not
/// decide them one ([`PairVerdict::relation`]).
///
/// # Errors
///
/// [`PairUnread`]: a face whose surface kind is outside the door's
/// inventory, beside one that is not a spline too — there is nothing to
/// compare — or whose extent cannot be read. The door's own refusals ride
/// inside the `Ok`.
///
/// # Panics
///
/// Where a link of either face does not resolve: its surface
/// ([`face_carrier_desc`](crate::face_normal::face_carrier_desc)), its loops, their walks, or a boundary vertex's
/// point.
pub fn carrier_pair_relation<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> Result<Result<Option<CarrierRelation>, CarrierEqError>, PairUnread> {
    Ok(carrier_pair_decided(a, fa, b, fb, band)?.map(|verdict| verdict.relation()))
}

/// [`carrier_pair_relation`] with the reading that decided it
/// ([`CarrierVerdict`]): a coincidence's margin is the one the glue door
/// records, and the reading the coincidence door runs on two cells'
/// carriers in a replay at `Sym`, where the margin says whether the
/// symbolic tier proved every Zero the verdict stands on
/// ([`geom_core::MarginDiag::proven`]).
///
/// # Errors
///
/// As [`carrier_pair_relation`].
///
/// # Panics
///
/// As [`carrier_pair_relation`].
pub fn carrier_pair_decided<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> Result<Result<PairVerdict<T>, CarrierEqError>, PairUnread> {
    seated_pair_decided((Seat::own(a), fa), (Seat::own(b), fb), band)
}

/// [`carrier_pair_decided`] of two faces each read from its seat
/// (`[placement.frame]`): a reading between two operands, so each datum
/// it takes off a face (its carrier, its extent, its boundary points)
/// is mapped through that face's seat, and neither body moves.
///
/// # Errors
///
/// As [`carrier_pair_relation`].
///
/// # Panics
///
/// As [`carrier_pair_relation`].
pub fn seated_pair_decided<T: geom_brep::ScalarLanes>(
    (a, fa): (Seat<'_, T>, FaceKey),
    (b, fb): (Seat<'_, T>, FaceKey),
    band: Band,
) -> Result<Result<PairVerdict<T>, CarrierEqError>, PairUnread> {
    verdict::read((a, fa), (b, fb), Over::Pair, band)
}

/// [`carrier_pair_decided`] of two faces of the one body whose regions
/// `regions` holds, at their band, for a sweep that meets a face in many
/// pairs: the same reading, each region read once.
///
/// # Errors
///
/// As [`carrier_pair_decided`].
///
/// # Panics
///
/// As [`carrier_pair_decided`].
pub fn held_pair_decided<T: geom_brep::ScalarLanes>(
    regions: &mut FaceRegions<'_, T>,
    fa: FaceKey,
    fb: FaceKey,
) -> Result<Result<PairVerdict<T>, CarrierEqError>, PairUnread> {
    let (seat, band) = (Seat::own(regions.body()), regions.band());
    verdict::read((seat, fa), (seat, fb), Over::Held(regions), band)
}

/// **[`FacesParted`] of two plane faces of the one body whose regions
/// `regions` holds**: whether
/// each is parted from the other's carrier by a corner, read face by
/// face, for a reader whose question is the area the two faces share (the
/// census's planar pair arm), which is part of each face. A plane's
/// stand-off from another plane is farthest at a corner, so the boundary
/// alone answers. Read after [`held_pair_decided`] answered
/// [`PairVerdict::Two`], which stops at the first point past the band:
/// the second face's reading is paid only here.
///
/// # Errors
///
/// As [`carrier_pair_relation`].
///
/// # Panics
///
/// Where either face's carrier is not a plane; otherwise as
/// [`carrier_pair_relation`].
pub fn carrier_pair_faces_parted<T: geom_brep::ScalarLanes>(
    regions: &mut FaceRegions<'_, T>,
    fa: FaceKey,
    fb: FaceKey,
) -> Result<FacesParted, PairUnread> {
    verdict::faces_parted(regions, fa, fb)
}

/// **The glue's reading of a one-carrier pair**: [`carrier_pair_decided`]
/// over the faces the verdict moves as well as the two it decides, each
/// held against the other side's carrier over its own region, so it is
/// read once over everything it acts on
/// (`[coincidence.door]`). `moved` is the moving side and its faces
/// ([`super::glue::GlueCensus`]).
///
/// # Errors
///
/// As [`carrier_pair_decided`]; a moved face whose extent does not
/// read is its side's.
///
/// # Panics
///
/// As [`carrier_pair_decided`].
pub(super) fn carrier_pair_decided_over<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    moved: (super::Operand, &std::collections::BTreeSet<FaceKey>),
    band: Band,
) -> Result<Result<PairVerdict<T>, CarrierEqError>, PairUnread> {
    let over = Over::Moved(moved.0, moved.1);
    verdict::read((Seat::own(a), fa), (Seat::own(b), fb), over, band)
}

/// The two faces' carrier descriptions, each read from its seat
/// ([`seated_carrier_desc`]), read before their extent: a kind outside the
/// inventory has no extent to read.
fn seated_carriers<T: Decide>(
    (a, fa): (Seat<'_, T>, FaceKey),
    (b, fb): (Seat<'_, T>, FaceKey),
) -> Result<(CarrierDesc<T>, CarrierDesc<T>), PairUnread> {
    Ok((
        seated_carrier_desc(a, fa).ok_or(PairUnread::OutsideInventory)?,
        seated_carrier_desc(b, fb).ok_or(PairUnread::OutsideInventory)?,
    ))
}

/// **Two planar faces' verdict over the ball enclosing them**, each
/// read from its seat: the carrier ladder with no face read
/// ([`geom_brep::carrier_eq::pair_door_reading`]), so the two
/// planes' displacement is bounded over the ball by
/// `‖n₁ × n₂‖·R + |e|`. `None` where either face is not on a plane.
///
/// # Errors
///
/// As [`carrier_pair_relation`]'s [`PairUnread`].
pub fn seated_planes_over_ball<T: geom_brep::ScalarLanes>(
    (a, fa): (Seat<'_, T>, FaceKey),
    (b, fb): (Seat<'_, T>, FaceKey),
    band: Band,
) -> Result<Option<Result<CarrierVerdict, CarrierEqError>>, PairUnread> {
    let (ca, cb) = seated_carriers((a, fa), (b, fb))?;
    if !matches!((&ca, &cb), (CarrierDesc::Plane(_), CarrierDesc::Plane(_))) {
        return Ok(None);
    }
    let extent = seated_extent((a, fa), (b, fb), band).map_err(PairUnread::Extent)?;
    let reading = geom_brep::carrier_eq::pair_door_reading(&ca, &cb, &extent.consumed(), band);
    Ok(Some(
        reading.map(geom_brep::carrier_eq::PairDoorReading::verdict),
    ))
}

/// **The arm the carrier ladder levers the pair's angular data at**
/// ([`geom_brep::carrier_eq::consumed_arm`]): the reach of the ball
/// enclosing both faces, from the pivot the ladder reads the pair's
/// position datum at (two cylinders: the foot of the ball's centre on
/// the second axis). A reader deciding the same tilt on its own reading
/// of the two carriers levers it here, so the two judge one tilt alike.
/// The face-pair door ([`carrier_pair_decided`]) levers no datum: it
/// holds each face against the other's carrier over its own region. Each face is read from its seat
/// ([`Seat`]): its body as it stands, its carrier and boundary through
/// the seat's motion, so no operand is moved to read it.
///
/// # Errors
///
/// As [`carrier_pair_relation`]'s [`PairUnread`].
pub fn carrier_pair_arm<T: geom_brep::ScalarLanes>(
    (a, fa): (Seat<'_, T>, FaceKey),
    (b, fb): (Seat<'_, T>, FaceKey),
    band: Band,
) -> Result<geom_core::Lever<T>, PairUnread> {
    let (ca, cb) = seated_carriers((a, fa), (b, fb))?;
    let extent = seated_extent((a, fa), (b, fb), band).map_err(PairUnread::Extent)?;
    Ok(geom_brep::carrier_eq::consumed_arm(&ca, &cb, extent.reach))
}

/// **Two cylinder faces' data, as the carrier ladder reads them**: the tilt levered at the pair's arm ([`carrier_pair_arm`]),
/// the second axis's offset at the foot of the pair's extent, and the
/// radii's difference, from the one computation the ladder reads them
/// by. A reader deciding one cylinder under its own names reads them
/// here, so it reads the ladder's data, each face read from its seat
/// ([`seated_pair_decided`]); the face-pair door decides by its claims,
/// not these data. `None` where
/// either face is not on a cylinder.
///
/// # Errors
///
/// As [`carrier_pair_relation`]'s [`PairUnread`].
pub fn cylinder_pair_data<T: geom_brep::ScalarLanes>(
    (a, fa): (Seat<'_, T>, FaceKey),
    (b, fb): (Seat<'_, T>, FaceKey),
    band: Band,
) -> Result<Option<geom_brep::CylinderPairData<T>>, PairUnread> {
    let (ca, cb) = seated_carriers((a, fa), (b, fb))?;
    let extent = seated_extent((a, fa), (b, fb), band).map_err(PairUnread::Extent)?;
    Ok(geom_brep::carrier_eq::cylinder_data_at(
        &ca,
        &cb,
        extent.reach,
    ))
}

/// The midpoint of each certified edge of `face`'s boundary
/// ([`geom_brep::EdgeCurve::mid_point`], as `crate::stands` takes them):
/// a point on the face, inside its boundary edge, where two faces whose
/// vertices all lie on circles both carriers hold part
/// (`work/splitdoor/the-torus-witness-reads-only-vertices-two-tori-share.md`).
fn edge_midpoints<T: Decide>(body: &Body<T>, face: FaceKey) -> Vec<Point3<T>> {
    body.face(face)
        .map(|f| {
            f.boundary()
                .filter_map(|member| match member {
                    BoundaryMember::Edge { edge, .. } => {
                        edge.certified().map(geom_brep::EdgeCurve::mid_point)
                    }
                    BoundaryMember::Isolated { .. } => None,
                })
                .collect()
        })
        .unwrap_or_default()
}
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::entity::EntityId;
    use crate::entity::LoopBoundary;
    use crate::face_normal::face_carrier_desc;
    use crate::face_reach::face_witnesses;
    use geom_core::Tol;

    /// **The carrier reads answer a caller's stale face `None` and panic
    /// on a torn link past it.** A face the body once held, freed so the
    /// body around it is sound, reads no carrier, ball or witnesses; a
    /// live face whose surface was dropped panics in `face_carrier_desc` and
    /// `face_ball` naming the surface, and one whose boundary vertex lost
    /// its point panics in `face_witnesses` naming the point. A read that
    /// took either tear for an absent record would answer instead.
    #[test]
    fn the_carrier_reads_answer_a_stale_face_none_and_panic_on_a_torn_link() {
        use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};
        let band = Band::linear(Tol::witness()).unwrap();
        let fresh = || crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let mut body = fresh();
        let (face, data) = body.faces().next().map(|(k, f)| (k, f.clone())).unwrap();
        let stale = body.faces.insert(data.clone());
        body.faces.remove(stale);
        assert!(
            face_carrier_desc(&body, face).is_some()
                && face_ball(&body, face, band).is_some()
                && face_witnesses(&body, face).is_some(),
            "the live face reads"
        );
        assert!(
            face_carrier_desc(&body, stale).is_none(),
            "face_carrier_desc, stale"
        );
        assert!(face_ball(&body, stale, band).is_none(), "face_ball, stale");
        assert!(
            face_witnesses(&body, stale).is_none(),
            "face_witnesses, stale"
        );

        body.surfaces.remove(data.surface);
        let surface = format!("{}'s surface names", EntityId::Face(face));
        assert_torn_op_panics("face_carrier_desc", &mut body, &[&surface, ROW_FOUR], |b| {
            face_carrier_desc(b, face)
        });
        assert_torn_op_panics("face_ball", &mut body, &[&surface, ROW_FOUR], |b| {
            face_ball(b, face, band)
        });

        let mut body = fresh();
        let LoopBoundary::Cycle { first } = body.get_loop(data.outer).unwrap().boundary else {
            panic!("the cube's faces are bounded by cycles");
        };
        let vertex = body.get_half_edge(first).unwrap().start;
        let point = body.get_vertex(vertex).unwrap().point;
        body.points.remove(point);
        let named = format!("{}'s point names", EntityId::Vertex(vertex));
        assert_torn_op_panics("face_witnesses", &mut body, &[&named, ROW_FOUR], |b| {
            face_witnesses(b, face)
        });
    }

    /// **A pair reads through the held balls as it reads alone**, over
    /// every ordered pair of a brick's faces, margins included: its
    /// planes two carriers, one face re-described on its neighbour's
    /// plane (one carrier), one on a sphere whose centre is not finite
    /// (no extent, refused on the side it stands on, against a plane
    /// too), and one on a spline (outside the inventory, against the face
    /// with no extent too).
    #[test]
    fn a_pair_reads_through_the_held_balls_as_it_reads_alone() {
        use crate::test_support_fixtures::{brick, dome};
        let band = Band::linear(Tol::witness()).unwrap();
        let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let (plane, on_it, unread, spline) = (faces[0], faces[1], faces[2], faces[3]);
        let kept = body.proven_face(plane).expect_described().clone();
        let mut set = |f: FaceKey, surface| {
            let key = body.faces[f].surface;
            *body.surface_mut(key).unwrap() = surface;
        };
        set(on_it, kept);
        set(spline, geom::Surface::Nurbs(dome().into()));
        set(
            unread,
            geom::Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(f64::NAN, 0.0, 0.0),
                    geom_core::Vec3::unit_z(),
                    geom_core::Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(1.0, Tol::witness()),
            },
        );
        let mut regions = FaceRegions::of(&body, band);
        let mut said = Vec::new();
        for &fa in &faces {
            for &fb in &faces {
                let held = held_pair_decided(&mut regions, fa, fb);
                let alone = carrier_pair_decided(&body, fa, &body, fb, band);
                assert_eq!(
                    format!("{held:?}"),
                    format!("{alone:?}"),
                    "({fa:?}, {fb:?})"
                );
                said.push(((fa, fb), held));
            }
        }
        let of = |pair| &said.iter().find(|(at, _)| *at == pair).unwrap().1;
        assert!(matches!(of((plane, on_it)), Ok(Ok(PairVerdict::One(_)))));
        assert!(
            said.iter()
                .any(|(_, read)| matches!(read, Ok(Ok(PairVerdict::Two(_)))))
        );
        for (pair, unread) in [
            ((unread, plane), PairUnread::Extent(PairSide::First)),
            ((plane, unread), PairUnread::Extent(PairSide::Second)),
            ((unread, spline), PairUnread::OutsideInventory),
        ] {
            assert_eq!(of(pair).as_ref().err(), Some(&unread), "{pair:?}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod lever_rows {
    use super::*;
    use crate::boxes::tests::torus_wall;
    use crate::contact::ContactRefusal;
    use crate::face_normal::face_carrier_desc;
    use crate::test_support::{CylFrame, cyl_wall_sheet};
    use geom_core::{Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn door(
        a: &Body<f64>,
        fa: FaceKey,
        b: &Body<f64>,
        fb: FaceKey,
    ) -> Result<crate::contact::RestVerdict, ContactRefusal> {
        crate::boolean::rest_pair_verdict(a, fa, b, fb, band())
    }

    /// Two carriers, on the datum decided apart.
    fn apart(read: &Result<crate::contact::RestVerdict, ContactRefusal>) -> bool {
        matches!(
            read,
            Ok(crate::contact::RestVerdict::Ruled(
                crate::contact::RestRuling {
                    row: crate::contact::RestRow::TwoCarriers,
                    by: Some(_),
                }
            ))
        )
    }

    /// The verdict's kind, for a comparison across frames.
    fn kind(read: &Result<Result<PairVerdict<f64>, CarrierEqError>, PairUnread>) -> &'static str {
        match read {
            Ok(Ok(PairVerdict::One(_))) => "one",
            Ok(Ok(PairVerdict::Two(_))) => "apart",
            Ok(Ok(PairVerdict::TwoKinds)) => "two kinds",
            Ok(Ok(PairVerdict::NoOneRecord(_))) => "no one record",
            Ok(Ok(PairVerdict::NetsUndecided(_))) => "nets undecided",
            Ok(Err(CarrierEqError::Undecided { .. })) => "undecided",
            Ok(Err(_)) => "refused",
            Err(_) => "unread",
        }
    }

    /// A motion off every axis: a turn about a skew axis, then a slide.
    fn skew() -> geom_core::RigidMotion<f64> {
        let axis = geom_core::UnitVec3::new(
            Vec3::new(1.0, -2.0, 0.5),
            geom_core::test_support::StandIn::Reading,
            band(),
        )
        .unwrap();
        geom_core::RigidMotion::translation(Vec3::new(7.0, -3.0, 4.0))
            .unwrap()
            .compose(geom_core::RigidMotion::rotation(axis, 0.9).unwrap())
            .unwrap()
    }

    /// **A torus pair across two frames reads as it reads in one**
    /// (`[placement.frame]`): [`a_torus_tilt_is_read_at_the_patch`]'s
    /// tilted twin, held in its own coordinates off the first by a skew
    /// motion and read back through its seat at that motion
    /// ([`seated_pair_decided`]), gives the verdict the twin gives where
    /// it stands: undecided at `0.6·Kε`, apart at `2·Kε` (the corner
    /// witnesses past the band).
    ///
    /// *Breaks if* the twin's boundary witnesses are left in its own
    /// coordinates (every corner metres off the first torus: apart at
    /// `0.6·Kε` too), or its extent ball is read where the twin's body
    /// stands (a reach of metres, and the ring's reading moves with it).
    #[test]
    fn a_torus_pair_across_two_frames_reads_as_in_one() {
        let m = skew();
        for k in [0.6, 2.0] {
            let theta = k * band().escalate();
            let (u, v) = ((0.3, 1.9), (-0.7, 0.8));
            let (a, fa) = torus_wall(
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::unit_x(),
                2.0,
                0.5,
                u,
                v,
            );
            let (mut b, fb) = torus_wall(
                Point3::origin(),
                Vec3::new(theta.sin(), 0.0, theta.cos()),
                Vec3::new(theta.cos(), 0.0, -theta.sin()),
                2.0,
                0.5,
                u,
                v,
            );
            let sense = a.get_face(fa).unwrap().sense;
            b.set_face_sense(fb, !sense).unwrap();
            let here = kind(&carrier_pair_decided(&a, fa, &b, fb, band()));
            // The twin built where the motion's inverse puts it.
            let back = m.inverse().unwrap();
            let (mut own, fo) = torus_wall(
                back.transform_point(Point3::origin()),
                back.transform_vec(Vec3::new(theta.sin(), 0.0, theta.cos())),
                back.transform_vec(Vec3::new(theta.cos(), 0.0, -theta.sin())),
                2.0,
                0.5,
                u,
                v,
            );
            own.set_face_sense(fo, !sense).unwrap();
            let seated = kind(&seated_pair_decided(
                (Seat::own(&a), fa),
                (Seat::at(&own, m), fo),
                band(),
            ));
            assert_eq!(
                seated, here,
                "{k}·Kε: the twin read through its seat reads as it reads where it stands"
            );
            assert_eq!(
                here,
                if k < 1.0 { "undecided" } else { "apart" },
                "{k}·Kε: the premise, the witnessed tilt's two verdicts"
            );
        }
    }

    /// Whether `two`'s point is a point known on `face` of `body`'s own
    /// region ([`crate::face_reach::face_region`]).
    fn known_on(two: &geom_brep::claim::SomeNonzero<f64>, body: &Body<f64>, face: FaceKey) -> bool {
        two.over(&crate::face_reach::face_region(body, face, band()).unwrap())
    }

    /// **Two torus faces apart are a point of one inside or outside the
    /// other, with its side.** The patch of the 2 × 0.5 torus against the
    /// same patch of a torus whose tube is `20·Kε` fatter: every point of
    /// the first stands inside the second's tube. The door reads two
    /// carriers at a point known on the first face, on the inside
    /// (negative), and its bound from below past the band. Red where the
    /// point's stand-off is read as a magnitude (its side lost), or the
    /// point is one of neither face.
    #[test]
    fn two_torus_faces_apart_keep_the_point_and_its_side() {
        let fat = 20.0 * band().escalate();
        let (u, v) = ((0.3, 1.9), (-0.7, 0.8));
        let wall = |minor| {
            torus_wall(
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::unit_x(),
                2.0,
                minor,
                u,
                v,
            )
        };
        let ((a, fa), (b, fb)) = (wall(0.5), wall(0.5 + fat));
        let read = carrier_pair_decided(&a, fa, &b, fb, band());
        let Ok(Ok(PairVerdict::Two(two))) = &read else {
            panic!("two carriers: {read:?}")
        };
        assert_eq!(
            two.side(),
            Some(geom_core::NonzeroSign::Negative),
            "inside the fatter tube"
        );
        assert!(
            two.floor() > band().escalate(),
            "past the band: {}",
            two.floor()
        );
        assert!(known_on(two, &a, fa), "a point known on the first face");
    }

    /// **Two carriers are a known point of either face past the band.** A
    /// unit square on `z = 0` and a rectangle 20 along `y` on the plane
    /// through its centre line turned `1.5·ε` per unit about `x`: every
    /// point of the square stands within `0.75·ε` of the rectangle's
    /// plane, and the rectangle's far corners `15·ε` off the square's. The
    /// door reads two carriers at a point known on the rectangle. Red where
    /// it asks the first face's points only (the pair reads in band), or
    /// hands a point of neither face.
    #[test]
    fn two_carriers_are_a_known_point_of_either_face() {
        let tol = Tol::witness();
        let theta = 1.5 * band().zero();
        let square = crate::test_support_fixtures::mapped_cube::<f64>(
            |x, y, z| Point3::new(x - 0.5, y - 0.5, z - 1.0),
            tol,
        );
        let rectangle = crate::test_support_fixtures::mapped_cube::<f64>(
            move |x, y, z| {
                let (y, z) = (20.0 * y - 10.0, z);
                Point3::new(x - 0.5, y, theta * y + z)
            },
            tol,
        );
        let (fa, fb) = (
            crate::test_support_fixtures::face_facing(&square, 1.0),
            crate::test_support_fixtures::face_facing(&rectangle, -1.0),
        );
        let read = carrier_pair_decided(&square, fa, &rectangle, fb, band());
        let Ok(Ok(PairVerdict::Two(two))) = &read else {
            panic!("two carriers: {read:?}")
        };
        assert!(
            known_on(two, &rectangle, fb) && !known_on(two, &square, fa),
            "a point known on the rectangle: {:?}",
            two.point()
        );
        assert!(
            two.floor() > band().escalate(),
            "past the band: {}",
            two.floor()
        );
    }

    /// **A face's extent read through its seat encloses the placed face**:
    /// a torus patch read through a skew motion from where its inverse
    /// puts it. The ball is its own cover's, its centre mapped, so not the
    /// placed face's own ball to the bit (each frame's cover boxes the
    /// face along its own axes), but it holds every point of the placed
    /// patch and is a lever of the pair's size.
    ///
    /// *Breaks if* the seated ball is read where the patch's body stands
    /// (its centre metres off the placed patch).
    #[test]
    fn a_seated_extent_holds_the_placed_face() {
        let m = skew();
        let back = m.inverse().unwrap();
        let (u, v) = ((0.3, 1.9), (-0.7, 0.8));
        let wall = |c: Point3<f64>, z: Vec3<f64>, x: Vec3<f64>| torus_wall(c, z, x, 2.0, 0.5, u, v);
        let (a, fa) = wall(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        // The second patch where it stands, and built where the motion's
        // inverse puts it.
        let lift = Point3::new(0.0, 0.0, 1.0);
        let (b, fb) = wall(lift, Vec3::unit_z(), Vec3::unit_x());
        let (own, fo) = wall(
            back.transform_point(lift),
            back.transform_vec(Vec3::unit_z()),
            back.transform_vec(Vec3::unit_x()),
        );
        let held = pair_extent(&a, fa, &b, fb, band()).unwrap().reach;
        let seated = seated_extent((Seat::own(&a), fa), (Seat::at(&own, m), fo), band())
            .unwrap()
            .reach;
        // Two asserts, two pins: the containment below is what an
        // unmoved ball fails, and the size after it is what a ball grown
        // to hold both frames fails, which passes the containment.
        // Every point of the placed patch, on a grid over its parameters.
        let n = 24;
        for i in 0..=n {
            for j in 0..=n {
                let uu = u.0 + (u.1 - u.0) * f64::from(i) / f64::from(n);
                let vv = v.0 + (v.1 - v.0) * f64::from(j) / f64::from(n);
                let r = 2.0 + 0.5 * vv.cos();
                let p = Point3::new(r * uu.cos(), r * uu.sin(), 1.0 + 0.5 * vv.sin());
                let off = (p - seated.center()).norm() - seated.radius();
                assert!(
                    off <= 1e-9,
                    "the seated ball {seated:?} holds the placed patch's point {p:?} ({off} out)"
                );
            }
        }
        assert!(
            seated.radius() <= 2.0 * held.radius(),
            "the seated ball {seated:?} is a lever of the pair's size, not of its frames' ({held:?})"
        );
    }

    /// A torus of `R + r = 2.5 m` against its twin tilted by `θ` about
    /// `y` through the shared centre. At `θ = 0.6·Kε`, in band at one
    /// metre, the tilt moves the tube's core circle by `θ·R = 1.2·Kε`,
    /// past the band, but at the ring's far side, off the patch, and no
    /// corner of the patch stands past the band from the twin: the door
    /// escalates. At `2·Kε` a corner stands past it, and the door reads
    /// two carriers and contradicts.
    #[test]
    fn a_torus_tilt_is_read_at_the_patch() {
        for (k, witnessed) in [(0.6, false), (2.0, true)] {
            let theta = k * band().escalate();
            let (u, v) = ((0.3, 1.9), (-0.7, 0.8));
            let (a, fa) = torus_wall(
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::unit_x(),
                2.0,
                0.5,
                u,
                v,
            );
            let (mut b, fb) = torus_wall(
                Point3::origin(),
                Vec3::new(theta.sin(), 0.0, theta.cos()),
                Vec3::new(theta.cos(), 0.0, -theta.sin()),
                2.0,
                0.5,
                u,
                v,
            );
            let sense = a.get_face(fa).unwrap().sense;
            b.set_face_sense(fb, !sense).unwrap();
            assert_ne!(
                b.get_face(fb).unwrap().sense,
                sense,
                "{k}·Kε: the twin is the opposed face"
            );
            let read = door(&a, fa, &b, fb);
            if witnessed {
                assert!(
                    apart(&read),
                    "{k}·Kε: a corner past the band reads the carriers apart: {read:?}"
                );
            } else {
                assert!(
                    matches!(read, Err(ContactRefusal::Escalated { .. })),
                    "{k}·Kε: the swing at the ring is no evidence over the patch: {read:?}"
                );
            }
        }
    }

    /// A 10 m cylinder wall against its twin tilted by `0.5·K·ε` about
    /// `y` through the shared axis point at its foot: `0.5·Kε` at one
    /// metre, while the far rim stands `5·Kε` off.
    #[test]
    fn a_cylinder_tilt_is_read_at_the_far_rim() {
        let tol = Tol::witness();
        let theta = 0.5 * band().escalate();
        let (u, v) = ((0.2, 1.6), (0.0, 10.0));
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), u, v, tol);
        let mut b = Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), u, v, tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let read = door(&a, fa, &b, fb);
        assert!(
            apart(&read),
            "the tilt at the far rim reads the carriers apart: {read:?}"
        );
    }

    /// **The pair's arm is the one the ladder levers the cylinder tilt
    /// at** ([`carrier_pair_arm`]). A 2 m cylinder wall against its twin
    /// tilted about `y` through the shared axis point, by the angle the
    /// arm puts in the middle of the band (`√(zero·escalate) / arm`): the
    /// tilt levered at the arm is in band, and the face-pair door, holding
    /// each wall against the other's cylinder over its own cover, reads
    /// the pair in band too.
    #[test]
    fn the_pair_arm_is_the_arm_the_cylinder_tilt_is_levered_at() {
        use super::verdict::PAIR_EVERY_POINT;
        use geom_brep::CoincidenceMeasure;
        let tol = Tol::witness();
        let (u, v) = ((0.2, 1.6), (0.0, 2.0));
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), u, v, tol);
        // Each sheet sided by its loop, so each face holds its own patch.
        crate::test_support_fixtures::set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
        let sense = geom_brep::FaceSense::ALONG;
        let twin = |theta: f64| {
            let mut b = Body::<f64>::new();
            let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), u, v, tol);
            crate::test_support_fixtures::set_sheet_sense(&mut b, fb, !sense, tol);
            (b, fb)
        };
        let (b, fb) = twin(0.0);
        let level = carrier_pair_arm((Seat::own(&a), fa), (Seat::own(&b), fb), band())
            .unwrap()
            .length();
        let theta = (band().zero() * band().escalate()).sqrt() / level;
        let (b, fb) = twin(theta);
        let arm = carrier_pair_arm((Seat::own(&a), fa), (Seat::own(&b), fb), band())
            .unwrap()
            .length();
        let (
            Some(CarrierDesc::Cylinder { axis: a1, .. }),
            Some(CarrierDesc::Cylinder { axis: a2, .. }),
        ) = (face_carrier_desc(&a, fa), face_carrier_desc(&b, fb))
        else {
            panic!("two cylinder walls read as cylinders")
        };
        let levered = a1.get().cross(a2.get()).norm() * arm;
        assert!(
            band().zero() < levered && levered < band().escalate(),
            "the tilt at the arm is in band: {levered:e}"
        );
        match carrier_pair_decided(&a, fa, &b, fb, band()) {
            Ok(Err(CarrierEqError::Undecided {
                coincidence: CoincidenceMeasure::Undecided(diag),
                ..
            })) => assert_eq!(
                diag.predicate,
                Some(PAIR_EVERY_POINT[0].erased()),
                "{diag:?}"
            ),
            other => panic!("the tilt in band escalates at the face-pair door: {other:?}"),
        }
    }

    /// **The data the door hands out are the ladder's**
    /// ([`cylinder_pair_data`]). A 1 m wall against a twin that differs in
    /// every datum: its axis tilted by `0.3·zero / arm` about `y`, slid
    /// `1.2·zero` along the diagonal of `x` and `y`, its radius `0.4·zero`
    /// larger. The tilt and the radius decide Zero, so the ladder reads
    /// the offset, finds it in band, and escalates on it: the refusal's
    /// margin is the door's `offset`, bit for bit; the face-pair door,
    /// holding each wall against the other's cylinder, reads it in band. The door's `tilt` is
    /// `|a1 × a2|` at the door's own arm ([`carrier_pair_arm`]), and its
    /// `radius` is the radii's difference, both nonzero, so a door read at
    /// another arm or another extent reads other numbers here.
    #[test]
    fn the_cylinder_pair_data_are_the_ladders() {
        use super::verdict::PAIR_EVERY_POINT;
        use geom_brep::CoincidenceMeasure;
        let tol = Tol::witness();
        let e = band().zero();
        let (u, v) = ((0.2, 1.6), (0.0, 1.0));
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), u, v, tol);
        // Each sheet sided by its loop, so each face holds its own patch.
        crate::test_support_fixtures::set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
        let sense = geom_brep::FaceSense::ALONG;
        let twin = |theta: f64| {
            let tilted = CylFrame::tilted(1.0 + 0.4 * e, theta);
            let mut b = Body::<f64>::new();
            let frame = CylFrame {
                origin: Point3::new(1.2 * e / 2f64.sqrt(), 1.2 * e / 2f64.sqrt(), 0.0),
                ..tilted
            };
            let fb = cyl_wall_sheet(&mut b, frame, u, v, tol);
            crate::test_support_fixtures::set_sheet_sense(&mut b, fb, !sense, tol);
            (b, fb)
        };
        let (b, fb) = twin(0.0);
        let level = carrier_pair_arm((Seat::own(&a), fa), (Seat::own(&b), fb), band())
            .unwrap()
            .length();
        let (b, fb) = twin(0.3 * e / level);
        let arm = carrier_pair_arm((Seat::own(&a), fa), (Seat::own(&b), fb), band())
            .unwrap()
            .length();
        let data = cylinder_pair_data((Seat::own(&a), fa), (Seat::own(&b), fb), band())
            .unwrap()
            .expect("two cylinder walls");
        let (
            Some(CarrierDesc::Cylinder {
                axis: a1,
                radius: r1,
                ..
            }),
            Some(CarrierDesc::Cylinder {
                axis: a2,
                radius: r2,
                ..
            }),
        ) = (face_carrier_desc(&a, fa), face_carrier_desc(&b, fb))
        else {
            panic!("two cylinder walls read as cylinders")
        };
        assert_eq!(
            data.tilt.value(),
            a1.get().cross(a2.get()).norm() * arm,
            "the tilt at the arm"
        );
        assert_eq!(data.radius.value(), r1 - r2, "the radii's difference");
        assert!(
            data.tilt.value() != 0.0 && data.radius.value() != 0.0,
            "every datum nonzero: {data:?}"
        );
        let (ca, cb) = (
            face_carrier_desc(&a, fa).unwrap(),
            face_carrier_desc(&b, fb).unwrap(),
        );
        let extent = pair_extent(&a, fa, &b, fb, band()).unwrap();
        match geom_brep::carrier_eq::pair_door_reading(&ca, &cb, &extent.consumed(), band()) {
            Err(CarrierEqError::Undecided {
                coincidence: CoincidenceMeasure::Undecided(diag),
                ..
            }) => {
                assert_eq!(
                    diag.predicate,
                    Some(geom_brep::CarrierEqRead::CylAxisOffset.erased()),
                    "{diag:?}"
                );
                assert_eq!(
                    diag.margin,
                    geom_core::MarginDiag::value(data.offset.value()),
                    "the ladder's offset is the door's: {diag:?}"
                );
            }
            other => panic!("an offset in band escalates on the ladder: {other:?}"),
        }
        match carrier_pair_decided(&a, fa, &b, fb, band()) {
            Ok(Err(CarrierEqError::Undecided {
                coincidence: CoincidenceMeasure::Undecided(diag),
                ..
            })) => assert_eq!(
                diag.predicate,
                Some(PAIR_EVERY_POINT[0].erased()),
                "{diag:?}"
            ),
            other => panic!("the face-pair door reads the pair in band: {other:?}"),
        }
    }

    /// **Two planes are read over the ball enclosing them**: a long thin
    /// top face, `10 × 0.1`, and its twin turned about the face's long
    /// centre line by `0.9·zero` at the pair's arm and lifted `0.5·zero`.
    /// Over the faces their gap is the lift and `0.05` of the turn, so the
    /// face-pair door reads one carrier; over the ball the bound is the
    /// turn at the arm and the lift, `1.4·zero`, in band, so the ball read
    /// is undecided. A cylinder wall beside a plane reads `None`. Red
    /// where the ball read takes the faces' gap, or reads a pair off a
    /// plane.
    #[test]
    fn two_planes_are_read_over_their_ball() {
        use crate::test_support_fixtures::{brick, face_facing};
        let tol = Tol::witness();
        let zero = band().zero();
        let a = brick::<f64>((0.0, 10.0), (0.0, 0.1), (0.0, 1.0), tol);
        let fa = face_facing(&a, 1.0);
        let x = geom_core::UnitVec3::new(
            Vec3::new(1.0, 0.0, 0.0),
            geom_core::test_support::StandIn::Reading,
            band(),
        )
        .unwrap();
        let line = Vec3::new(0.0, 0.05, 1.0);
        let twin = |theta: f64| {
            geom_core::RigidMotion::translation(line + Vec3::new(0.0, 0.0, 0.5 * zero))
                .unwrap()
                .compose(geom_core::RigidMotion::rotation(x, theta).unwrap())
                .unwrap()
                .compose(geom_core::RigidMotion::translation(-line).unwrap())
                .unwrap()
        };
        let arm = carrier_pair_arm((Seat::own(&a), fa), (Seat::at(&a, twin(0.0)), fa), band())
            .unwrap()
            .length();
        let (a_in, b_in) = (
            (Seat::own(&a), fa),
            (Seat::at(&a, twin(0.9 * zero / arm)), fa),
        );
        let faces = seated_pair_decided(a_in, b_in, band());
        assert!(
            matches!(faces, Ok(Ok(PairVerdict::One(_)))),
            "the faces read one carrier: {faces:?}"
        );
        let ball = seated_planes_over_ball(a_in, b_in, band());
        assert!(
            matches!(ball, Ok(Some(Err(CarrierEqError::Undecided { .. })))),
            "the ball's bound is in band: {ball:?}"
        );
        let mut c = Body::<f64>::new();
        let fc = cyl_wall_sheet(
            &mut c,
            CylFrame::canonical(1.0),
            (0.2, 1.6),
            (0.0, 1.0),
            tol,
        );
        assert!(
            matches!(
                seated_planes_over_ball((Seat::own(&c), fc), a_in, band()),
                Ok(None)
            ),
            "a cylinder wall is no plane"
        );
    }

    /// **A torus pair in band over its patch escalates.** The torus
    /// lever row's `0.6·Kε` tilt: every point of the patch (sampled on a
    /// 41×41 grid of its chart) stands within `Kε` of the tilted twin's
    /// carrier, so the two faces are in band of each other over their
    /// whole extent. The tilt levered at the major radius parts the ring
    /// at its far side, off the patch, so it is no evidence here; only
    /// the displacement's lower bound could part them, and it does not.
    #[test]
    fn a_torus_pair_in_band_over_its_patch_escalates() {
        let k = 0.6;
        let theta = k * band().escalate();
        let (u, v) = ((0.3, 1.9), (-0.7, 0.8));
        let (big, small) = (2.0, 0.5);
        let (a, fa) = torus_wall(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            big,
            small,
            u,
            v,
        );
        let (mut b, fb) = torus_wall(
            Point3::origin(),
            Vec3::new(theta.sin(), 0.0, theta.cos()),
            Vec3::new(theta.cos(), 0.0, -theta.sin()),
            big,
            small,
            u,
            v,
        );
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        // The distance from `p` to the twin: `p` turned back by θ about y,
        // read against the untilted torus.
        let to_twin = |x: f64, y: f64, z: f64| {
            let (s, c) = theta.sin_cos();
            let (x, z) = (c * x - s * z, s * x + c * z);
            let rho = (x * x + y * y).sqrt();
            (((rho - big).powi(2) + z * z).sqrt() - small).abs()
        };
        let n = 40;
        let mut worst: f64 = 0.0;
        for i in 0..=n {
            for j in 0..=n {
                let uu = u.0 + (u.1 - u.0) * f64::from(i) / f64::from(n);
                let vv = v.0 + (v.1 - v.0) * f64::from(j) / f64::from(n);
                let r = big + small * vv.cos();
                worst = worst.max(to_twin(r * uu.cos(), r * uu.sin(), small * vv.sin()));
            }
        }
        let read = door(&a, fa, &b, fb);
        assert!(
            worst < band().escalate() && worst > band().zero(),
            "the patch stands in band of its twin: worst {worst:e}"
        );
        assert!(
            matches!(read, Err(ContactRefusal::Escalated { .. })),
            "a pair in band over its whole extent escalates: worst {worst:e}, {read:?}"
        );
    }

    /// **An offset and a tilt each in band are two carriers where the rim
    /// stands past the band.** A 1 m band of cylinder wall at
    /// `9 ≤ v ≤ 10` against its twin tilted by `0.105·K·ε` about `y`
    /// through the axis' foot at the origin: the axis offset at the
    /// patch's middle reads `≈ 1.0·Kε` (just in band), the tilt over the
    /// patch's extent another fraction of it, each in band, and neither
    /// bridges their sum. The rim stands `1.05·Kε` off, a known point of
    /// a face past the band, so the door rules the pair two carriers there.
    #[test]
    fn an_offset_and_a_tilt_in_band_are_two_carriers_at_a_rim_past_the_band() {
        let tol = Tol::witness();
        let theta = 0.105 * band().escalate();
        let (u, v) = ((-0.3, 0.3), (9.0, 10.0));
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), u, v, tol);
        let mut b = Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), u, v, tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let (parted, _) = parted((&a, fa), (&b, fb), band());
        assert!(
            parted.point().point().z > 9.5 && parted.floor() > band().escalate(),
            "a point of the upper rim stands past the band: {parted:?}"
        );
    }

    /// The face-pair door's undecided coincidence, and the contact door's
    /// escalation of the same pair, at `band`.
    fn straddled(
        (a, fa): (&Body<f64>, FaceKey),
        (b, fb): (&Body<f64>, FaceKey),
        band: Band,
    ) -> (geom_core::Indeterminate, geom_core::Indeterminate) {
        let at_door = match carrier_pair_decided(a, fa, b, fb, band) {
            Ok(Err(CarrierEqError::Undecided {
                coincidence: geom_brep::CoincidenceMeasure::Undecided(diag),
                relation: CarrierRelation::SameOpposite,
            })) => diag,
            other => panic!("the face-pair door: {other:?}"),
        };
        match crate::boolean::rest_pair_verdict(a, fa, b, fb, band) {
            Err(ContactRefusal::Escalated { diag }) => (at_door, diag),
            other => panic!("the contact door: {other:?}"),
        }
    }

    /// The face-pair door's two carriers, at the point it read past
    /// `band`, and the contact door's ruling of the same pair, which
    /// quotes that point's side and margin.
    fn parted(
        (a, fa): (&Body<f64>, FaceKey),
        (b, fb): (&Body<f64>, FaceKey),
        band: Band,
    ) -> (geom_brep::claim::SomeNonzero<f64>, geom_core::Decided) {
        let parted = match carrier_pair_decided(a, fa, b, fb, band) {
            Ok(Ok(PairVerdict::Two(parted))) => parted,
            other => panic!("the face-pair door: {other:?}"),
        };
        match crate::boolean::rest_pair_verdict(a, fa, b, fb, band) {
            Ok(crate::RestVerdict::Ruled(crate::RestRuling {
                row: crate::RestRow::TwoCarriers,
                by: Some(by),
            })) => {
                assert_eq!(
                    by.margin,
                    parted.margin(),
                    "the contact door quotes the point"
                );
                (parted, by)
            }
            other => panic!("the contact door: {other:?}"),
        }
    }

    /// **A cylinder pair each of whose data decides `Zero` is two
    /// carriers where a known point stands past the band**, at an
    /// escalation factor of 1.5, which two data just inside the zero band
    /// reach (at a factor of 2 or more their sum is in band): a 1 m band of
    /// cylinder wall against its opposed twin, the axis slid `0.9ε` and the
    /// radius `0.9ε` wider. The axis offset and the radius each decide
    /// `Zero`; the wall faces `+x`, the way the axis slid, where the slide
    /// and the radius add: its points stand up to `1.8ε` off, past `1.5ε`, so the
    /// face-pair door reads two carriers there, holding the point's side,
    /// and the contact door rules the pair on it.
    #[test]
    fn a_cylinder_pair_zero_by_its_data_is_two_carriers_where_a_point_stands_past_the_band() {
        let tol = Tol::witness();
        let e = band().zero();
        let pinned = Band::new(e, 1.5 * e).unwrap();
        let (u, v) = ((-0.3, 0.3), (0.0, 1.0));
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), u, v, tol);
        let twin = CylFrame {
            origin: Point3::new(0.9 * e, 0.0, 0.0),
            radius: 1.0 + 0.9 * e,
            ..CylFrame::canonical(1.0)
        };
        let mut b = Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, twin, u, v, tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let (parted, _) = parted((&a, fa), (&b, fb), pinned);
        assert!(
            parted.floor() > pinned.escalate() && parted.point().point().x > 0.9,
            "a point of the wall, which faces the slide, stands past the band: {parted:?}"
        );
    }

    /// **A sphere pair each of whose data decides `Zero` is two carriers
    /// where a known point stands past the band**, at an escalation factor
    /// of 1.5: a zone of the unit sphere against its opposed twin, the
    /// centre slid `0.9ε` and the radius `0.9ε` larger. The centre and the
    /// radius each decide `Zero`; the zone faces the slide, where the two
    /// add, and a point of it stands past `1.5ε`, so the face-pair door
    /// reads two carriers there, and the contact door rules the pair on it.
    #[test]
    fn a_sphere_pair_zero_by_its_data_is_two_carriers_where_a_point_stands_past_the_band() {
        use crate::boxes::sphere_rect_rows::sphere_zone_sheet;
        let tol = Tol::witness();
        let e = band().zero();
        let pinned = Band::new(e, 1.5 * e).unwrap();
        let (u, h) = ((0.3, 1.2), (-0.3, 0.3));
        let (a, fa) = sphere_zone_sheet(u, h, tol);
        let (mut b, fb) = sphere_zone_sheet(u, h, tol);
        let key = b.get_face(fb).unwrap().surface;
        *b.surface_mut(key).unwrap() = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.9 * e, 0.0, 0.0),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(1.0 + 0.9 * e, geom_core::Tol::witness()),
        };
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let (parted, _) = parted((&a, fa), (&b, fb), pinned);
        assert!(
            parted.floor() > pinned.escalate(),
            "a point stands past the band: {parted:?}"
        );
    }

    /// **Two torus faces the ring reads apart, whose corners decide
    /// `Zero`, are in band** at the run's own factor: a patch of a
    /// `R = 2`, `r = 0.5` torus `0.02` wide about the outer equator's
    /// point on `+y`, against its opposed twin tilted by `2·Kε` about `y`.
    /// The tilt levered at the major radius reads the rings apart, and the
    /// ring's bound with it; the tilt moves a corner of the patch by about
    /// `θ·R·|cos u|·|sin v|`, `4·10⁻⁴·Kε`, so no known point stands past
    /// the band, while each patch's cover, read against the other torus,
    /// bounds its stand-off past it from above and at zero from below. The
    /// face-pair door reads the pair in band on that floor, and the
    /// contact door quotes it.
    #[test]
    fn a_torus_pair_the_ring_reads_apart_and_its_corners_zero_is_in_band() {
        let theta = 2.0 * band().escalate();
        let quarter = core::f64::consts::FRAC_PI_2;
        let (u, v) = ((quarter - 0.01, quarter + 0.01), (-0.01, 0.01));
        let axis = Vec3::new(theta.sin(), 0.0, theta.cos());
        let (a, fa) = torus_wall(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            2.0,
            0.5,
            u,
            v,
        );
        let (mut b, fb) = torus_wall(
            Point3::origin(),
            axis,
            Vec3::new(theta.cos(), 0.0, -theta.sin()),
            2.0,
            0.5,
            u,
            v,
        );
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        // The twin is the patch turned by θ about y; a point's distance
        // to the untilted torus, exact in closed form, and each corner's
        // to the other carrier: `a`'s turned back by θ, the twin's turned
        // on by it.
        let (sin, cos) = theta.sin_cos();
        let turned = |[x, y, z]: [f64; 3], s: f64| [cos * x + s * z, y, cos * z - s * x];
        let off_ring = |[x, y, z]: [f64; 3]| ((x.hypot(y) - 2.0).hypot(z) - 0.5).abs();
        let mut witness: f64 = 0.0;
        for uu in [u.0, u.1] {
            for vv in [v.0, v.1] {
                let rho = 2.0 + 0.5 * vv.cos();
                let corner = [rho * uu.cos(), rho * uu.sin(), 0.5 * vv.sin()];
                witness = witness
                    .max(off_ring(turned(corner, -sin)))
                    .max(off_ring(turned(corner, sin)));
            }
        }
        assert!(
            witness <= band().zero(),
            "the corners read Zero: {witness:e}"
        );
        let (at_door, at_contact) = straddled((&a, fa), (&b, fb), band());
        assert_eq!(
            at_door, at_contact,
            "the contact door quotes the face-pair door"
        );
        assert_eq!(
            at_door.predicate,
            Some(super::verdict::PAIR_EVERY_POINT[1].erased()),
            "{at_door:?}"
        );
    }
}
