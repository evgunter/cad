//! Review probes for PR 9138, second read (the chosen seam).
use super::*;
use core::f64::consts::PI;
use geom_core::{Bounds, Interval};

fn lift_curve(e: &geom::Ellipse<f64>) -> geom::Curve3<Interval> {
    geom::Curve3::Ellipse(e.map_scalar(
        |f| f.map_scalar(Interval::from_f64),
        &geom_core::lift::Stated(Interval::from_f64),
    ))
}

fn fixtures() -> Vec<(&'static str, geom::Ellipse<f64>)> {
    let (at, n, toward) = (
        Point3::new(0.3, -1.1, 2.0),
        Vec3::new(0.2, 0.9, -0.3),
        Vec3::new(1.0, 0.1, 0.4),
    );
    let (a, b) = (geom_core::Size::fixture(1.7), geom_core::Size::fixture(0.6));
    let anch = geom::Ellipse::anchored(at, n, toward, a, b);
    let centre = geom::Ellipse::new(anch.frame(), a, b);
    let centre_minor = geom::Ellipse::new(anch.frame(), b, a);
    vec![("centre(major seam)", centre), ("centre(minor seam)", centre_minor), ("arc", anch)]
}

/// Sites at the sixteenths and at generic places, as points and as
/// boxes; every pair and every whole turn, both ways: which windows are
/// wide at Interval, and where the Interval carrier is seamed at the
/// other end from the f64 one.
#[test]
fn chord_windows_at_interval_and_against_f64() {
    let mut sites: Vec<(String, f64)> = Vec::new();
    for k in 0..16 {
        sites.push((format!("{k}π/8"), f64::from(k) * PI / 8.0));
    }
    for g in [0.1, 0.77, 1.3, 2.05, 2.9, 3.7, 4.4, 5.9] {
        sites.push((format!("{g}"), g));
    }
    for (what, e) in fixtures() {
        let ci = section_conic(lift_curve(&e)).unwrap();
        let cf = section_conic(geom::Curve3::Ellipse(e)).unwrap();
        for pad in [0.0, 1e-13] {
            let (mut n, mut wide, mut opposite, mut not_inside) = (0, Vec::new(), Vec::new(), 0);
            for (ni, ti) in &sites {
                for (nj, tj) in &sites {
                    for ccw in [true, false] {
                        let p1f = cf.carrier.eval(*ti);
                        let p2f = (ni != nj).then(|| cf.carrier.eval(*tj));
                        let boxed = |p: Point3<f64>| p.map(|x| Interval::from_bounds(x - pad, x + pad));
                        let (p1, p2) = (boxed(p1f), p2f.map(boxed));
                        n += 1;
                        let (ci_c, t0, t1) = chord_arc(SectionCurve::Conic(ci.clone()), FaceKey::default(), p1, p2, ccw).unwrap();
                        let (cf_c, f0, f1) = chord_arc(SectionCurve::Conic(cf.clone()), FaceKey::default(), p1f, p2f, ccw).unwrap();
                        let w = (t0.hi() - t0.lo()).max(t1.hi() - t1.lo());
                        if w > 1e-6 {
                            wide.push(format!("{ni}->{nj} ccw {ccw}: {w:e}"));
                        }
                        let (geom::Curve3::Ellipse(a), geom::Curve3::Ellipse(b)) = (&ci_c, &cf_c) else { panic!() };
                        let (u, v) = (a.frame().u_ref(), b.frame().u_ref());
                        let dot = u.x.lo() * v.x + u.y.lo() * v.y + u.z.lo() * v.z;
                        if dot < 0.0 {
                            opposite.push(format!("{ni}->{nj} ccw {ccw}: f64 [{f0:.4}, {f1:.4}] Interval [{:.4}, {:.4}]", t0.lo(), t1.hi()));
                        } else if w <= 1e-6 && !(t0.lo() - 1e-9 <= f0 && f0 <= t0.hi() + 1e-9 && t1.lo() - 1e-9 <= f1 && f1 <= t1.hi() + 1e-9) {
                            not_inside += 1;
                        }
                        let miss = cf_c.eval(f0).distance(p1f).max(cf_c.eval(f1).distance(p2f.unwrap_or(p1f)));
                        assert!(miss < 1e-13 && f1 > f0, "{what} f64 {ni}->{nj} ccw {ccw}: {miss:e} [{f0}, {f1}]");
                        assert!(f0.abs() <= 1.5 * PI + 1e-9, "{what} f64 start {f0}");
                    }
                }
            }
            eprintln!("{what}, pad {pad:e}: {n} arcs; wide at Interval {}; Interval seamed at the other end from f64: {}; same end but f64 window outside: {not_inside}", wide.len(), opposite.len());
            for r in wide.iter().take(12) { eprintln!("   WIDE {r}"); }
            for r in opposite.iter().take(6) { eprintln!("   OPPOSITE {r}"); }
        }
    }
}
