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
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y_at};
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

/// Points of `body`'s curved face `face` and near it: its chart's grid over a
/// turn, and every vertex and edge of the body, each on the carrier and half a
/// band, two and a tenth of the body off along `y`.
fn asked<T: geom_core::Decide>(body: &Body<T>, face: topo::FaceKey) -> Vec<Point3<T>> {
    let f = T::from_f64;
    let surface = body.face_surface(face).unwrap();
    let mut points: Vec<_> = (0..9)
        .flat_map(|i| (0..7).map(move |j| (0.31 + 0.7 * f64::from(i), 0.45 * (f64::from(j) - 3.0))))
        .map(|(u, v)| surface.eval(f(u), f(v)))
        .collect();
    for (key, _) in body.edges() {
        let Some(curve) = body.edge(key).unwrap().certified() else {
            continue;
        };
        let (t0, t1) = curve.params();
        let at = |share: f64| curve.carrier().eval(t0 + (t1 - t0) * f(share));
        for on in [0.0, 0.37, 0.5].map(at) {
            let eps = Tol::witness().eps();
            points.extend(
                [0.0, 0.5 * eps, 2.0 * eps, 20.0 * eps, 0.02]
                    .map(|off| on + Vec3::new(f(0.0), f(off), f(0.0))),
            );
        }
    }
    points
}

/// The door that keeps, against doors that do not, on every curved face of
/// `body`: how many faces have a net that is cut.
fn read_once<T: geom_brep::ScalarLanes + topo::AtRestPolicy>(what: &str, body: &Body<T>) -> usize {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut cut = 0;
    for (face, _) in body.faces() {
        if matches!(body.face_surface(face), Ok(Surface::Plane { .. })) {
            continue;
        }
        let points = asked(body, face);
        let ([alone, first, second], said) = kept_door_against_its_own(body, face, &points, band);
        let of = |want: &str| said.iter().filter(|at| at.contains(want)).count();
        println!(
            "{what} {face:?}: {alone} {first} {second}, In {} Out {} OnEdge {} OnVertex {} Err {}",
            of("In"),
            of("Out"),
            of("OnEdge"),
            of("OnVertex"),
            of("Err")
        );
        cut += usize::from(alone > 0);
    }
    cut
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

/// A ball less a rod off its axis: the wall and the ball meet along a spline.
fn drilled<
    T: geom_core::Decide
        + topo::AtRestPolicy<Finished = AtRestBody<T>>
        + geom_brep::ScalarLanes
        + geom_core::Bounds,
>() -> AtRestBody<T> {
    let (ball, rod) = (
        turned::<T>(&BALL, [0.0; 3]),
        turned::<T>(&rod(0.1), [0.15, 0.0, 0.02]),
    );
    let less = topo::subtract(&ball, &rod, Tol::witness()).expect("the rod drills the ball");
    match less {
        topo::BooleanResult::Body(b) => b.body,
        other => panic!("a body, got {other:?}"),
    }
}

#[test]
fn a_drilled_balls_faces_are_read_once() {
    assert!(read_once("f64", &drilled::<f64>()) > 0);
    assert!(read_once("interval", &drilled::<geom_core::Interval>()) > 0);
}

/// The other kinds of a curved face: a ring torus cut along its axis (spirics)
/// and a cone cut aslant (an ellipse).
#[test]
fn a_cut_ring_and_a_cut_cone_place_as_they_do_alone() {
    let tol = Tol::witness();
    let ring = turned::<f64>(&[[1.0, -0.3, 1.0], [1.0, 0.3, 1.0]], [0.0; 3]);
    let block = finished(
        "block",
        brick::<f64>((0.9, 3.0), (-2.0, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    let cone = [
        [0.0, 0.0, 0.0],
        [0.5, 0.0, 0.0],
        [0.2, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let cone = turned::<f64>(&cone, [0.0; 3]);
    let lean = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.4);
    let lean = Affine3::from_parts(lean.linear, Vec3::new(0.0, 0.5, 0.0));
    let half = brick::<f64>((-3.0, 3.0), (0.0, 4.0), (-3.0, 3.0), tol);
    let half = topo::transform_rigid(
        &finished("half", half, tol),
        &geom_core::test_support::rigid(&lean, tol),
    );
    let half = finished("leaned", half.unwrap(), tol);
    for (what, a, b) in [("ring", &ring, &block), ("cone", &cone, &half)] {
        let cut = topo::subtract(a, b, tol).expect("the cut builds");
        read_once(what, &cut.body().expect("a body").body);
    }
}
