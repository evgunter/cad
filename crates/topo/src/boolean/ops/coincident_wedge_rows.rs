//! **Rows for the result gate's reading of curved edges along one curve**
//! ([`super::coincident_wedges_disjoint`]), asked of built bodies: prisms
//! standing on `z = 0`, a corner edge of each re-carried as one spline.
//! `sweep`'s `the_result_gate_reads_a_curves_wedges` asks whole operations.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::coincident_wedges_disjoint;
use crate::boolean::{BooleanDecision, BooleanError, WedgeFault, WedgeRun};
use crate::entity::EdgeKey;
use crate::test_support_fixtures::{mapped_cube, splined};
use crate::{Body, CensusContact, ContactRecords, ValidationError, graft_disjoint_all_keyed};
use geom_core::{Band, Point3, Tol, Vec3};

/// A prism's corner: where it stands, the two sides that leave it, the
/// material on the left of the first, and how far each side climbs.
type Corner = ((f64, f64), [(f64, f64); 2], f64);

/// The climb of a partner's sides, so that no cap of it runs along a cap of
/// [`quarter`]'s and the two share the upright edge alone.
const CLIMB: f64 = 0.3;

/// The quarter `x, y < 0` about `at`.
fn quarter(at: (f64, f64)) -> Corner {
    (at, [(-1.0, 0.0), (0.0, -1.0)], 0.0)
}

/// The quarter opposite [`quarter`]'s, which touches it along the edge alone.
fn opposite(at: (f64, f64)) -> Corner {
    (at, [(1.0, 0.0), (0.0, 1.0)], CLIMB)
}

/// A wedge about `at` with one side at `-x`, turned by `down` into
/// [`quarter`]'s.
fn beside(at: (f64, f64), down: f64) -> Corner {
    (at, [(0.0, 0.6), (-0.7, -0.7 * down)], CLIMB)
}

/// The prisms on `corners`, one body, each one's edge there on a spline: the
/// body and those edges, in order.
fn prisms(corners: &[Corner]) -> (Body<f64>, Vec<EdgeKey>) {
    let tol = Tol::witness();
    let mut body = Body::new();
    let mut edges = Vec::new();
    for &((x, y), [(ux, uy), (vx, vy)], climb) in corners {
        let at = Point3::new(x, y, 0.0);
        let [u, v] = [Vec3::new(ux, uy, climb), Vec3::new(vx, vy, climb)];
        let mut prism = mapped_cube(|a, b, c| at + u * a + v * b + Vec3::new(0.0, 0.0, c), tol);
        let shared = splined(&mut prism, |q| q.x == x && q.y == y, tol);
        let [(edge, _)] = shared[..] else {
            panic!("the corner's one edge: {shared:?}")
        };
        let keys = graft_disjoint_all_keyed(&mut body, &prism).unwrap();
        edges.push(keys.edge(edge).unwrap());
    }
    (body, edges)
}

fn gate(corners: &[Corner]) -> Result<(), BooleanError> {
    let band = Band::linear(Tol::witness()).unwrap();
    coincident_wedges_disjoint(&prisms(corners).0, band)
}

/// Whether `read` is the overlap of `edges` along a curve.
fn overlap_of(read: &Result<(), BooleanError>, edges: [EdgeKey; 2]) -> bool {
    matches!(
        read,
        Err(BooleanError::CoincidentWedges {
            fault: WedgeFault::Overlap { edges: found },
            run: WedgeRun::Curve { .. },
        }) if *found == edges
    )
}

const HERE: (f64, f64) = (0.0, 0.0);
const THERE: (f64, f64) = (10.0, 0.0);

/// **An overlap is found whichever pair it is**, beside a pair that touches
/// and beside one in band. Red where the first pair alone is read, or what
/// is not read answers ahead of an overlap.
#[test]
fn an_overlap_is_found_past_a_pair_that_touches_or_is_in_band() {
    let band = Band::linear(Tol::witness()).unwrap();
    let in_band = beside(THERE, 4.0 * Tol::witness().eps());
    for other in [opposite(THERE), in_band] {
        let overlapping = [quarter(HERE), beside(HERE, 0.5)];
        let pair = [quarter(THERE), other];
        for (first, second, at) in [(overlapping, pair, 0), (pair, overlapping, 2)] {
            let (body, edges) = prisms(&[first, second].concat());
            let read = coincident_wedges_disjoint(&body, band);
            assert!(overlap_of(&read, [edges[at], edges[at + 1]]), "{read:?}");
        }
    }
    let read = gate(&[quarter(HERE), opposite(HERE)]);
    assert!(read.is_ok(), "{read:?}");
}

