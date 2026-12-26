//! MEASUREMENT ONLY (lane line-arc-tangent): the inflection-ruling box
//! of `tests/a_box_along_a_fillets_line_arc_junction.rs`, every op in
//! both orders over the test's box spans, at rest or turned. Run with
//! `CAD_GATE_LOG=<dir>` for the gate-ask log.
//!
//! `cargo run -p sweep --release --example line_arc_tangent_probe -- [turned] [z0 z1]`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_8;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::AtRestBody;

const R: f64 = 0.2;

fn tol() -> Tol {
    Tol::witness()
}

fn posed(what: &str, body: topo::Body<f64>, pose: &Affine3<f64>) -> AtRestBody<f64> {
    let body = topo::transform_rigid(&body, &geom_core::test_support::rigid(pose, tol())).unwrap();
    finished(what, body, tol())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pose = if args.iter().any(|a| a == "turned") {
        Affine3::rotation_about_axis(
            Point3::new(0.25, -0.5, 0.125),
            Vec3::new(1.0, 0.0, 0.0),
            0.7,
        )
    } else {
        Affine3::translation(Vec3::new(0.0, 0.0, 0.0))
    };
    let nums: Vec<f64> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let spans: Vec<(f64, f64)> = if nums.len() == 2 {
        vec![(nums[0], nums[1])]
    } else {
        vec![
            (0.0, 1.0),
            (0.0, 0.5),
            (-0.5, 1.0),
            (-0.5, 1.5),
            (0.25, 0.75),
            (0.0, 1.5),
            (0.5, 1.5),
            (0.5, 1.0),
            (-0.5, 0.5),
        ]
    };
    let t = FRAC_PI_8.tan();
    let chain = vec![
        (Point2::new(-1.0, -1.0), 0.0),
        (Point2::new(1.0, -1.0), 0.0),
        (Point2::new(1.0, 1.0 - R), t),
        (Point2::new(1.0 - R, 1.0), -t),
        (Point2::new(1.0 - 2.0 * R, 1.0 + R), 0.0),
        (Point2::new(-1.0, 1.0 + R), 0.0),
    ];
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)])
        .validate(tol())
        .unwrap();
    let depth = Extrusion::straight(1.0, ExtrudeSide::Along);
    let a = posed(
        "the inflected prism",
        extrude(&profile, depth, tol()).unwrap().body.into_body(),
        &pose,
    );
    for z in spans {
        let b = posed("the box", brick((0.5, 1.5), (0.5, 1.0), z, tol()), &pose);
        for (name, x, y, op) in [
            ("A u B", &a, &b, 0),
            ("B u A", &b, &a, 0),
            ("A n B", &a, &b, 1),
            ("B n A", &b, &a, 1),
            ("A - B", &a, &b, 2),
            ("B - A", &b, &a, 2),
        ] {
            let t0 = std::time::Instant::now();
            let r = match op {
                0 => topo::union(x, y, tol()),
                1 => topo::intersect(x, y, tol()),
                _ => topo::subtract(x, y, tol()),
            };
            println!(
                "OP\tz={z:?}\t{name}\t{}\t{:.1}s",
                if r.is_ok() { "ok" } else { "err" },
                t0.elapsed().as_secs_f64()
            );
        }
    }
}
