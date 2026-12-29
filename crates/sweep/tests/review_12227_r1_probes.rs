//! **Review 12227 r1's probes** (a reviewer's probe branch, never merged):
//! the PR's frustum `F` (half-angle `atan ½` about `+y`, apex `(0, 2, 0)`,
//! base radius 1 at `y = 0`) cut short at `top`, against a partner whose
//! surface runs through the virtual apex: a rod (the PR's two poses) with
//! the top close to the apex, and a cone about `z` (a cone pair of two
//! cones) at a touch and at a node, on the axes and turned, every op in
//! both orders. Each row collects every op's outcome and fails once with
//! all of them. The oracle reads no kernel code.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::solid_truth::{self, Op, Solid, Want};
use crate::revolve_common::{axis_y, validated};
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
#[allow(unused_imports)]
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::AtRestBody;

const APEX_Y: f64 = 2.0;
fn fr(y: f64) -> f64 {
    (APEX_Y - y) / 2.0
}

fn turned() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.3, -0.2, 0.1))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, -2.0, 0.5).normalize(), 0.7)
}

fn posed(body: topo::Body<f64>, pose: &Affine3<f64>, what: &str) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        what,
        topo::transform_rigid(&body, &geom_core::test_support::rigid(pose, tol)).unwrap(),
        tol,
    )
}

