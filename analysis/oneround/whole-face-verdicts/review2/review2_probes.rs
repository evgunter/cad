//! Second review's probes of the split's whole-face door (PR 7931).
//! Each prints a table; none asserts, so the same file runs on the base.

use geom_core::{Band, Point3, Tol, Vec3};

use super::{SplitPart, split};

fn arm(got: &Result<super::SplitResult<f64>, super::SplitError>) -> String {
    match got {
        Ok(r) => match (&r.above, &r.below) {
            (SplitPart::Empty, SplitPart::Body(_)) => "whole below".into(),
            (SplitPart::Body(_), SplitPart::Empty) => "whole above".into(),
            (SplitPart::Body(_), SplitPart::Body(_)) => "two pieces".into(),
            _ => "empty both".into(),
        },
        Err(e) => {
            let s = format!("{e:?}");
            let s: String = s.chars().take(110).collect();
            s.replace('\n', " ")
        }
    }
}

/// A seamless cone (the `cone_cap` fixture: a cone face holding its apex
/// inside, bounded by one circle, and its base disc), 100 tall, radius 1,
/// split through a rim vertex by a plane turned `c·ε` off the cone's
/// tangent plane there: `along` moves the apex off the plane by `100·c·ε`
/// (a true oblique), `about` holds the ruling in the plane.
#[test]
fn review2_seamless_cone_near_tangent_at_a_rim_vertex() {
    let tol = Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    let alpha = 0.01f64.atan();
    let (body, _cap) = crate::test_support_fixtures::cone_cap(alpha, 100.0, tol);
    let body = match <f64 as crate::AtRestPolicy>::finish(crate::Built::of(body), tol) {
        Ok(body) => body,
        Err(e) => {
            println!("PROBE cone: the m-1 row's fixture (cone_cap) is no finished body: {e:?}");
            return;
        }
    };
    let v = Point3::new(1.0, 0.0, 100.0);
    let g = Vec3::new(1.0, 0.0, 100.0).normalize();
    let outward = Vec3::new(alpha.cos(), 0.0, -alpha.sin());
    let t = Vec3::new(0.0, 1.0, 0.0);
    println!("PROBE cone eps={eps:e} k={}", Band::linear(tol).unwrap().escalate() / eps);
    for (how, w) in [("along", g), ("about", t)] {
        for c in [0.0, 0.004, 0.05, 0.2, 0.4, 1.0, 2.0, 12.0] {
            for sc in [1.0, -1.0] {
                if c == 0.0 && sc < 0.0 {
                    continue;
                }
                for s in [1.0, -1.0] {
                    let n = (outward + w * (sc * c * eps)).normalize() * s;
                    let plane = crate::test_support_fixtures::split_plane(v, n, tol);
                    let got = split(&body, &plane, tol);
                    println!("PROBE cone {how} c={:+} normal={s:+}: {}", sc * c, arm(&got));
                }
            }
        }
    }
}
