//! **A wall is read off the cap it shares its rim with where the cap
//! pinches** (`topo::clearance::embedded`): a rod of radius 1 standing
//! inside a rod of radius 2, tangent to it along a ruling, both cut by one
//! plane slanted `0.3` rad about `x`, the inner kept below it and the outer
//! above. The two rims are ellipses in that plane, tangent at `(2, 0, 0)`,
//! so the cap left between them narrows to the touch from both sides and
//! no presentation reads it there. The outer wall is read there, its two
//! rim arcs as one run, and leaves the cap's plane: the plane signs it. The
//! two walls share the touch alone, and are parted there by their two rims
//! (`injective::tied_apart`), one of them read on from one arc into the next.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, Embedding, embedded};
use topo::{AtRestBody, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The plane's slant about `x`.
const TILT: f64 = 0.3;

/// The rod of radius `r` about `(cx, 0)`, its two vertices off the touch,
/// kept below the slanted plane or above it, to `|z| = 3`.
fn rod(r: f64, cx: f64, below: bool) -> AtRestBody<f64> {
    let rim = RawLoop::new((0..2).map(|k| {
        let a = FRAC_PI_2 + PI * f64::from(k);
        (
            Point2::new(cx + r * a.cos(), r * a.sin()),
            Segment::Arc(Arc2 {
                centre: Point2::new(cx, 0.0),
                radius: r,
                sweep: PI,
            }),
        )
    }));
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol())
        .unwrap();
    let extent = Extrusion::Distance {
        depth: 6.0,
        side: ExtrudeSide::Along,
    };
    let rigid = |m: Affine3<f64>| geom_core::test_support::rigid(&m, tol());
    let tall = topo::transform_rigid(
        &extrude(&profile, extent, tol()).unwrap().body,
        &rigid(Affine3::translation(Vec3::new(0.0, 0.0, -3.0))),
    )
    .unwrap();
    let z = if below { (-10.0, 0.0) } else { (0.0, 10.0) };
    let half = topo::transform_rigid(
        &brick::<f64>((-10.0, 10.0), (-10.0, 10.0), z, tol()),
        &rigid(Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::unit_x(),
            TILT,
        )),
    )
    .unwrap();
    let cut = topo::intersect(
        &finished("the rod", tall, tol()),
        &finished("the half-space", half, tol()),
        tol(),
    );
    cut.unwrap().body().unwrap().body.clone()
}

/// The two rods united at their touch.
fn united() -> AtRestBody<f64> {
    let united = topo::union(&rod(1.0, 1.0, true), &rod(2.0, 0.0, false), tol());
    united.unwrap().body().unwrap().body.clone()
}

/// The verdict on `faces` of `body`.
fn asked_of(body: &AtRestBody<f64>, faces: Vec<FaceKey>) -> Embedding {
    let budgets = Budgets {
        max_cell_pairs: 1 << 16,
        ..Budgets::MIN_SEPARATION
    };
    let band = geom_core::Band::linear(tol()).unwrap();
    embedded(&body.geometric(), faces, band, budgets).verdict
}

/// **The whole body is `Embedded`**, as built and turned about a generic axis:
/// its two walls stand on opposite sides of the slanted plane, their rims
/// tangent at the touch, and one rim runs on through it from one arc into
/// another of its own statement. Red if the tied-vertex arm reads no such run.
#[test]
fn two_rods_tangent_at_a_slanted_cut_are_embedded() {
    let turn =
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.7), Vec3::new(1.0, 2.0, 3.0), 0.7);
    let turn = geom_core::test_support::rigid(&turn, tol());
    let built = united();
    let turned = topo::transform_rigid(&built, &turn).unwrap();
    for (pose, body) in [
        ("as built", built),
        ("turned", finished("the turned body", turned, tol())),
    ] {
        let faces: Vec<FaceKey> = body.geometric().body().faces().map(|(f, _)| f).collect();
        let verdict = asked_of(&body, faces);
        assert!(
            matches!(verdict, Embedding::Embedded),
            "{pose}: {verdict:?}"
        );
    }
}

/// **The cap between the rims and the outer wall, asked alone, are
/// `Embedded`.** Red if a wall whose two shared arcs are one run the cap's
/// plane signs is typed stuck against the cap where the cap is unread.
#[test]
fn the_cap_between_two_tangent_rims_and_its_wall_are_embedded() {
    let body = united();
    let of = body.geometric();
    let b = of.body();
    let touch = Point3::new(2.0, 0.0, 0.0);
    let at_touch = |f: FaceKey| {
        b.vertices().any(|(v, x)| {
            (*b.get_point(x.point).unwrap() - touch).norm() < 1e-9
                && b.faces_of_vertex(v).is_some_and(|a| a.contains(&f))
        })
    };
    let mut asked = 0;
    let faces: Vec<FaceKey> = b.faces().map(|(f, _)| f).filter(|&f| at_touch(f)).collect();
    for &cap in &faces {
        for &wall in &faces {
            let kind = |f| b.face_surface(f).unwrap().kind();
            if kind(cap) != geom::SurfaceKind::Plane
                || kind(wall) != geom::SurfaceKind::Cylinder
                || topo::query::edges_between(b, cap, wall).is_none_or(|e| e.is_empty())
            {
                continue;
            }
            asked += 1;
            let verdict = asked_of(&body, vec![cap, wall]);
            assert!(
                matches!(verdict, Embedding::Embedded),
                "{cap:?} × {wall:?}: {verdict:?}"
            );
        }
    }
    assert_eq!(asked, 2, "the cap shares a rim at the touch with each wall");
}
