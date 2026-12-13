//! Review 9150 r1, BASE ONLY: main's rotated harmonics' `F(anchor)` for an
//! arc-held ellipse beside a sphere (the PR's table (a), third column).
use std::fmt::Write as _;

use geom::Conic;
use geom_core::{Point3, Vec3};

#[test]
fn review_table_a_base() {
    let dir = std::env::var("REVIEW_OUT").unwrap();
    let mut out = String::new();
    let s0 = Point3::new(0.5, -0.25, 0.125);
    let (xh, zh) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    for a in [1e4, 1e6, 1e8, 1e9] {
        for held in ["arc", "centre"] {
            let (su, sv) = (geom_core::Size::fixture(a), geom_core::Size::fixture(0.3 * a));
            let e = if held == "arc" {
                geom::Ellipse::anchored(s0, zh, xh, su, sv)
            } else {
                geom::Ellipse::new(geom::Frame::new(s0 - xh * a, zh, xh), su, sv)
            };
            let p = e.point_at(0.3);
            for d in [
                Vec3::new(-0.05, 0.01, 0.02),
                Vec3::new(-0.3, 0.2, 0.1),
                Vec3::new(0.4, -0.8, 0.3),
                Vec3::new(-1.2, 0.9, -0.8),
                Vec3::new(0.02, 0.04, -0.03),
            ] {
                let o = s0 + d;
                let r = d.norm() * 1.03;
                let h = crate::conic_sphere_harmonics(&e, o, r);
                for anchor in [0.0, 1e-9, -2e-8, 1e-7, 3e-7, 0.3, -2.0, 3.0] {
                    let (sa, ca) = f64::sin_cos(anchor);
                    let (s2a, c2a) = f64::sin_cos(2.0 * anchor);
                    let a0 = h.c0 + (h.c1 * ca + h.s1 * sa) + (h.c2 * c2a + h.s2 * s2a);
                    let _ = writeln!(
                        out,
                        "TA held={held} a={a:?} anchor={anchor:?} S={:?},{:?},{:?} o={:?},{:?},{:?} r={r:?} a0={a0:?} p03={:?},{:?},{:?}",
                        s0.x, s0.y, s0.z, o.x, o.y, o.z, p.x, p.y, p.z
                    );
                }
            }
        }
    }
    std::fs::write(format!("{dir}/table_a.txt"), out).unwrap();
}
