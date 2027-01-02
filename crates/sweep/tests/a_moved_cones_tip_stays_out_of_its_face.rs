//! **A move that would put a cone's tip inside the cone's own face
//! refuses**, at every offset door, and leaves the body as it was. A cone
//! face holds its apex only as a vertex, so the face the move asks for is
//! no face of a finished body. And **a tip that stays a corner moves with
//! its cone**, whichever way the cone's axis runs against the body's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::a_plane_moved_on_a_cone_takes_its_conic::{cut, moved, tilted};
use crate::common::approx::band;
use crate::common::oracles::{simpson, weighs};
use crate::reach_cone_split::revolved;
use crate::revolve_common::{axis_y, validated};
use crate::sf2b_r2_probes::whole_cone_wedge;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use profile::{ProfileLoop, RawLoop};
use sweep::{Revolution, revolve};
use topo::{AtRestBody, Body, ReplaceFaceError};

/// Every chart of `body` moved out by `out`, or in by its negative.
fn all_by(body: &Body<f64>, out: f64) -> Vec<topo::ChartMove<f64>> {
    let mut charts: Vec<(topo::SurfaceKey, topo::ChartMove<f64>)> = Vec::new();
    for (key, face) in body.faces() {
        match charts.iter_mut().find(|(s, _)| *s == face.surface) {
            Some((_, chart)) => chart.faces.push(key),
            None => charts.push((
                face.surface,
                topo::ChartMove {
                    faces: vec![key],
                    distance: face.sense.signed(out),
                },
            )),
        }
    }
    charts.into_iter().map(|(_, chart)| chart).collect()
}

/// Where `body`'s vertices stand and the surface each face is on, written
/// out to the last digit, so two bodies can be compared.
pub(crate) fn stands(body: &Body<f64>) -> String {
    let points: Vec<_> = body
        .vertices()
        .map(|(_, v)| body.get_point(v.point).unwrap())
        .collect();
    let surfaces: Vec<_> = body
        .faces()
        .map(|(k, _)| body.face_surface(k).unwrap())
        .collect();
    format!("{points:?} {surfaces:?}")
}

/// `body` moved whole through the axial door.
fn axial(body: &Body<f64>, out: f64) -> Result<Body<f64>, ReplaceFaceError<f64>> {
    let mut work = body.clone();
    let moves = all_by(body, out);
    let got = topo::offset_charts_together(&mut work, &moves, band(), Tol::witness());
    if got.is_err() {
        assert_eq!(
            stands(&work),
            stands(body),
            "a refused move leaves the body"
        );
    }
    got.map(|_| work)
}

/// Refused with the tip inside its cone's face, the face a cone's.
fn tip_inside(what: &str, body: &Body<f64>, got: Result<Body<f64>, ReplaceFaceError<f64>>) {
    match got.map(|_| ()) {
        Err(ReplaceFaceError::ApexInsideFace { face }) => assert!(
            matches!(body.face_surface(face), Ok(geom::Surface::Cone(_))),
            "{what}: the face named is the cone's"
        ),
        other => panic!("{what}: the tip comes inside its face, got {other:?}"),
    }
}

/// **A wedge of a whole cone grown on every side**: the moved caps leave the
/// axis inside the body, and the grown cone's tip stands in the middle of
/// its face. The general door reads the same at the cone's old window, which
/// reaches its apex.
#[test]
fn a_wedge_of_a_whole_cone_does_not_grow() {
    let tol = Tol::witness();
    for turn in [PI / 2.0, 2.0 * PI / 3.0] {
        for up in [true, false] {
            let what = format!("turn {turn}, apex up {up}");
            let body = whole_cone_wedge((1.0, 1.0), turn, up, tol);
            tip_inside(&what, &body, axial(&body, 0.05));
            let mut work = Body::clone(&body);
            let got = topo::offset_surfaces_together(
                &mut work,
                &all_by(&body, 0.05),
                band(),
                tol,
                WorkAllowance::ONE,
            );
            assert!(
                matches!(got, Err(ReplaceFaceError::ApexWindow { .. })),
                "{what}: the general door, got {:?}",
                got.err()
            );
            assert_eq!(stands(&work), stands(&body), "{what}: the general door");
        }
    }
}

/// **A block with a pit of that shape in it, thinned on every side**: the
/// pit's walls move as the wedge's do when it grows.
#[test]
fn a_block_does_not_thin_about_a_wedge_shaped_pit() {
    let tol = Tol::witness();
    let block = sweep::test_support::brick::<f64>((-2.0, 2.0), (0.0, 2.0), (-2.0, 2.0), tol);
    let block = sweep::test_support::finished("the block", block, tol);
    let pit = whole_cone_wedge((1.0, 1.0), FRAC_PI_2, true, tol);
    let topo::BooleanResult::Body(pitted) = topo::subtract(&block, &pit, tol).unwrap() else {
        panic!("the pit leaves a solid");
    };
    tip_inside("the pit", &pitted.body, axial(&pitted.body, -0.05));
}

