//! **A rod or a ball through a frustum's virtual apex builds every op.**
//! The frustum `F` is the cone of half-angle `atan ½` about `+y` with its
//! apex at `(0, 2, 0)`, from its base disc of radius `1` at `y = 0` to its
//! top disc of radius `½` at `y = 1`, so no face of it reaches the apex,
//! which stands `1` past its top. Its partner's surface runs through that
//! apex and cuts `F`'s side and top:
//!
//! - a rod along `z` whose wall passes through the apex, its axis off
//!   `F`'s: its normal there stands off `F`'s axis by less than the
//!   complement of `F`'s half-angle (its tangent plane holds no ruling of
//!   `F`'s: the apex on the wall is a touch of the two surfaces) or by
//!   more (the plane holds two: a node);
//! - a ball whose sphere passes through the apex, its centre off `F`'s
//!   axis.
//!
//! Every pose is read on the axes and turned obliquely (both bodies
//! turned `0.7` about `(1, −2, 0.5)` and moved by `(0.3, −0.2, 0.1)`), in
//! both member orders.
//!
//! The pair of `F`'s side and the partner's curved face is a cone pair,
//! read over the region the pair's faces can share (C3): its window along
//! the cone's axis stands about `1` clear of the apex, so the apex's form
//! is not read there and no arc of the section is listed at it
//! (`geom_brep::pair_section::ConeStance::Clear`). Read over the
//! operation's region, which holds the apex, the pair decided the apex's
//! form: a node or a touch at a point no face reaches.
//!
//! The oracle reads no kernel code. Each op's volume is the closed forms'
//! with the intersection integrated slice by slice across `F`'s axis:
//! against the rod, a disc cut by a strip in closed form, read at the
//! rod's heights `y0 + ρ·sin θ` by the midpoint rule at `n` and `2n`
//! panels; against the ball, `sweep::test_support::lens::ball_in_revolved`.
//! Each body is held to tier 3 and to `point_in_solid` on a grid against
//! the solids' own depths (`solid_truth`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::solid_truth::{self, Op, Solid, Want};
use crate::revolve_common::{axis_y, validated};
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::lens::ball_in_revolved;
use sweep::test_support::{ball_poled_z, finished};
use sweep::{Revolution, revolve};
use topo::AtRestBody;

/// `F`'s apex height and its radius at height `y`.
const APEX_Y: f64 = 2.0;
fn frustum_radius(y: f64) -> f64 {
    (APEX_Y - y) / 2.0
}

/// The rod's length along `z`, either way from `z = 0`: past `F`'s
/// reach, so its caps stand clear of `F`.
const ROD_HALF: f64 = 1.5;

/// The oblique pose every row is also read in.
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

