//! **Two edges that run together have their faces' sheets read along the
//! whole of what they share** (tier 3′, `census::curved_overlap_sides`).
//!
//! - Two arcs of one ellipse that share two runs, material overlapping
//!   beside one of them alone: found, whichever it is.
//! - An oblique lofted cone in a conical hole on one ring, the two walls
//!   crossing between the ring's points: not shown apart.
//! - The same with room between the walls: shown apart.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::line_contact_support::tol;

use core::f64::consts::PI;
use geom_core::{Point2, Point3, RigidMotion, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{prism_on, stacked_at};
use topo::{Body, Cell, CensusContact, ContactRecords, CurvedUnread, TouchUnread, ValidationError};

/// The angle that each arc runs past half a turn by, at both its ends.
const PAST: f64 = PI / 18.0;

/// The point of the unit circle at `angle`, times `r`.
fn on(angle: f64, r: f64) -> Point2<f64> {
    Point2::new(r * angle.cos(), r * angle.sin())
}

/// The bulge of an arc of the circle through `sweep`.
fn bulge(sweep: f64) -> f64 {
    (sweep / 4.0).tan()
}

/// The part above the plane through the origin of normal `n`, of `section`
/// standing along `z`.
fn standing(section: Vec<(Point2<f64>, f64)>, n: Vec3<f64>) -> Body<f64> {
    let foot = SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.0));
    let whole = prism_on(foot, section, 4.0, tol());
    let whole = sweep::test_support::finished("the prism", whole, tol());
    let plane = topo::test_support::split_plane(Point3::origin(), n, tol());
    let cut = topo::split(&whole, &plane, tol()).unwrap();
    Body::clone(cut.above.body().expect("a part above"))
}

/// Whether the material beside the two arcs is found to overlap, the plane
/// leaning by `lean` along `x`.
///
/// The two arcs are of 200° on one ellipse and share two stretches of 20°,
/// at its two far ends. The ellipse is where a plane leaning about `y` cuts
/// a round cylinder, and that cylinder turned half a turn about the plane's
/// normal. One solid stands on the plane inside the first, the other outside
/// the second, which leans away from the first at one end of the ellipse and
/// across it at the other.
fn overlaps(lean: f64) -> bool {
    let n = Vec3::new(lean, 0.0, 1.0).normalize();
    let turn = PI + 2.0 * PAST;
    // Inside the circle, over the arc from just before its `+x` end round
    // to just past its `-x` end.
    let inside = vec![(on(-PAST, 1.0), bulge(turn)), (on(PI + PAST, 1.0), 0.0)];
    // Outside it, beside the same arc: turned half a turn, that is the arc
    // on the ellipse's other side.
    let outside = vec![
        (on(PI + PAST, 1.0), -bulge(turn)),
        (on(-PAST, 1.0), 0.0),
        (on(-PAST, 2.0), 0.0),
        (Point2::new(2.0, 2.5), 0.0),
        (Point2::new(-2.0, 2.5), 0.0),
        (on(PI + PAST, 2.0), 0.0),
    ];
    let mut body = standing(inside, n);
    let motion = RigidMotion::rotation_about_normalized_axis(Point3::origin(), n, PI).unwrap();
    let other = topo::transform_rigid(&standing(outside, n), &motion).unwrap();
    topo::graft_disjoint(&mut body, &other).unwrap();
    // The two arcs: the curved edges in the plane.
    let arcs: Vec<_> = body
        .edges()
        .filter(|(_, e)| {
            let curve = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            curve.carrier().is_curved()
                && [t0, 0.5 * (t0 + t1), t1]
                    .iter()
                    .all(|&t| (curve.carrier().eval(t) - Point3::origin()).dot(n).abs() < 1e-6)
        })
        .map(|(e, _)| Cell::Edge(e))
        .collect();
    let [a, b] = arcs[..] else {
        panic!("one arc of each: {arcs:?}");
    };
    let records = topo::test_support::records(&body, [(a, b)]);
    let found = topo::validate_pseudomanifold(&body, &records, tol());
    let found = found.err().unwrap_or_default();
    found
        .iter()
        .any(|finding| matches!(finding, ValidationError::CoincidentWedgesOverlap { .. }))
}

