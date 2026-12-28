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
use crate::entity::{EntityId, FaceKey};
use crate::face_balls::{FaceBalls, face_ball};
use crate::face_normal::{face_plane, seated_carrier_desc};
use crate::live::BoundaryMember;

mod verdict;
use verdict::Over;
pub(in crate::boolean) use verdict::{CarrierUse, OneCarrierGlue};
pub use verdict::{PairVerdict, SameCarrier};

geom_core::decisions! {
    /// Whether a torus face's witness of two carriers is one.
    pub enum CarrierWitnessRead {
        /// The witness is on the ring.
        Torus,
        /// That witness's two readings disagree.
        TorusStraddle,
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
/// of any carrier the ladder names), or whose extent cannot be read.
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PairUnread {
    /// A face's surface kind is outside the ladder's
    /// [`geom_brep::carrier_eq::INVENTORY`] and the two are not both
    /// splines, or a key does not resolve: there is nothing to compare.
    OutsideInventory,
    /// The face's consumed extent cannot be read ([`pair_extent`]): its
    /// key does not resolve, its box has no claim to make (a pending
    /// face, a net that is not finite, a boundary edge with no sound box), or the ball
    /// around it does not read.
    Extent(PairSide),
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

/// **A face's region as the face-pair door reads two planes over it**
/// ([`geom_brep::plane_gap::FacesReach`]), in its body's frame: a planar
/// face by its boundary's pieces ([`crate::one_record::boundary_pieces`]);
/// a face of any other kind (a face a glue moves beside the pair) as its
/// whole cover ([`crate::cover::face_cover`]). `None` where neither
/// reads: a boundary edge with no cover, or a face with no cover.
fn face_pieces<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Option<Vec<geom_brep::plane_gap::RegionPiece<T>>> {
    let record = body.proven_face(face).record().surface;
    let planar = matches!(body.get_surface(record).ok()?, geom::Surface::Plane { .. });
    if planar {
        let mut pieces = Vec::new();
        crate::one_record::boundary_pieces(
            body,
            face,
            &mut std::collections::BTreeSet::new(),
            |_, piece| pieces.push(piece),
        )
        .ok()?;
        Some(pieces)
    } else {
        // cover-reader: refuses — a non-planar face a glue moves beside a plane pair is one piece of the faces' region the face-pair door reads two planes' gap over, as its whole cover (geom_brep::plane_gap::FacesReach): a looser cover reads the gap farther off, which leaves Zero sooner and refuses the pair (the gap decides only Zero or an undecided straddle), never glues one the face leaves
        let cover = crate::cover::face_cover(body, face, band).ok()?;
        Some(vec![geom_brep::plane_gap::RegionPiece::cover(cover)])
    }
}

/// The face's boundary vertex positions (outer loop then rings; an
/// empty loop contributes its lone vertex): points known to lie on the
/// face. `None` where `face`, the caller's key, does not resolve.
///
/// Every hop past the face is a link (its loops, their walks, each
/// member's edge, start vertex and its point, a lone vertex's point; a null strut's half-edges walk
/// like any other), and a miss panics (on an at-rest body by tier 1,
/// mid-operation by [`crate::live::OPERATORS_KEEP_LINKS`]).
pub(crate) fn face_witnesses<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec<Point3<T>>> {
    let f = body.face(face)?;
    Some(
        f.boundary()
            .map(|member| match member {
                BoundaryMember::Isolated { point, .. } => point,
                BoundaryMember::Edge { he, half, .. } => {
                    body.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start")
                }
            })
            .collect(),
    )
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
    enclosing_pair(|side| match side {
        PairSide::First => seated_ball(a, fa, band),
        PairSide::Second => seated_ball(b, fb, band),
    })
}

/// [`pair_extent`] of two faces of the body whose balls `balls` holds.
fn held_extent<T: geom_brep::ScalarLanes>(
    balls: &mut FaceBalls<'_, T>,
    fa: FaceKey,
    fb: FaceKey,
) -> Result<PairExtent<T>, PairSide> {
    enclosing_pair(|side| balls.ball(side.of([fa, fb])))
}

/// The extent of the pair whose two faces' balls `ball` reads.
fn enclosing_pair<T: geom_brep::ScalarLanes>(
    mut ball: impl FnMut(PairSide) -> Option<ExtentBall<T>>,
) -> Result<PairExtent<T>, PairSide> {
    let mut read = |side| ball(side).ok_or(side);
    let balls = [read(PairSide::First)?, read(PairSide::Second)?];
    // Two readable balls enclose readably short of overflow, which the
    // larger reach is what tips; the second face takes the blame
    // rather than neither.
    let reach = ExtentBall::enclosing(&balls)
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
/// Descriptions through [`face_carrier_desc`](crate::face_normal::face_carrier_desc) and the pair's consumed
/// extent through [`pair_extent`]: a coincidence is one whose
/// displacement's bound decides Zero at every point of both faces
/// ([`geom_brep::carrier_eq::pair_door_reading`]). The operation's glue
/// door reads its pairs here, and so do the census and the merge.
///
/// Two spline faces are read on their nets; `None` where that does not
/// decide them one ([`PairVerdict::relation`]).
///
/// # Errors
///
/// [`PairUnread`]: a face whose surface kind is outside the ladder's
/// inventory, beside one that is not a spline too — there is nothing to
/// compare — or whose extent cannot be read. The ladder's own refusals ride inside the `Ok`.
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

/// [`carrier_pair_decided`] of two faces of the one body whose balls
/// `balls` holds, at their band, for a sweep that meets a face in many
/// pairs: the same reading, each ball read once.
///
/// # Errors
///
/// As [`carrier_pair_decided`].
///
/// # Panics
///
/// As [`carrier_pair_decided`].
pub fn held_pair_decided<T: geom_brep::ScalarLanes>(
    balls: &mut FaceBalls<'_, T>,
    fa: FaceKey,
    fb: FaceKey,
) -> Result<Result<PairVerdict<T>, CarrierEqError>, PairUnread> {
    let (seat, band) = (Seat::own(balls.body()), balls.band());
    verdict::read((seat, fa), (seat, fb), Over::Held(balls), band)
}

/// **The glue's reading of a one-carrier pair**: [`carrier_pair_decided`]
/// over the faces the verdict moves as well as the two it decides
/// ([`glue_extent`]), so it is read once over everything it acts on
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

/// **The extent a glue verdict is read over**: one ball enclosing the
/// two decided faces and every face the verdict moves ([`face_ball`]).
///
/// # Errors
///
/// The side whose face's extent cannot be read.
pub(super) fn glue_extent<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    (side, moved): (super::Operand, &std::collections::BTreeSet<FaceKey>),
    band: Band,
) -> Result<PairExtent<T>, PairSide> {
    let PairExtent { reach, .. } = pair_extent(a, fa, b, fb, band)?;
    let (body, blame) = match side {
        super::Operand::A => (a, PairSide::First),
        super::Operand::B => (b, PairSide::Second),
    };
    let mut parts = vec![reach];
    for &f in moved {
        parts.push(face_ball(body, f, band).ok_or(blame)?);
    }
    let reach = ExtentBall::enclosing(&parts)
        .and_then(ExtentBall::readable)
        .ok_or(blame)?;
    Ok(PairExtent {
        reach,
        across: None,
    })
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
/// read from its seat: [`seated_pair_decided`]'s ladder with no face
/// read ([`geom_brep::carrier_eq::pair_door_reading`]), so the two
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

/// **The arm [`carrier_pair_decided`] levers the pair's angular data
/// at**: the reach of the ball enclosing both faces, from the pivot the
/// ladder reads the pair's position datum at (two cylinders: the foot of
/// the ball's centre on the second axis). A reader deciding the same
/// tilt on its own reading of the two carriers levers it here, so the
/// two judge one tilt alike. Each face is read from its seat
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

/// **Two cylinder faces' data, as [`carrier_pair_decided`]'s ladder
/// reads them**: the tilt levered at the pair's arm ([`carrier_pair_arm`]),
/// the second axis's offset at the foot of the pair's extent, and the
/// radii's difference, from the one computation the ladder decides them
/// on. A reader deciding one cylinder under its own names reads them
/// here, so it and the kernel decide one cylinder's data alike, each
/// face read from its seat ([`seated_pair_decided`]). `None` where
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

/// **Two torus faces the ring reads apart are apart over their extent
/// only where a point of one stands past the band from the other's
/// carrier.** The torus coincidence reads the whole ring
/// ([`geom_brep::tori_coincide`]): a datum past the band moves the ring
/// by that much somewhere, which the faces need not hold, and where
/// they do not the two may stand in band of each other over every point
/// they span. Each face's boundary vertices ([`face_witnesses`]) and
/// boundary edges' midpoints ([`edge_midpoints`]) lie on it, and a
/// point's distance to a torus is exact in closed form, so
/// the farthest of them bounds from below how far the faces themselves
/// stand apart, which the ring's data, read over the whole carriers, do
/// not: past the band it witnesses two carriers here. The ring's `upper`
/// bounds that distance from above at every point of both tori, and is
/// decided past the band wherever the ring reads apart; so a witness
/// decided `Zero` straddles the band with it, and one in band is
/// undecided on its own reading. `relation` is the orientation the two
/// faces' senses make.
///
/// # Panics
///
/// Where `ca` or `cb` is not a torus, or a face's boundary does not
/// read: the door reads both faces' carriers first.
fn torus_pair_witnessed<T: Decide>(
    (a, fa, ca): (Seat<'_, T>, FaceKey, &CarrierDesc<T>),
    (b, fb, cb): (Seat<'_, T>, FaceKey, &CarrierDesc<T>),
    (relation, upper): (CarrierRelation, geom_core::Decided),
    band: Band,
) -> Result<CarrierVerdict, CarrierEqError> {
    use geom_brep::CoincidenceMeasure;
    use geom_core::{Margin, Sign};
    let on = |seat: Seat<'_, T>, f: FaceKey| {
        face_witnesses(seat.body(), f)
            .unwrap_or_else(|| unreachable!("{f:?}'s carrier read, so its boundary does"))
            .into_iter()
            .chain(edge_midpoints(seat.body(), f))
            .map(|p| seat.point(p))
            .collect::<Vec<_>>()
    };
    let distances = on(a, fa)
        .into_iter()
        .map(|p| torus_distance(cb, p))
        .chain(on(b, fb).into_iter().map(|p| torus_distance(ca, p)));
    let farthest = distances.fold(T::zero(), |m, d| m.max(d));
    let coincidence =
        match CoincidenceMeasure::decide(CarrierWitnessRead::Torus, Margin::of(farthest), band) {
            Ok(witness) if witness.sign == Sign::Positive => {
                return Ok(CarrierVerdict::Apart(witness));
            }
            Ok(witness) => CoincidenceMeasure::not_zero(
                geom_core::k_stats::straddle(
                    CarrierWitnessRead::TorusStraddle,
                    witness,
                    upper,
                    band,
                )
                .erased(),
            ),
            Err(coincidence) => coincidence,
        };
    Err(CarrierEqError::Undecided {
        coincidence,
        relation,
    })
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

/// The distance from `p` to the torus `c`: from its core circle, less
/// the minor radius.
///
/// # Panics
///
/// Where `c` is not a torus.
fn torus_distance<T: Decide>(c: &CarrierDesc<T>, p: Point3<T>) -> T {
    let CarrierDesc::Torus {
        center, axis, ring, ..
    } = *c
    else {
        unreachable!("a torus distance reads a torus")
    };
    let (major_radius, minor_radius) = (ring.major_radius(), ring.minor_radius());
    let (z, rho) = geom::Line {
        origin: center,
        dir: axis,
    }
    .height_and_distance(p);
    (((rho - major_radius).powi(2) + z.powi(2)).sqrt() - minor_radius).abs()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::entity::LoopBoundary;
    use crate::face_normal::face_carrier_desc;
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
        let mut balls = FaceBalls::of(&body, band);
        let mut said = Vec::new();
        for &fa in &faces {
            for &fb in &faces {
                let held = held_pair_decided(&mut balls, fa, fb);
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
                .any(|(_, read)| matches!(read, Ok(Ok(PairVerdict::Apart(_)))))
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
            Ok(Ok(PairVerdict::Apart(_))) => "apart",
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
    /// arm puts in the middle of the band (`√(zero·escalate) / arm`), so
    /// the tilt escalates and the ladder's margin is read back off its
    /// refusal: `|a1 × a2|` times exactly the door's arm. A door that read
    /// another length (the radius, the session box, a pivot the ladder
    /// does not use) reads a different margin here.
    #[test]
    fn the_pair_arm_is_the_arm_the_cylinder_tilt_is_levered_at() {
        use geom_brep::CoincidenceMeasure;
        let tol = Tol::witness();
        let (u, v) = ((0.2, 1.6), (0.0, 2.0));
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), u, v, tol);
        let sense = a.get_face(fa).unwrap().sense;
        let twin = |theta: f64| {
            let mut b = Body::<f64>::new();
            let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), u, v, tol);
            b.set_face_sense(fb, !sense).unwrap();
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
            })) => {
                assert_eq!(
                    diag.predicate,
                    Some(geom_brep::CarrierEqRead::CylAxisParallel.erased()),
                    "{diag:?}"
                );
                assert_eq!(
                    diag.margin,
                    geom_core::MarginDiag::value(levered),
                    "the ladder's tilt is levered at the door's arm: {diag:?}"
                );
            }
            other => panic!("the tilt in band escalates at the face-pair door: {other:?}"),
        }
    }

    /// **The data the door hands out are the ladder's**
    /// ([`cylinder_pair_data`]). A 1 m wall against a twin that differs in
    /// every datum: its axis tilted by `0.3·zero / arm` about `y`, slid
    /// `1.2·zero` along the diagonal of `x` and `y`, its radius `0.4·zero`
    /// larger. The tilt and the radius decide Zero, so the ladder reads
    /// the offset, finds it in band, and escalates on it: the refusal's
    /// margin is the door's `offset`, bit for bit. The door's `tilt` is
    /// `|a1 × a2|` at the door's own arm ([`carrier_pair_arm`]), and its
    /// `radius` is the radii's difference, both nonzero, so a door read at
    /// another arm or another extent reads other numbers here.
    #[test]
    fn the_cylinder_pair_data_are_the_ladders() {
        use geom_brep::CoincidenceMeasure;
        let tol = Tol::witness();
        let e = band().zero();
        let (u, v) = ((0.2, 1.6), (0.0, 1.0));
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), u, v, tol);
        let sense = a.get_face(fa).unwrap().sense;
        let twin = |theta: f64| {
            let tilted = CylFrame::tilted(1.0 + 0.4 * e, theta);
            let mut b = Body::<f64>::new();
            let frame = CylFrame {
                origin: Point3::new(1.2 * e / 2f64.sqrt(), 1.2 * e / 2f64.sqrt(), 0.0),
                ..tilted
            };
            let fb = cyl_wall_sheet(&mut b, frame, u, v, tol);
            b.set_face_sense(fb, !sense).unwrap();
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
        match carrier_pair_decided(&a, fa, &b, fb, band()) {
            Ok(Err(CarrierEqError::Undecided {
                coincidence: CoincidenceMeasure::Undecided(diag),
                ..
            })) => {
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
            other => panic!("an offset in band escalates at the face-pair door: {other:?}"),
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

    /// **The offset and the tilt in band refuse.** A 1 m band of
    /// cylinder wall at `9 ≤ v ≤ 10` against its twin tilted by
    /// `0.105·K·ε` about `y` through the axis' foot at the origin: the
    /// axis offset at the patch's middle reads `≈ 1.0·Kε` (just in band),
    /// the tilt over the patch's extent another fraction of it, each in
    /// band, while the rim stands `1.05·Kε` off. The door decides no
    /// carrier, and bridges nothing: it escalates.
    #[test]
    fn an_offset_and_a_tilt_in_band_each_do_not_bridge_their_sum() {
        let tol = Tol::witness();
        let theta = 0.105 * band().escalate();
        let (u, v) = ((-0.3, 0.3), (9.0, 10.0));
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), u, v, tol);
        let mut b = Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), u, v, tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let read = door(&a, fa, &b, fb);
        assert!(
            matches!(read, Err(ContactRefusal::Escalated { .. })),
            "the pair in band escalates: {read:?}"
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

    /// **A cylinder pair each of whose data decides `Zero` and whose
    /// reach decides past the band straddles it**, at an escalation factor
    /// of 1.5, which two data just inside the zero band reach (at a factor
    /// of 2 or more their sum is in band): a 1 m band of cylinder wall
    /// against its opposed twin, the axis slid `0.9ε` and the radius
    /// `0.9ε` wider. The axis offset and the radius decide `Zero`; their
    /// sum, the reach, `1.8ε`, decides past `1.5ε`. The face-pair door
    /// and the contact door both read the straddle on
    /// `geom_brep::CarrierEqRead::CylReachStraddle`, the enclosure from the first datum's
    /// `Zero` to the reach. The first datum is the tilt, and the axes
    /// agree exactly, so the low end is 0 and the ending subdivides and,
    /// for this pair, offers no tolerance.
    #[test]
    fn a_cylinder_pair_zero_by_its_data_and_past_the_band_by_its_reach_straddles() {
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
        let reach = (1.0 + 0.9 * e - 1.0) + 0.9 * e;
        let (at_door, at_contact) = straddled((&a, fa), (&b, fb), pinned);
        assert_eq!(
            at_door, at_contact,
            "the contact door quotes the face-pair door"
        );
        assert_eq!(
            at_door.predicate,
            Some(geom_brep::CarrierEqRead::CylReachStraddle.erased()),
            "{at_door:?}"
        );
        assert_eq!(
            at_door.margin,
            geom_core::MarginDiag::enclosure(0.0, reach),
            "from the data's Zero to the reach: {at_door:?}"
        );
        let ending = at_door.ending(geom_core::COINCIDENCE_RECOURSE);
        assert!(
            !at_door.offers_tolerance() && ending.contains("subdivide"),
            "a straddle from a tilt of exactly 0 subdivides and offers no tolerance: {ending}"
        );
    }

    /// **A sphere pair each of whose data decides `Zero` and whose reach
    /// decides past the band straddles from its first datum**, at an
    /// escalation factor of 1.5: a zone of the unit sphere against its
    /// opposed twin, the centre slid `0.9ε` and the radius `0.9ε` larger.
    /// The centre and the radius decide `Zero`; the reach, `1.8ε`, decides
    /// past `1.5ε`. Both doors read `geom_brep::CarrierEqRead::SphereReachStraddle`, the
    /// enclosure from the centre datum, the identity ladder's first, to
    /// the reach. Its low end is `0.9ε`, so besides subdividing the ending
    /// offers the tolerance below which that datum reads the spheres
    /// apart, wherever a run admits it (not at `ε = 10⁻¹²`).
    #[test]
    fn a_sphere_pair_straddles_from_its_first_datum_and_offers_its_tolerance() {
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
        let (centre, reach) = (0.9 * e, (1.0 + 0.9 * e - 1.0) + 0.9 * e);
        let (at_door, at_contact) = straddled((&a, fa), (&b, fb), pinned);
        assert_eq!(
            at_door, at_contact,
            "the contact door quotes the face-pair door"
        );
        assert_eq!(
            at_door.predicate,
            Some(geom_brep::CarrierEqRead::SphereReachStraddle.erased()),
            "{at_door:?}"
        );
        assert_eq!(
            at_door.margin,
            geom_core::MarginDiag::enclosure(centre, reach),
            "from the centre datum to the reach: {at_door:?}"
        );
        // The offer is the tolerance that reads the centre datum past the
        // band, made only where a run at this K admits it.
        let offered = pinned.offer_deciding(centre).is_some();
        let ending = at_door.ending(geom_core::COINCIDENCE_RECOURSE);
        assert!(
            at_door.offers_tolerance() == offered
                && ending.contains("tighten the tolerance") == offered
                && ending.contains("subdivide"),
            "a straddle from a centre datum of 0.9ε offers its tolerance where a run admits it \
             ({offered}): {ending}"
        );
    }

    /// **Two torus faces the ring reads apart, whose witness decides
    /// `Zero`, straddle the band** at the run's own factor: a patch of a
    /// `R = 2`, `r = 0.5` torus `0.02` wide about the outer equator's
    /// point on `+y`, against its opposed twin tilted by `2·Kε` about `y`.
    /// The tilt levered at the major radius reads the rings apart, and the
    /// ring's bound with it; the tilt moves a corner of the patch by about
    /// `θ·R·|cos u|·|sin v|`, `4·10⁻⁴·Kε`, so the corners' witness decides
    /// `Zero`. Both doors read the straddle on
    /// `CarrierWitnessRead::TorusStraddle`, the enclosure from the witness to
    /// the ring's bound, whose ending subdivides.
    #[test]
    fn a_torus_pair_the_ring_reads_apart_and_its_witness_zero_straddles() {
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
        // The ring's bound: the tilt alone, its chord `2·sin(θ/2)` levered
        // at the major radius.
        let upper = 2.0 * (2.0 * (theta / 2.0).sin()).max(sin);
        let (at_door, at_contact) = straddled((&a, fa), (&b, fb), band());
        assert_eq!(
            at_door, at_contact,
            "the contact door quotes the face-pair door"
        );
        assert_eq!(
            at_door.predicate,
            Some(CarrierWitnessRead::TorusStraddle.erased()),
            "{at_door:?}"
        );
        let geom_core::ErrorTextReading::Enclosure { lo, hi } =
            at_door.margin.diagnostic_f64_for_error_text()
        else {
            panic!("a straddle's margin is an enclosure: {at_door:?}");
        };
        assert!(
            (lo - witness).abs() <= 1e-14 && (hi - upper).abs() <= 1e-6 * upper,
            "from the witness {witness:e} to the ring's bound {upper:e}: {at_door:?}"
        );
        let ending = at_door.ending(geom_core::COINCIDENCE_RECOURSE);
        assert!(
            ending.contains("subdivide"),
            "a straddle's ending subdivides: {ending}"
        );
    }
}
