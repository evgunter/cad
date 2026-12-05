//! PROBE (oneround/null-joint): does the placeholder circle's endpoint
//! pin certify a pair of points a fraction of ε apart? Prints a table;
//! asserts nothing (measurement only).

use crate::shared::tol::{band, eps};
use geom_brep::{EdgeCurve, EdgeCurveSpec};
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Vec3};

fn try_pin(p: Point3<f64>, a: Point3<f64>, b: Point3<f64>) -> String {
    match EdgeCurve::certify(
        EdgeCurveSpec::self_loop_circle_at(p),
        a,
        b,
        |_| Err(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    ) {
        Ok(c) => format!("CERTIFIES (max_residual {:e})", c.certificate().max_residual),
        Err(e) => format!("REFUSED {e:?}").chars().take(160).collect(),
    }
}

#[test]
fn null_joint_probe_endpoint_pin_is_a_band_read() {
    let e = eps();
    println!("PROBE eps={e:e}");
    for p in [Point3::new(0.0, 0.0, 0.0), Point3::new(-2.0, 0.5, 7.0), Point3::new(123.456, -789.01, 31.4159)] {
        let s = EdgeCurveSpec::self_loop_circle_at(p);
        let (c0, c1) = (s.carrier.eval(s.param_start), s.carrier.eval(s.param_end));
        println!(
            "PROBE p={p:?} start==p bitwise:{} end==p bitwise:{} |start-p|={:e} |end-p|={:e}",
            (c0.x.to_bits(), c0.y.to_bits(), c0.z.to_bits()) == (p.x.to_bits(), p.y.to_bits(), p.z.to_bits()),
            (c1.x.to_bits(), c1.y.to_bits(), c1.z.to_bits()) == (p.x.to_bits(), p.y.to_bits(), p.z.to_bits()),
            (c0 - p).norm(),
            (c1 - p).norm()
        );
        for (dir, name) in [(Vec3::unit_x(), "x"), (Vec3::unit_y(), "y"), (Vec3::unit_z(), "z")] {
            for f in [0.0, 0.1, 0.5, 0.9, 1.1, 2.0, 5.0, 20.0] {
                let b = p + dir * (f * e);
                println!(
                    "PROBE p={p:?} end vertex b=p+{f}ε·{name}: (a=p,b) {} | (a=b,b=p) {}",
                    try_pin(p, p, b),
                    try_pin(p, b, p)
                );
            }
        }
    }
}
