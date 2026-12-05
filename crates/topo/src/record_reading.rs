//! **A face read against a carrier record, over the face**: the one
//! reading every act takes of a face that would move onto a record
//! (this crate's README `[topo.one-record.kept]`), and the face reads it
//! and the face-pair door share: a face's ball ([`face_ball`]), its
//! boundary points ([`face_witnesses`]), and the torus witness, which
//! the rule takes over the moving face alone ([`zero_against`]) and the
//! face-pair door over both faces ([`torus_pair_witnessed`]).

use geom_brep::{CarrierDesc, CarrierEqError, CarrierRelation, CarrierVerdict, ExtentBall};
use geom_core::{Band, Decide, MarginDiag, Point3};

use crate::Seat;
use crate::body::Body;
use crate::entity::{EntityId, FaceKey};
use crate::live::BoundaryMember;
use crate::one_record::RuledOut;

/// **What a face read Zero against a record over itself**: whether its
/// outward normal agrees with the record's face's, the margin that
/// decided it, and the ball read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReadOnto<T: geom_brep::ScalarLanes> {
    /// Whether the two faces' outward normals agree.
    pub(crate) aligned: bool,
    /// The margin the coincidence was decided on.
    pub(crate) margin: MarginDiag,
    /// The ball enclosing the face read.
    pub(crate) region: ExtentBall<T>,
}

/// **Whether `moving` reads Zero against the record `on` wears, over
/// `moving` alone** (`[topo.one-record.kept]`): the carrier ladder
/// ([`geom_brep::carrier_eq::pair_door_reading`]) on the two faces'
/// descriptions, over the ball enclosing `moving`. `on` names the record
/// and the orientation and is not read over. Where it does not read Zero,
/// how the record is ruled out: by a definite reading (apart, two kinds,
/// or a kind outside the inventory, which no reading compares), or
/// undecided (in band, or an extent that does not read).
///
/// # Errors
///
/// That ruling.
///
/// # Panics
///
/// Where a link of either face does not resolve: its surface, its loops,
/// their walks, or a boundary vertex's point.
pub(crate) fn zero_against<T: geom_brep::ScalarLanes>(
    (m, fm): (&Body<T>, FaceKey),
    (k, fk): (&Body<T>, FaceKey),
    band: Band,
) -> Result<ReadOnto<T>, RuledOut> {
    let (Some(cm), Some(ck)) = (
        crate::face_normal::face_carrier_desc(m, fm),
        crate::face_normal::face_carrier_desc(k, fk),
    ) else {
        return Err(RuledOut::Definite);
    };
    let region = face_ball(m, fm, band).ok_or(RuledOut::Undecided)?;
    let consumed = geom_brep::ConsumedExtent::new(region);
    let verdict = match geom_brep::carrier_eq::pair_door_reading(&cm, &ck, &consumed, band) {
        Ok(geom_brep::carrier_eq::PairDoorReading::RingApart {
            relation, upper, ..
        }) => torus_face_witnessed((Seat::own(m), fm), &ck, (relation, upper), band),
        Ok(geom_brep::carrier_eq::PairDoorReading::Verdict(verdict)) => Ok(verdict),
        Err(refusal) => Err(refusal),
    };
    match verdict {
        Ok(CarrierVerdict::One { relation, margin }) => Ok(ReadOnto {
            aligned: relation == CarrierRelation::SameOriented,
            margin,
            region,
        }),
        Ok(CarrierVerdict::Apart(_) | CarrierVerdict::TwoKinds) => Err(RuledOut::Definite),
        Err(_) => Err(RuledOut::Undecided),
    }
}

