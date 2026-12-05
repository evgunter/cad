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

fn certify_at(spec: Option<EdgeCurveSpec<f64>>, a: Point3<f64>) -> String {
    let Some(spec) = spec else { return "NO SPEC (arc_of_circle refused)".into() };
    match EdgeCurve::certify(
        spec,
        a,
        a,
        |_| Err(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    ) {
        Ok(c) => format!("CERTIFIES (max_residual {:e})", c.certificate().max_residual),
        Err(e) => format!("REFUSED {e:?}").chars().take(200).collect(),
    }
}

/// Q4(a): a whole-turn arc whose start is its end, near the session
/// box's +x face, through `arc_of_circle`, beside the placeholder there.
#[test]
fn null_joint_probe_whole_turn_arc_by_the_box_face() {
    let tau = core::f64::consts::TAU;
    for (cx, r) in [(999.0, 0.5), (999.0, 0.9), (999.0, 1.0), (998.5, 1.0), (0.0, 1.0)] {
        for t0 in [0.0, 1.0] {
            let carrier = geom::Curve3::circle(
                Point3::new(cx, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(r),
                Vec3::unit_x(),
            );
            let start = carrier.eval(t0);
            let spec = EdgeCurveSpec::arc_of_circle(carrier, t0, t0 + tau);
            let end = spec.as_ref().map(|s| s.carrier.eval(s.param_end));
            println!(
                "PROBE4A arc centre x={cx} r={r} t0={t0}: start={start:?} end==start bitwise:{:?} -> {}",
                end.map(|e| (e.x.to_bits(), e.y.to_bits(), e.z.to_bits()) == (start.x.to_bits(), start.y.to_bits(), start.z.to_bits())),
                certify_at(spec, start)
            );
        }
    }
    for px in [997.0, 998.5, 999.5, 1000.0] {
        let p = Point3::new(px, 0.0, 0.0);
        println!(
            "PROBE4A placeholder at x={px} (circle reaches x={}): {}",
            px + 2.0,
            certify_at(Some(EdgeCurveSpec::self_loop_circle_at(p)), p)
        );
    }
}