/// **The overlap is found on whichever run holds it**, the first that the
/// two arcs' meeting names or the other; and none where the plane does not
/// lean, the one solid inside the round cylinder and the other outside it.
/// Red where only the points of one run are read.
#[test]
fn material_overlapping_beside_one_of_two_runs_is_found() {
    assert_eq!([0.4, -0.4, 0.0].map(overlaps), [true, true, false]);
}

/// The circle of radius `r` about `(x, y)`, anticlockwise or, as a hole,
/// clockwise.
fn circle((x, y): (f64, f64), r: f64, hole: bool) -> ProfileLoop<f64> {
    let (side, bulge) = if hole { (-1.0, -1.0) } else { (1.0, 1.0) };
    bulge_loop(vec![
        (Point2::new(x + side * r, y), bulge),
        (Point2::new(x - side * r, y), bulge),
    ])
}

/// The two ruled lofts, a cone whose foot stands `off` from the axis at
/// azimuth 1 and a block with a round conical hole `room` wider a unit down,
/// that share the ring of radius 1 at `z = 1`: the runs along it that are not
/// shown apart, of how many.
fn ring_runs(off: f64, room: f64) -> (usize, usize) {
    let loft = |sections: &[Vec<ProfileLoop<f64>>], z: f64| {
        let made = sweep::loft_body::<f64>(
            sections,
            &stacked_at(&[z, 1.0]),
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        );
        let made = made.unwrap().body.into_body();
        Body::clone(&sweep::test_support::finished("the loft", made, tol()))
    };
    let foot = (off * 1.0_f64.cos(), off * 1.0_f64.sin());
    let cone = [
        vec![circle(foot, 1.4, false)],
        vec![circle((0.0, 0.0), 1.0, false)],
    ];
    let block = |r: f64| {
        let square = [(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)];
        let square = RawLoop::polygon(square.map(|(x, y)| Point2::new(x, y)));
        vec![square, circle((0.0, 0.0), r, true)]
    };
    let mut body = loft(&cone, 0.0);
    let holed = loft(&[block(1.0 + 0.5 * (0.4 + room)), block(1.0)], 0.5);
    topo::graft_disjoint(&mut body, &holed).unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    let found = |records: &ContactRecords| {
        let found = topo::validate_pseudomanifold(&body, records, tol());
        found.err().unwrap_or_default()
    };
    let runs: Vec<_> = found(&ContactRecords::default())
        .iter()
        .filter_map(|finding| match finding {
            ValidationError::UnrecordedContact {
                contact: CensusContact::EdgeEdgeOverlap { a, b },
                ..
            } => Some((Cell::Edge(*a), Cell::Edge(*b))),
            _ => None,
        })
        .collect();
    let refused = found(&topo::test_support::records(&body, runs.clone()));
    let refused = refused.iter().filter(|finding| match finding {
        ValidationError::CoincidentWedgesOverlapUndecided { why, .. } => {
            assert_eq!(*why, TouchUnread::Curved(CurvedUnread::SheetsNotShownApart));
            true
        }
        _ => false,
    });
    (refused.count(), runs.len())
}

/// **Walls that cross between the points read are not shown apart**: the
/// cone leans past the hole's wall about azimuth 1 alone, inside a run. Red
/// where the sheets are not compared along the run, or a piece's place is
/// read at one end of it.
#[test]
fn an_oblique_cone_through_its_holes_wall_is_not_shown_apart() {
    let (refused, runs) = ring_runs(0.05, 0.049);
    assert!(refused > 0, "of {runs} runs none refused");
}

/// **Walls with room between them are shown apart.**
#[test]
fn a_cone_with_room_in_its_hole_is_shown_apart() {
    let (refused, runs) = ring_runs(0.0, 0.1);
    assert!(runs > 0, "the two share the ring");
    assert_eq!(refused, 0, "of {runs} runs");
}
