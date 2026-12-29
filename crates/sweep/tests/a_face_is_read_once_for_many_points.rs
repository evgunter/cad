//! **A question that places many points on one curved face reads the face's
//! edges once**, and places each as a door that reads it alone does.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/contain.rs",
    "crates/topo/src/cell_region.rs",
    "crates/topo/src/spline_arc.rs",
    "crates/geom/src/curves/nurbs.rs",
];

use geom::Surface;
use geom_core::{Affine3, Band, Interval, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y_at};
use topo::query::edges_between;
use topo::test_support::kept_door_against_its_own;
use topo::{AtRestBody, Body};

/// The outline `at` turned whole about `y`, moved by `by`: each a corner and
/// the bulge of the edge from it.
fn turned<T: geom_core::Decide + topo::AtRestPolicy<Finished = AtRestBody<T>>>(
    at: &[[f64; 3]],
    by: [f64; 3],
) -> AtRestBody<T> {
    let tol = Tol::witness();
    let f = T::from_f64;
    let outline = (at.iter()).map(|&[x, y, bulge]| (Point2::new(f(x), f(y)), f(bulge)));
    let body = revolved_about_y_at(outline.collect(), Revolution::Full, tol);
    let by = Affine3::translation(Vec3::new(f(by[0]), f(by[1]), f(by[2])));
    let by = geom_core::test_support::rigid(&by, tol);
    finished(
        "turned",
        topo::transform_rigid(&finished("made", body, tol), &by).unwrap(),
        tol,
    )
}

/// Points of `body`'s curved face `face` and near it: six of its chart, and on
/// each edge it shares with another its start and a point of its middle, there and half a
/// band, two and twenty off along `y`.
fn asked<T: geom_core::Decide>(body: &Body<T>, face: topo::FaceKey) -> Vec<Point3<T>> {
    let f = T::from_f64;
    let surface = body.face_surface(face).unwrap();
    let mut points = [
        (0.31, 0.45),
        (2.91, -0.9),
        (1.71, -0.2),
        (4.31, 0.4),
        (3.11, 1.6),
        (5.71, -1.6),
    ]
    .map(|(u, v)| surface.eval(f(u), f(v)))
    .to_vec();
    let eps = Tol::witness().eps();
    let others = body.faces().map(|(f, _)| f).filter(|&f| f != face);
    for key in others.flat_map(|f| edges_between(body, face, f).unwrap()) {
        let Some(curve) = body.edge(key).unwrap().certified() else {
            continue;
        };
        let (t0, t1) = curve.params();
        let at = |share: f64| curve.carrier().eval(t0 + (t1 - t0) * f(share));
        let up = |on: Point3<T>, off: f64| on + Vec3::new(f(0.0), f(off * eps), f(0.0));
        points.extend([0.0, 2.0].map(|off| up(at(0.0), off)));
        points.extend([0.0, 0.5, 2.0, 20.0].map(|off| up(at(0.37), off)));
    }
    points
}

/// **The door that keeps, against doors that do not, on every curved face of
/// `body`**, at the run's band and at an eighth of it, one after the other. The
/// answers are one, refusals too. Where the face has a net to
/// cut, the kept door cuts it for a fifth of what the others do at most, and
/// for a second asking not at all. The kinds of answer met, for the caller to
/// see that its points tell them.
fn read_once<T: geom_brep::ScalarLanes + topo::AtRestPolicy>(
    what: &str,
    body: &Body<T>,
    cuts: bool,
) -> [bool; 5] {
    let band = Band::linear(Tol::witness()).unwrap();
    let eighth = Band::new(band.zero() / 8.0, band.escalate() / 8.0).unwrap();
    let bands = [band, eighth];
    let mut met = [false; 5];
    for (face, _) in body.faces() {
        if matches!(body.face_surface(face), Ok(Surface::Plane { .. })) {
            continue;
        }
        let points = asked(body, face);
        let ([alone, first, second], said) = kept_door_against_its_own(body, face, &points, bands);
        let bound = "its own doors cut";
        assert_eq!(alone > 0, cuts, "{what} {face:?}: {bound} {alone}");
        assert!(
            5 * first <= alone && second == 0,
            "{what} {face:?}: {bound} {alone}, the kept one {first} and then {second}"
        );
        for (met, kind) in (met.iter_mut()).zip(["(In)", "(Out)", "OnEdge", "OnVertex", "Err"]) {
            *met |= said.iter().any(|at| at.contains(kind));
        }
    }
    met
}

const BALL: [[f64; 3]; 2] = [[0.0, -0.3, 1.0], [0.0, 0.3, 0.0]];

fn rod(r: f64) -> [[f64; 3]; 4] {
    [
        [0.0, -1.0, 0.0],
        [r, -1.0, 0.0],
        [r, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ]
}

/// A ball less a rod off its axis, which meet along a spline.
#[test]
fn a_drilled_balls_faces_are_read_once() {
    let (ball, rod) = (
        turned::<f64>(&BALL, [0.0; 3]),
        turned::<f64>(&rod(0.1), [0.15, 0.0, 0.02]),
    );
    let less = topo::subtract(&ball, &rod, Tol::witness()).expect("the rod drills the ball");
    let met = read_once("drilled", &less.body().expect("a body").body, true);
    assert_eq!(met, [true; 5], "in, out, on an edge, on a vertex, refused");
}

/// The other kinds of a curved face: a ring torus cut along its axis (spirics),
/// a cone cut aslant (an ellipse), and at `Interval` a ball cut flat (a circle).
#[test]
fn a_cut_rings_and_a_cut_cones_faces_place_as_they_do_alone() {
    let tol = Tol::witness();
    let ring = turned::<f64>(&[[1.0, -0.3, 1.0], [1.0, 0.3, 1.0]], [0.0; 3]);
    let block = brick::<f64>((0.9, 3.0), (-2.0, 2.0), (-2.0, 2.0), tol);
    let block = finished("block", block, tol);
    let cone = [
        [0.0, 0.0, 0.0],
        [0.5, 0.0, 0.0],
        [0.2, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let cone = turned::<f64>(&cone, [0.0; 3]);
    let lean = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.4);
    let lean = Affine3::from_parts(lean.linear, Vec3::new(0.0, 0.5, 0.0));
    let lean = geom_core::test_support::rigid(&lean, tol);
    let half = brick::<f64>((-3.0, 3.0), (0.0, 4.0), (-3.0, 3.0), tol);
    let half = topo::transform_rigid(&finished("half", half, tol), &lean).unwrap();
    let half = finished("leaned", half, tol);
    for (what, a, b, cuts) in [("ring", &ring, &block, true), ("cone", &cone, &half, false)] {
        let cut = topo::subtract(a, b, tol).expect("the cut builds");
        let met = read_once(what, &cut.body().expect("a body").body, cuts);
        assert_eq!(
            met, [true; 5],
            "{what}: in, out, on an edge, on a vertex, refused"
        );
    }
    let ball = turned::<Interval>(&BALL, [0.0; 3]);
    let block = brick::<Interval>((0.1, 3.0), (-2.0, 2.0), (-2.0, 2.0), tol);
    let cut = topo::subtract(&ball, &finished("block", block, tol), tol).expect("builds");
    read_once("boxed", &cut.body().expect("a body").body, false);
}