/// **A cut beside a whole cone's axis moved past it**: the half without the
/// tip, its cut moved on until the tip is in what is left of the wall. Cut
/// along the axis, and at a tilt on either side of the parabola's.
#[test]
fn a_cut_does_not_move_past_a_cones_tip() {
    for (cone, name) in [
        (revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]), "tip up"),
        (revolved(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), "tip down"),
    ] {
        for (phi, d) in [(FRAC_PI_2, -0.2), (1.2, -0.35), (1.9, -0.35)] {
            let what = format!("{name}, tilt {phi}");
            let tip = Point3::new(0.0, if name == "tip up" { 1.0 } else { 0.0 }, 0.0);
            let n = tilted(phi);
            // The cut `0.1` past the tip along its normal.
            let at = tip + n * 0.1;
            let (above, _) = cut(&what, &cone, (at, phi), Affine3::identity());
            tip_inside(&what, &above, moved(&above, (at, n), d));
        }
    }
}

/// A pencil's wedge, a quarter turn of a cylinder of radius 1 under a cone
/// to its tip at height 2, united from the two, of which one is turned over
/// by half a turn about the wedge's bisector. So the cone's axis runs
/// against the cylinder's.
fn pencil(turn_the_cone: bool) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let wedge = |points: &[(f64, f64)]| {
        let lp = ProfileLoop::polygon(points.iter().map(|&(x, y)| Point2::new(x, y)));
        revolve(
            &validated(vec![lp]),
            axis_y(),
            Revolution::Partial(FRAC_PI_2),
            tol,
        )
        .unwrap()
        .body
        .into_body()
    };
    // The wedge runs from `x` toward `−z`.
    let over = |body: &Body<f64>, height: f64| {
        let turn = Affine3::rotation_about_axis(
            Point3::new(0.0, height, 0.0),
            Vec3::new(1.0, 0.0, -1.0) * core::f64::consts::FRAC_1_SQRT_2,
            PI,
        );
        topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol)).unwrap()
    };
    let shaft = wedge(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    let (shaft, point) = if turn_the_cone {
        (
            shaft,
            over(&wedge(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), 1.0),
        )
    } else {
        (
            over(&shaft, 0.5),
            wedge(&[(0.0, 1.0), (1.0, 1.0), (0.0, 2.0)]),
        )
    };
    let finished = |what, body| sweep::test_support::finished(what, body, tol);
    let united = topo::union(
        &finished("the shaft", shaft),
        &finished("the point", point),
        tol,
    );
    let topo::BooleanResult::Body(united) = united.unwrap() else {
        panic!("a pencil is a solid");
    };
    let mut body = Body::clone(&united.body);
    body.merge_coplanar_faces(tol).unwrap();
    finished("the pencil", body)
}

/// **A tip moves to its face's own side of the moved apex, whichever way its
/// cone runs**: the pencil's wedge moved in whole, and shelled. Red where
/// the cone's nappe is read up its own axis and not up the body's.
#[test]
fn a_tip_on_a_cone_turned_over_moves_with_its_face() {
    let tol = Tol::witness();
    // The quarter disc of radius `r` past the two caps moved in by `t`.
    let corner = |r: f64, t: f64| {
        if r * r <= 2.0 * t * t {
            return 0.0;
        }
        let end = (r * r - t * t).sqrt();
        r * r * (PI / 4.0 - (t / r).asin()) - t * (end - t)
    };
    let slant = 2f64.sqrt();
    let volume = |t: f64| {
        let shoulder = 1.0 + t - t * slant;
        let tip = 2.0 - 2.0 * t * slant;
        corner(1.0 - t, t) * (shoulder - t)
            + simpson(&|y| corner(2.0 - y - t * slant, t), shoulder, tip)
    };
    for turned in [true, false] {
        let body = pencil(turned);
        let runs = |kind: fn(&geom::Surface<f64>) -> Option<Vec3<f64>>| {
            body.faces()
                .find_map(|(k, _)| kind(body.face_surface(k).unwrap()))
                .unwrap()
        };
        let cone = runs(|s| match s {
            geom::Surface::Cone(cone) => Some(cone.axis()),
            _ => None,
        });
        let wall = runs(|s| match s {
            geom::Surface::Cylinder { frame, .. } => Some(frame.axis()),
            _ => None,
        });
        assert!(cone.dot(wall) < -0.5, "the two charts run opposite ways");
        weighs("the pencil", &body, volume(0.0));
        for t in [0.05, 0.1] {
            let what = format!("cone turned {turned}, by {t}");
            let inner = axial(&body, -t).unwrap_or_else(|e| {
                panic!("{what}: {}", e.render(geom_brep::recourse::Reading::Build))
            });
            let inner = sweep::test_support::finished(&what, inner, tol);
            weighs(&what, &inner, volume(t));
            let hollow = topo::shell(&body, t, tol, WorkAllowance::ONE).unwrap_or_else(|e| {
                panic!("{what}: {}", e.render(geom_brep::recourse::Reading::Build))
            });
            weighs(
                &format!("{what}, shelled"),
                &hollow.body,
                volume(0.0) - volume(t),
            );
        }
    }
}
