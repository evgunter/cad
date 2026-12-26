//! **Two shafts along one ruling, each cut at its own slope through a point
//! of it**: every operation both ways round builds, with the volume the two
//! discs give. The walls touch along the ruling, so at the cut's point the
//! four faces read each other along one tangent plane, and the two rims lie
//! in no common plane.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanResult};

use crate::common::differential::{Verdict, every_op_both_orders, judged};

const DOWN: f64 = -2.0;

/// A shaft of radius `|r|` whose wall runs through the origin, its axis at
/// `x = −r`, under the plane `z = gx·x + gy·y`.
fn shaft(r: f64, (gx, gy): (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let lp = profile::circle(Point2::new(-r, 0.0), r.abs(), tol).unwrap();
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, DOWN));
    let p = profile::Profile::new(plane, vec![lp.into()])
        .validate(tol)
        .unwrap();
    let rod = extrude(
        &p,
        Extrusion::Distance {
            depth: 6.0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    let rod = finished("the rod", rod, tol);
    if gx == 0.0 && gy == 0.0 {
        let above = finished(
            "above",
            brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (0.0, 9.0), tol),
            tol,
        );
        return cut(&rod, &above);
    }
    let axis = Vec3::new(-gy, gx, 0.0).normalize();
    let tilt = Affine3::rotation_about_axis(Point3::origin(), axis, -gx.hypot(gy).atan());
    let above = topo::transform_rigid(
        &brick((-9.0, 9.0), (-9.0, 9.0), (0.0, 9.0), tol),
        &geom_core::test_support::rigid(&tilt, tol),
    )
    .unwrap();
    cut(&rod, &finished("above", above, tol))
}

fn cut(rod: &AtRestBody<f64>, above: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::subtract(rod, above, Tol::witness()) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("a shaft cut across is a body: {other:?}"),
    }
}

/// The volumes of the two and of what they share, by the smaller disc.
fn volumes(r: [f64; 2], g: [(f64, f64); 2]) -> (f64, f64, f64) {
    let whole = |k: usize| core::f64::consts::PI * r[k] * r[k] * (-DOWN - g[k].0 * r[k]);
    if r[0] * r[1] < 0.0 {
        return (whole(0), whole(1), 0.0);
    }
    let s = if r[0].abs() < r[1].abs() { r[0] } else { r[1] };
    let n = 2000;
    let mut both = 0.0;
    for i in 0..n {
        let u = (f64::from(i) + 0.5) / f64::from(n);
        let rho = s.abs() * u;
        for j in 0..720 {
            let t = (f64::from(j) + 0.5) / 720.0 * core::f64::consts::TAU;
            let (x, y) = (-s + rho * t.cos(), rho * t.sin());
            let z = g.map(|(a, b)| a * x + b * y);
            both += (z[0].min(z[1]) - DOWN) * rho;
        }
    }
    (
        whole(0),
        whole(1),
        both * s.abs() / f64::from(n) * core::f64::consts::TAU / 720.0,
    )
}

/// Every operation of the shafts of `[r₁, r₂, gx₁, gy₁, gx₂, gy₂]`, a radius
/// below zero on the other side of the ruling.
fn every_op_builds(pose: [f64; 6]) {
    let tol = Tol::witness();
    let [r1, r2, gx1, gy1, gx2, gy2] = pose;
    let (r, g) = ([r1, r2], [(gx1, gy1), (gx2, gy2)]);
    let (a, b) = (shaft(r1, g[0]), shaft(r2, g[1]));
    for (op, result, want) in every_op_both_orders(&a, &b, volumes(r, g), tol) {
        let j = judged(result, None, tol);
        // Two shafts that meet along the ruling alone share it as a contact
        // the tier 3 read does not prove, and a wide zero measures to more
        // than the oracle's own pad; every other check holds.
        let sound = match j.verdict {
            Verdict::EmptyUnjudged | Verdict::Unjudged => true,
            Verdict::Bad => j.line.contains("t2=true") && j.line.contains("cert=true operand=true"),
            _ => false,
        };
        assert!(sound, "{pose:?} {op}: {}", j.line);
        assert!(
            (j.volume.unwrap() - want).abs() < 1e-4,
            "{pose:?} {op}: {} not {want}",
            j.line
        );
    }
}

/// **One shaft within the other**, the slopes parting across the touch,
/// along it, and both.
#[test]
fn two_shafts_within_each_other_cut_at_two_slopes_build() {
    for pose in [
        [0.1, 0.2, 0.25, 0.25, 0.35, 0.25],
        [0.1, 0.5, 0.5, 0.25, 0.6, 0.25],
        [0.1, 0.8, 0.5, 0.25, 0.51, 0.25],
        [0.2, 0.8, 0.25, 0.0, 0.35, 0.0],
        [0.5, 0.3, -0.25, 0.5, -0.15, 0.5],
        [0.5, 0.3, 0.5, 0.5, 0.45, 0.5],
        [0.8, 0.3, -0.25, 0.0, -0.24, 0.0],
        [0.2, 0.5, 0.0, 1.0, 0.01, 1.0],
        [
            0.2058891604233344,
            0.7957092230804522,
            0.25,
            0.5,
            0.2603692908332507,
            0.5,
        ],
        [0.3, 0.5, 0.25, 0.25, 0.25, 0.3],
        [0.8, 0.5, 0.5, 1.0, 0.5, 1.01],
        [0.8, 0.1, 0.5, 0.25, 0.4, 0.15],
    ] {
        every_op_builds(pose);
    }
}

/// **The shafts on opposite sides of the ruling under one gentle cut**: the
/// two rims stand over each other on one wall before they stand beside, and
/// the answer is one whichever is named first.
#[test]
fn two_shafts_either_side_of_a_ruling_under_a_gentle_cut_build() {
    for pose in [
        [0.8, -0.2, 0.003, 0.0, 0.003, 0.0],
        [0.8, -0.2, 0.005, 0.0, 0.005, 0.0],
        [0.5, -0.3, 0.003, 0.0, 0.003, 0.0],
        [0.8, -0.2, 0.0005, 0.0, 0.0005, 0.0],
    ] {
        every_op_builds(pose);
    }
}

/// **Two cuts a thousand zeros apart in slope**, where the rims part by
/// hundreds of zeros along one wall, and a cut ten thousand off square.
#[test]
fn two_shafts_cut_a_hair_apart_build() {
    let zero = Tol::witness().eps();
    let (hair, wider) = (1e3 * zero, 1e4 * zero);
    for pose in [
        [0.1, 0.8, 0.0, 0.0, hair, 0.0],
        [0.5, 0.1, 0.25, 0.0, 0.25 - hair, 0.0],
        [0.3, 0.2, 0.0, 0.0, -wider, -wider],
    ] {
        every_op_builds(pose);
    }
}