/// A solid of revolution about `y` from its meridian polygon.
fn revolved(meridian: &[(f64, f64)]) -> topo::Body<f64> {
    let tol = Tol::witness();
    let lp = ProfileLoop::polygon(meridian.iter().map(|&(x, y)| Point2::new(x, y)));
    let mut body = revolve(&validated(vec![lp]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    body
}

/// `F` from `y = 0` to `y = top`, moved by `pose`, with its truth and volume.
fn frustum(top: f64, pose: &Affine3<f64>) -> (AtRestBody<f64>, Solid, f64) {
    let body = revolved(&[(0.0, 0.0), (fr(0.0), 0.0), (fr(top), top), (0.0, top)]);
    let (r0, r1) = (fr(0.0), fr(top));
    (
        posed(body, pose, "the frustum"),
        Solid::Revolved {
            y0: 0.0,
            y1: top,
            r0,
            k: -0.5,
            window: None,
        }
        .posed(*pose),
        PI * top * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0,
    )
}

/// The area of the disc of radius `r` about the origin between `x = a`
/// and `x = b`.
fn disc_between(r: f64, a: f64, b: f64) -> f64 {
    let below = |x: f64| {
        if x <= -r {
            0.0
        } else if x >= r {
            PI * r * r
        } else {
            x * (r * r - x * x).sqrt() + r * r * (x / r).asin() + PI * r * r / 2.0
        }
    };
    (below(b) - below(a)).max(0.0)
}

/// `F(top)` ∩ the rod of radius `rho` along `z` about `(x0, y0)`: the
/// PR's rule, its upper clamp at `top`.
fn rod_in_frustum(top: f64, rho: f64, (x0, y0): (f64, f64), n: u32) -> (f64, f64) {
    let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
    let (lo, hi) = (clamp(0.0), clamp(top));
    let rule = |n: u32| {
        let step = (hi - lo) / f64::from(n);
        (0..n)
            .map(|i| {
                let theta = lo + (f64::from(i) + 0.5) * step;
                let (s, c) = theta.sin_cos();
                let (y, w) = (y0 + rho * s, rho * c);
                disc_between(fr(y), x0 - w, x0 + w) * rho * c
            })
            .sum::<f64>()
            * step
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

/// The partner cone `P`: about the line along `z` through `(x0, y0)`,
/// radius `rho + k·z` over `z ∈ [−h, h]`.
const H: f64 = 1.5;
const K: f64 = 0.2;

/// `F(top)` ∩ `P`: across `F`'s axis by the midpoint rule in `y`, and
/// in each slice's disc by `x = r sin φ`, the chord's `z` extent met with
/// `P`'s, `z ≥ (q − ρ)/k`, `q` the distance from `P`'s axis.
fn cone_in_frustum(top: f64, rho: f64, (x0, y0): (f64, f64), n: u32) -> (f64, f64) {
    let rule = |n: u32| {
        let dy = top / f64::from(n);
        let dphi = PI / f64::from(n);
        let mut sum = 0.0;
        for i in 0..n {
            let y = (f64::from(i) + 0.5) * dy;
            let r = fr(y);
            for j in 0..n {
                let phi = -PI / 2.0 + (f64::from(j) + 0.5) * dphi;
                let (s, c) = phi.sin_cos();
                let (x, w) = (r * s, r * c);
                let q = (x - x0).hypot(y - y0);
                let low = (-w).max(-H).max((q - rho) / K);
                let high = w.min(H);
                sum += (high - low).max(0.0) * r * c;
            }
        }
        sum * dy * dphi
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

/// Every op of `F` and `other` in both orders, each outcome collected;
/// one panic at the end naming every op that failed.
fn every_op(
    label: &str,
    (f, f_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (o, o_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (vf, vo, vi): (f64, f64, f64),
    (pose, slack): (&Affine3<f64>, f64),
    top: f64,
    failures: &mut Vec<String>,
) {
    let tol = Tol::witness();
    let points: Vec<_> = solid_truth::grid(
        Point3::new(-1.3, -0.05, -1.6),
        Point3::new(1.3, top + 0.1, 1.6),
        7,
    )
    .into_iter()
    .map(|q| pose.transform_point(q))
    .collect();
    let depth = |op: Op, first: bool| {
        move |q: Point3<f64>| {
            let (a, b) = if first {
                (f_depth(q), o_depth(q))
            } else {
                (o_depth(q), f_depth(q))
            };
            match op {
                Op::Union => a.max(b),
                Op::Intersect => a.min(b),
                Op::Subtract => a.min(-b),
            }
        }
    };
    let runs: [(&str, Op, bool, f64); 6] = [
        ("F ∪ P", Op::Union, true, vf + vo - vi),
        ("P ∪ F", Op::Union, false, vf + vo - vi),
        ("F ∩ P", Op::Intersect, true, vi),
        ("P ∩ F", Op::Intersect, false, vi),
        ("F ∖ P", Op::Subtract, true, vf - vi),
        ("P ∖ F", Op::Subtract, false, vo - vi),
    ];
    for (op, truth, first, v) in runs {
        let (a, b) = if first { (f, o) } else { (o, f) };
        let what = format!("{label}, {op}");
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let got = match truth {
                Op::Union => topo::union(a, b, tol),
                Op::Intersect => topo::intersect(a, b, tol),
                Op::Subtract => topo::subtract(a, b, tol),
            };
            solid_truth::assert_is(
                &what,
                &got,
                Want::Body(v, 1e-9 * v.max(1.0) + slack),
                &depth(truth, first),
                &[],
                &points,
            )
        }));
        match outcome {
            Ok(got) => eprintln!("REVIEW OK {what}: {got} against {v}"),
            Err(e) => {
                let msg = e
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                    .unwrap_or_default();
                failures.push(format!("{what}: {msg}"));
            }
        }
    }
}

fn report(failures: &[String], runs: usize) {
    assert!(
        failures.is_empty(),
        "REVIEW {} of {runs} ops failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The PR's two rod poses through the apex: touch and node.
const RODS: [(&str, (f64, f64)); 2] = [("touch", (0.53, 1.4)), ("node", (1.0, 1.7))];

fn rods_through_the_apex_of(top: f64) {
    let mut failures = Vec::new();
    for (stance, (x0, y0)) in RODS {
        let rho = x0.hypot(y0 - APEX_Y);
        for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
            let (f, sf, vf) = frustum(top, &pose);
            let rod = posed(
                crate::common::cavity::rod(Point2::new(x0, y0), rho, -H, H),
                &pose,
                "the rod",
            );
            let sr = Solid::Revolved {
                y0: -H,
                y1: H,
                r0: rho,
                k: 0.0,
                window: None,
            }
            .posed(
                pose * Affine3::translation(Vec3::new(x0, y0, 0.0))
                    * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0),
            );
            let (vi, err) = rod_in_frustum(top, rho, (x0, y0), 20_000);
            let vr = PI * rho * rho * 2.0 * H;
            every_op(
                &format!("top {top}, rod ({stance}), {where_}"),
                (&f, &|q| sf.depth(q)),
                (&rod, &|q| sr.depth(q)),
                (vf, vr, vi),
                (&pose, 10.0 * err),
                top,
                &mut failures,
            );
        }
    }
    report(&failures, 24);
}

/// A rod through the virtual apex of a frustum whose top stands `0.1`
/// below the apex.
#[test]
pub(crate) fn review_12227_r1_a_rod_through_the_apex_a_tenth_past_the_top() {
    rods_through_the_apex_of(1.9);
}

/// A rod through the virtual apex of a frustum whose top stands `0.01`
/// below the apex.
#[test]
pub(crate) fn review_12227_r1_a_rod_through_the_apex_a_hundredth_past_the_top() {
    rods_through_the_apex_of(1.99);
}

/// A cone `P` about `z` through `F`'s virtual apex, `F` the PR's (top at
/// `y = 1`), at the PR's rod poses: the touch's tangent plane at the apex
/// tipped about `42.7°` off `F`'s axis, the node's about `73.6°`.
#[test]
pub(crate) fn review_12227_r1_a_cone_through_a_frustums_virtual_apex() {
    let top = 1.0;
    let mut failures = Vec::new();
    for (stance, (x0, y0)) in RODS {
        let rho = x0.hypot(y0 - APEX_Y);
        let tip = ((APEX_Y - y0) / rho / K.hypot(1.0)).acos().to_degrees();
        assert_eq!(
            tip > 90.0 - 0.5f64.atan().to_degrees(),
            stance == "node",
            "{stance}: {tip}"
        );
        for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
            let (f, sf, vf) = frustum(top, &pose);
            let (r_lo, r_hi) = (rho - K * H, rho + K * H);
            let place = pose
                * Affine3::translation(Vec3::new(x0, y0, 0.0))
                * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0);
            let cone = posed(
                revolved(&[(0.0, -H), (r_lo, -H), (r_hi, H), (0.0, H)]),
                &place,
                "the cone",
            );
            let sc = Solid::Revolved {
                y0: -H,
                y1: H,
                r0: r_lo,
                k: K,
                window: None,
            }
            .posed(place);
            let (vi, err) = cone_in_frustum(top, rho, (x0, y0), 1500);
            let vc = PI * 2.0 * H * (r_lo * r_lo + r_lo * r_hi + r_hi * r_hi) / 3.0;
            every_op(
                &format!("cone ({stance}), {where_}"),
                (&f, &|q| sf.depth(q)),
                (&cone, &|q| sc.depth(q)),
                (vf, vc, vi),
                (&pose, 10.0 * err + 1e-7),
                top,
                &mut failures,
            );
        }
    }
    report(&failures, 24);
}
