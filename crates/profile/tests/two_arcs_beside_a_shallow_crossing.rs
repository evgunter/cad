//! **Two arcs within ε of each other beside a shallow crossing are no
//! loop.** Review row for PR 10043: red at `ca9bd9c37`, where these
//! validate; on main (`35139514a`) they refuse as `SliverLoop`.
//!
//! Two unit circles `d` apart cross at ±90° at an angle of `d` radians,
//! so they stay within ε of each other for `ε/d` either side of each
//! crossing: 0.04 m at `d = 20ε`. Their internal clearance is `d`, past
//! the band, so the pair reads as a proper secant and `seg::run_together`
//! is never asked.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, Interval, Point2, Tol};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};

use crate::common;

test_utils::gated_to![
    "crates/profile/src/seg.rs",
    "crates/profile/src/validate.rs",
    "crates/profile/tests/common/",
];

type Circle = (Point2<f64>, f64);

fn rim((c, r): Circle, angle: f64) -> Point2<f64> {
    Point2::new(c.x + r * angle.cos(), c.y + r * angle.sin())
}

fn arc_between(circle: Circle, p: Point2<f64>, q: Point2<f64>) -> Segment<f64> {
    let (u, v) = (p - circle.0, q - circle.0);
    Segment::Arc(Arc2 {
        centre: circle.0,
        radius: circle.1,
        sweep: u.perp_dot(v).atan2(u.dot(v)),
    })
}

/// Out along the first circle from `v` to `w` and back along the second.
fn two_arcs(one: Circle, two: Circle, v: Point2<f64>, w: Point2<f64>) -> Profile<f64> {
    Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::new([
            (v, arc_between(one, v, w)),
            (w, arc_between(two, w, v)),
        ])],
    )
}

#[test]
fn two_arcs_within_eps_beside_a_shallow_crossing_bound_no_loop() {
    let eps = Tol::witness().eps();
    let quarter = core::f64::consts::FRAC_PI_2;
    for d in [12.0, 20.0, 50.0, 200.0] {
        let one = (Point2::new(0.0, 0.0), 1.0);
        let two = (Point2::new(d * eps, 0.0), 1.0);
        for widest in [0.3, 0.8] {
            // At angle `quarter − a` the circles stand `d·sin a` apart.
            let far = (widest / d).asin();
            let near = (0.3 * widest / d).asin();
            let crossing = Point2::new(0.5 * d * eps, (1.0 - 0.25 * (d * eps).powi(2)).sqrt());
            for (name, v) in [
                ("a corner at the crossing", crossing),
                ("both corners past the crossing", rim(one, quarter - near)),
            ] {
                let p = two_arcs(one, two, v, rim(one, quarter - far));
                let what = format!(
                    "{name}, circles {d}ε apart, widest {widest}ε over {:.1e} m",
                    far - near
                );
                assert!(
                    p.validate(Tol::witness()).is_err(),
                    "a loop nowhere wider than ε validates at f64: {what}"
                );
                assert!(
                    common::lift::<Interval>(&p)
                        .validate(Tol::witness())
                        .is_err(),
                    "a loop nowhere wider than ε validates at Interval: {what}"
                );
            }
        }
    }
}