/// `F` moved by `pose`, with its truth.
fn frustum(pose: &Affine3<f64>) -> (AtRestBody<f64>, Solid) {
    let tol = Tol::witness();
    let meridian = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(frustum_radius(0.0), 0.0),
        Point2::new(frustum_radius(1.0), 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let mut body = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    (
        posed(body, pose, "the frustum"),
        Solid::Revolved {
            y0: 0.0,
            y1: 1.0,
            r0: frustum_radius(0.0),
            k: -0.5,
            window: None,
        }
        .posed(*pose),
    )
}

/// The area of the disc of radius `r` about the origin between the lines
/// `x = a` and `x = b`, `a ≤ b`.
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

/// **`F` ∩ the rod of radius `rho` along `z` about `(x0, y0)`**, sliced
/// across `F`'s axis: at height `y = y0 + ρ·sin θ` the rod's slice is the
/// strip `|x − x0| ≤ ρ·cos θ`, `F`'s the disc of `frustum_radius(y)`. The
/// midpoint rule in `θ` at `2n` panels, and its difference from the rule
/// at `n`, which estimates its error.
fn rod_in_frustum(rho: f64, (x0, y0): (f64, f64), n: u32) -> (f64, f64) {
    let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
    let (lo, hi) = (clamp(0.0), clamp(1.0));
    let rule = |n: u32| {
        let step = (hi - lo) / f64::from(n);
        (0..n)
            .map(|i| {
                let theta = lo + (f64::from(i) + 0.5) * step;
                let (s, c) = theta.sin_cos();
                let (y, w) = (y0 + rho * s, rho * c);
                disc_between(frustum_radius(y), x0 - w, x0 + w) * rho * c
            })
            .sum::<f64>()
            * step
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

/// **Every op of `F` and `other` in both member orders builds its closed
/// form**: union, intersection and both differences, against the volumes
/// `(|F|, |other|, |F ∩ other|)`, within `slack` (the integral's error
/// estimate, ten times over) and `1e-9` relative, tier 3, and
/// `point_in_solid` on a grid through `pose` against the depths.
fn every_op_builds(
    label: &str,
    (f, f_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (o, o_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (vf, vo, vi): (f64, f64, f64),
    (pose, slack): (&Affine3<f64>, f64),
) {
    let tol = Tol::witness();
    let points: Vec<_> = solid_truth::grid(
        Point3::new(-1.1, -0.05, -1.1),
        Point3::new(1.1, 1.1, 1.1),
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
    let runs = [
        (
            "F ∪ P",
            topo::union(f, o, tol),
            Op::Union,
            true,
            vf + vo - vi,
        ),
        (
            "P ∪ F",
            topo::union(o, f, tol),
            Op::Union,
            false,
            vf + vo - vi,
        ),
        ("F ∩ P", topo::intersect(f, o, tol), Op::Intersect, true, vi),
        (
            "P ∩ F",
            topo::intersect(o, f, tol),
            Op::Intersect,
            false,
            vi,
        ),
        (
            "F ∖ P",
            topo::subtract(f, o, tol),
            Op::Subtract,
            true,
            vf - vi,
        ),
        (
            "P ∖ F",
            topo::subtract(o, f, tol),
            Op::Subtract,
            false,
            vo - vi,
        ),
    ];
    for (op, got, truth, first, v) in runs {
        solid_truth::assert_is(
            &format!("{label}, {op}"),
            &got,
            Want::Body(v, 1e-9 * v.max(1.0) + slack),
            &depth(truth, first),
            &[],
            &points,
        );
    }
}

/// The rods: each wall through the apex `(0, 2, 0)`, its centre `(x0, y0)`
/// and radius `ρ = |(x0, y0 − 2)|`, and the angle of its normal there off
/// `F`'s axis against the complement of `F`'s half-angle
/// (`90° − atan ½ ≈ 63.4°`): less (`41.5°`), a touch of the surfaces at
/// the apex; more (`73.3°`), a node.
const RODS: [(&str, (f64, f64)); 2] = [("touch", (0.53, 1.4)), ("node", (1.0, 1.7))];

/// **A rod whose wall runs through `F`'s virtual apex builds every op**
/// (module docs), its tangent plane there a touch's or a node's, on the
/// axes and turned, in both member orders.
#[test]
fn a_rod_through_a_frustums_virtual_apex_builds_every_op() {
    for (stance, (x0, y0)) in RODS {
        let rho = x0.hypot(y0 - APEX_Y);
        let tip = (x0 / (APEX_Y - y0)).atan().to_degrees();
        assert_eq!(
            tip > 90.0 - 0.5f64.atan().to_degrees(),
            stance == "node",
            "{stance}: the wall's normal at the apex stands {tip}° off F's axis"
        );
        for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
            let (f, sf) = frustum(&pose);
            let rod = posed(
                crate::common::cavity::rod(Point2::new(x0, y0), rho, -ROD_HALF, ROD_HALF),
                &pose,
                "the rod",
            );
            // The rod's truth: a wall about `y` of radius `ρ`, turned onto
            // `z` and moved to its centre.
            let sr = Solid::Revolved {
                y0: -ROD_HALF,
                y1: ROD_HALF,
                r0: rho,
                k: 0.0,
                window: None,
            }
            .posed(
                pose * Affine3::translation(Vec3::new(x0, y0, 0.0))
                    * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0),
            );
            let (vi, err) = rod_in_frustum(rho, (x0, y0), 20_000);
            let vf = PI * (1.0 + 0.5 + 0.25) / 3.0;
            let vr = PI * rho * rho * 2.0 * ROD_HALF;
            every_op_builds(
                &format!("the rod ({stance}), {where_}"),
                (&f, &|q| sf.depth(q)),
                (&rod, &|q| sr.depth(q)),
                (vf, vr, vi),
                (&pose, 10.0 * err),
            );
        }
    }
}

/// **A ball whose sphere runs through `F`'s virtual apex builds every
/// op** (module docs): the ball about `(0.6, 1.5, 0.2)` of radius its
/// distance from the apex, on the axes and turned, in both member orders.
#[test]
fn a_ball_through_a_frustums_virtual_apex_builds_every_op() {
    let tol = Tol::witness();
    let centre = Vec3::new(0.6, 1.5, 0.2);
    let radius = (Point3::origin() + centre - Point3::new(0.0, APEX_Y, 0.0)).norm();
    for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
        let (f, sf) = frustum(&pose);
        let ball = posed(ball_poled_z(radius, centre, tol), &pose, "the ball");
        let at = pose.transform_point(Point3::origin() + centre);
        let ball_depth = move |q: Point3<f64>| radius - (q - at).norm();
        let annulus = |z: f64| (0.0..=1.0).contains(&z).then(|| (0.0, frustum_radius(z)));
        let (vi, err) = ball_in_revolved(
            radius,
            (centre.x.hypot(centre.z), centre.y),
            (annulus, &[0.0, 1.0]),
            20_000,
        );
        let vf = PI * (1.0 + 0.5 + 0.25) / 3.0;
        let vb = 4.0 * PI * radius.powi(3) / 3.0;
        every_op_builds(
            &format!("the ball, {where_}"),
            (&f, &|q| sf.depth(q)),
            (&ball, &ball_depth),
            (vf, vb, vi),
            (&pose, 10.0 * err),
        );
    }
}