/// **A wedge in band of another's side refuses**: two edges along one curve,
/// a side of the one turned by a few ε into the other's. Turned the other
/// way by as much it is in band too, and at half an ε the two sides are one.
/// Red where a wedge not read passes as a meeting not read does.
#[test]
fn a_wedge_in_band_along_one_curve_refuses() {
    let eps = Tol::witness().eps();
    for down in [4.0 * eps, -4.0 * eps] {
        let read = gate(&[quarter(HERE), beside(HERE, down)]);
        let asked = read.as_ref().err().and_then(BooleanError::escalated);
        assert!(
            matches!(asked, Some((BooleanDecision::CoincidentWedges, _))),
            "{down:e}: {read:?}"
        );
    }
    let read = gate(&[quarter(HERE), beside(HERE, 0.5 * eps)]);
    assert!(read.is_ok(), "{read:?}");
}

/// **Two curved edges in band of one curve pass**, and two straight ones
/// refuse, which an overlap along a curve is still answered ahead of. Red
/// where the reading of the lines returns before a curve is read.
#[test]
fn edges_in_band_of_one_run_pass_on_curves_and_refuse_on_lines() {
    let gap = 4.0 * Tol::witness().eps();
    let read = gate(&[quarter(THERE), opposite((THERE.0 + gap, THERE.1))]);
    assert!(read.is_ok(), "{read:?}");

    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let with_lines = |corners: &[Corner]| {
        let (mut body, edges) = prisms(corners);
        for (x, d) in [(THERE.0, -1.0), (THERE.0 + gap, 1.0)] {
            let block = mapped_cube(|a, b, c| Point3::new(x + d * a, THERE.1 + d * b, c), tol);
            graft_disjoint_all_keyed(&mut body, &block).unwrap();
        }
        (coincident_wedges_disjoint(&body, band), edges)
    };
    let (read, _) = with_lines(&[]);
    let asked = read.as_ref().err().and_then(BooleanError::escalated);
    assert!(
        matches!(asked, Some((BooleanDecision::LineEdges, _))),
        "{read:?}"
    );
    let (read, edges) = with_lines(&[quarter(HERE), beside(HERE, 0.5)]);
    assert!(overlap_of(&read, [edges[0], edges[1]]), "{read:?}");
}

/// **A run's end that is not read refuses**, though its meeting is read
/// clear: the partner stands a few ε higher or lower, so that each end of its
/// edge is in band of the other edge's. Standing level, the same two pass. Red
/// where the meeting alone is read, or an end not read is left out.
#[test]
fn a_run_whose_end_is_in_band_refuses() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let raised = |by: f64| {
        let (mut body, _) = prisms(&[quarter(HERE)]);
        let [u, v] = [Vec3::new(1.0, 0.0, CLIMB), Vec3::new(0.0, 1.0, CLIMB)];
        let at = Point3::new(0.0, 0.0, by);
        let mut prism = mapped_cube(|a, b, c| at + u * a + v * b + Vec3::new(0.0, 0.0, c), tol);
        splined(&mut prism, |q| q.x == 0.0 && q.y == 0.0, tol);
        graft_disjoint_all_keyed(&mut body, &prism).unwrap();
        coincident_wedges_disjoint(&body, band)
    };
    let level = raised(0.0);
    assert!(level.is_ok(), "{level:?}");
    for by in [4.0 * tol.eps(), -4.0 * tol.eps()] {
        let read = raised(by);
        let asked = read.as_ref().err().and_then(BooleanError::escalated);
        assert!(
            matches!(asked, Some((BooleanDecision::CoincidentWedges, _))),
            "{by:e}: {read:?}"
        );
    }
}

/// **The gate and tier 3′ gather the same spline pairs**: each finds the
/// curved edges that lie along one curve by its own search, the gate over the
/// result's edges and tier 3′ over its candidates, which it names here as
/// contacts no record states. Two pairs on splines are asked. Red where
/// either leaves one out.
#[test]
fn the_gate_and_tier_3_prime_gather_the_same_spline_pairs() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (body, edges) = prisms(&[
        quarter(THERE),
        opposite(THERE),
        quarter(HERE),
        beside(HERE, 0.5),
    ]);
    let pad = crate::boxes::sweep_pad(band);
    let boxed = |e| crate::boxes::edge_box(&body, e, pad);
    let gates = crate::census::curved_overlaps(&body, band, boxed);
    let mut gates: Vec<_> = gates.into_iter().map(|pair| pair.edges).collect();
    let mut tiers: Vec<_> = crate::validate_pseudomanifold(&body, &ContactRecords::default(), tol)
        .expect_err("the pieces overlap")
        .into_iter()
        .filter_map(|finding| match finding {
            ValidationError::UnrecordedContact {
                contact: CensusContact::EdgeEdgeOverlap { a, b },
                ..
            } => Some([a, b]),
            _ => None,
        })
        .collect();
    gates.sort();
    tiers.sort();
    assert_eq!(gates, [[edges[0], edges[1]], [edges[2], edges[3]]]);
    assert_eq!(tiers, gates);
}
