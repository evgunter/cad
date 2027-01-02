//! Review probes for PR 9152 (r1). Scratch.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods,
    clippy::print_stdout,
    clippy::print_stderr
)]

use crate::shared::tol::band;
use geom::{Conic, Curve3, Ellipse, Frame, Surface};
use geom_brep::PcurveCache;
use geom_core::{Point3, Size, Vec3};

fn anchored(a: f64, b: f64) -> Ellipse<f64> {
    Ellipse::anchored(
        Point3::new(1.3, -0.7, 0.4),
        Vec3::new(
            0.552_224_005_079_454_5,
            0.311_002_641_842_427_3,
            0.773_515_355_362_152_8,
        ),
        Vec3::new(
            0.681_651_412_537_234_2,
            -0.702_621_773_621_506,
            -0.204_142_095_166_485_82,
        ),
        Size::fixture(a),
        Size::fixture(b),
    )
}

fn plane_of(e: &Ellipse<f64>, lift: f64) -> Surface<f64> {
    let (n, u) = (e.axis(), e.u_ref());
    Surface::Plane {
        frame: Frame::new(Point3::new(1.3, -0.7, 0.4) + n * lift, n, u),
    }
}

fn short(s: String) -> String {
    s.chars().take(150).collect()
}

#[test]
fn p1_ladder() {
    let eps = band().zero();
    println!("eps = {eps:e}");
    for a in [1e2_f64, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9] {
        for (shape, b) in [("fat", 0.3 * a), ("thin", 1.04 * a.sqrt())] {
            let e = anchored(a, b);
            for lift in [0.0, 0.5, 2.0, 5.0, 12.0, 30.0] {
                let plane = plane_of(&e, lift * eps);
                let carrier = Curve3::Ellipse(e);
                let half = 10.0 / e.semi_axes().1;
                let r = geom_brep::chart_pcurve(&carrier, &plane, band())
                    .map_err(|r| format!("chart_pcurve: {r:?}"))
                    .and_then(|image| {
                        PcurveCache::certify(image, -half, half, &carrier, &plane, band())
                            .map(|c| {
                                format!(
                                    "OK env={:e} maxres={:e}",
                                    c.certificate().envelope,
                                    c.certificate().max_residual
                                )
                            })
                            .map_err(|r| format!("certify: {r:?}"))
                    });
                let s = match r {
                    Ok(s) => s,
                    Err(s) => format!("ERR {}", short(s)),
                };
                println!("LADDER a={a:e} {shape} lift={lift}eps: {s}");
            }
        }
    }
}

#[test]
fn p8_centre_held_envelope() {
    let plane = Surface::Plane {
        frame: Frame::new(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), Vec3::unit_x()),
    };
    for r in [1.0_f64, 1e3, 1e6, 1e7, 1e8, 1e9] {
        let centre = Point3::new(0.1 + 0.3 * r, -0.2, 0.5);
        let circ = geom::Circle::new(
            Frame::new(centre, Vec3::unit_z(), Vec3::unit_x()),
            Size::fixture(r),
        );
        let carrier = Curve3::Circle(circ);
        let p = geom_brep::chart_pcurve(&carrier, &plane, band()).unwrap();
        let half = 10.0 / r;
        let res = PcurveCache::certify(p, -half, half, &carrier, &plane, band());
        let s: String = format!(
            "{:?}",
            res.map(|c| (c.certificate().envelope, c.certificate().max_residual))
        )
        .chars()
        .take(120)
        .collect();
        println!("CENTREHELD r={r:e}: certify ±10m: {s}");
    }
}