/// **A face's consumed extent**: a ball enclosing every point of it,
/// the region over which a verdict about its carrier is consumed
/// (`boolean::carrier_pair::pair_extent`): its cover's ball ([`crate::cover::face_cover`]),
/// the carrier's met with what its trim proves. `None` where `face`, the
/// caller's key, does not resolve, where the face has no cover, or where
/// the ball does not read. The face's surface is a link, and its miss
/// panics (on an at-rest operand by tier 1, mid-operation by
/// [`crate::live::OPERATORS_KEEP_LINKS`]).
pub(crate) fn face_ball<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Option<ExtentBall<T>> {
    body.face(face)?;
    let cover = crate::cover::face_cover(body, face, band).ok()?;
    ExtentBall::of_cover(&cover).readable()
}

/// [`face_ball`] of a face read from another operand's frame: the ball
/// of its own cover, its centre mapped through the seat's motion.
pub(crate) fn seated_ball<T: geom_brep::ScalarLanes>(
    seat: Seat<'_, T>,
    face: FaceKey,
    band: Band,
) -> Option<ExtentBall<T>> {
    let ball = face_ball(seat.body(), face, band)?;
    Some(seat.motion().map_or(ball, |m| ball.moved(m)))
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

/// The row a torus face's witness of two carriers is decided on
/// ([`torus_pair_witnessed`]).
const TORUS_WITNESS: &str = "carrier_torus_witness";

/// The row a torus face's witness decided `Zero` straddles the band on,
/// beside the ring's bound decided past it ([`torus_pair_witnessed`]).
const TORUS_WITNESS_STRADDLE: &str = "carrier_torus_witness_straddle";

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
pub(crate) fn torus_pair_witnessed<T: Decide>(
    (a, fa, ca): (Seat<'_, T>, FaceKey, &CarrierDesc<T>),
    (b, fb, cb): (Seat<'_, T>, FaceKey, &CarrierDesc<T>),
    (relation, upper): (CarrierRelation, geom_core::Decided),
    band: Band,
) -> Result<CarrierVerdict, CarrierEqError> {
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
    torus_witnessed(distances, (relation, upper), band)
}

/// **One torus face read against a torus record, over that face alone**
/// (`[topo.one-record.kept]`): [`torus_pair_witnessed`]'s witness, taken
/// over `face`'s points only, each against the record's torus `on`. The
/// record's own face is not read: a point of it the moving face never
/// reaches rules nothing out.
///
/// # Panics
///
/// Where `on` is not a torus, or the face's boundary does not read: the
/// reading reads its carrier first.
fn torus_face_witnessed<T: Decide>(
    (seat, face): (Seat<'_, T>, FaceKey),
    on: &CarrierDesc<T>,
    (relation, upper): (CarrierRelation, geom_core::Decided),
    band: Band,
) -> Result<CarrierVerdict, CarrierEqError> {
    let points = face_witnesses(seat.body(), face)
        .unwrap_or_else(|| unreachable!("{face:?}'s carrier read, so its boundary does"))
        .into_iter()
        .chain(edge_midpoints(seat.body(), face))
        .map(|p| torus_distance(on, seat.point(p)));
    torus_witnessed(points, (relation, upper), band)
}

/// **The torus witness decided**: the farthest of `distances` past the
/// band witnesses two carriers; one decided `Zero` straddles the band
/// with the ring's `upper`; one in band is undecided.
fn torus_witnessed<T: Decide>(
    distances: impl Iterator<Item = T>,
    (relation, upper): (CarrierRelation, geom_core::Decided),
    band: Band,
) -> Result<CarrierVerdict, CarrierEqError> {
    use geom_brep::CoincidenceMeasure;
    use geom_core::{Margin, Sign};
    let farthest = distances.fold(T::zero(), |m, d| m.max(d));
    let coincidence = match CoincidenceMeasure::decide(TORUS_WITNESS, Margin::of(farthest), band) {
        Ok(witness) if witness.sign == Sign::Positive => return Ok(CarrierVerdict::Apart(witness)),
        Ok(witness) => CoincidenceMeasure::not_zero(geom_core::k_stats::straddle(
            TORUS_WITNESS_STRADDLE,
            witness,
            upper,
            band,
        )),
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
