//! Review probes for PR 12227 (reviewer d, round 1). Not for merge.
//!
//! - a cone partner whose side runs through a frustum's virtual apex, as a
//!   touch and as a node there, on the axes and turned, every op in both
//!   orders;
//! - a cone with a groove cut in its side, so one carrier holds a face
//!   that reaches the apex and a frustum face far from it (and the
//!   groove's floor is a frustum whose virtual apex lies inside the
//!   solid): against a rod whose wall runs through the apex (a node), and
//!   a ball whose sphere runs through the groove floor's virtual apex.
//!
//! Each oracle is closed form or numerical quadrature over the operands'
//! defining inequalities; none reads kernel code.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::solid_truth::{self, Op, Solid, Want};
use crate::revolve_common::{axis_y, validated};
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _};
use sweep::test_support::lens::ball_in_revolved;
use sweep::test_support::{ball_poled_z, finished};
use sweep::{Revolution, revolve};
use topo::AtRestBody;

const APEX_Y: f64 = 2.0;
fn frustum_radius(y: f64) -> f64 {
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

fn revolved(points: &[(f64, f64)]) -> topo::Body<f64> {
    let tol = Tol::witness();
    let meridian = ProfileLoop::polygon(points.iter().map(|&(r, y)| Point2::new(r, y)));
    let mut body = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    body
}

fn frustum(pose: &Affine3<f64>) -> (AtRestBody<f64>, Solid) {
    let body = revolved(&[
        (0.0, 0.0),
        (frustum_radius(0.0), 0.0),
        (frustum_radius(1.0), 1.0),
        (0.0, 1.0),
    ]);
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

/// The grooved cone's meridian: the cone of `F`'s carrier from its base
/// at `y = 0` to its apex at `y = 2`, a groove `0.1` deep cut into its
/// side over `y ∈ [0.9, 1.1]`.
const GROOVED: [(f64, f64); 7] = [
    (0.0, 0.0),
    (1.0, 0.0),
    (0.55, 0.9),
    (0.45, 0.9),
    (0.35, 1.1),
    (0.45, 1.1),
    (0.0, 2.0),
];

fn grooved_radius(y: f64) -> f64 {
    if (0.9..1.1).contains(&y) {
        frustum_radius(y) - 0.1
    } else {
        frustum_radius(y)
    }
}

/// Signed distance in the meridian half-plane to the profile's edges but
/// the axis's, positive inside: the distance to a solid of revolution.
fn meridian_depth(poly: &[(f64, f64)], p: Point3<f64>) -> f64 {
    let (r, y) = (p.x.hypot(p.z), p.y);
    let n = poly.len();
    let mut best = f64::INFINITY;
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.1 > y) != (b.1 > y) {
            let x = a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0);
            if r < x {
                inside = !inside;
            }
        }
        if a.0 == 0.0 && b.0 == 0.0 {
            continue;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((r - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        best = best.min((r - a.0 - t * dx).hypot(y - a.1 - t * dy));
    }
    if inside { best } else { -best }
}

fn every_op_builds(
    label: &str,
    (f, f_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (o, o_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (vf, vo, vi): (f64, f64, f64),
    (pose, slack, top): (&Affine3<f64>, f64, f64),
) {
    let tol = Tol::witness();
    let points: Vec<_> = solid_truth::grid(
        Point3::new(-1.1, -0.05, -1.1),
        Point3::new(1.1, top, 1.1),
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
    let mut failed = Vec::new();
    for (op, got, truth, first, v) in runs {
        let label = format!("{label}, {op}");
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            solid_truth::assert_is(
                &label,
                &got,
                Want::Body(v, 1e-9 * v.max(1.0) + slack),
                &depth(truth, first),
                &[],
                &points,
            );
        }));
        match caught {
            Ok(()) => eprintln!("REVIEW-PROBE ok: {label}"),
            Err(e) => {
                let msg = e
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                    .unwrap_or_default();
                eprintln!("REVIEW-PROBE red: {label}: {msg}");
                failed.push(label);
            }
        }
    }
    assert!(failed.is_empty(), "{label}: red on {failed:?}");
}

/// The partner cones: apex `(x, y, −1.6)`, axis `+z`, length `3.2`, the
/// half-angle such that its side holds `F`'s virtual apex `(0, 2, 0)`.
/// Its tangent plane there has its normal `34°` off `F`'s axis (touch,
/// less than `63.4°`) or `67°` (node).
const CONES: [(&str, (f64, f64)); 2] = [("touch", (0.3, 1.2)), ("node", (0.8, 1.6))];
const CONE_Z: f64 = -1.6;
const CONE_LEN: f64 = 3.2;

/// `|F ∩ P|` by the midpoint rule over `y ∈ [0, 1]` and `x = r sin φ`:
/// at `(x, y)` `F`'s chord is `|z| ≤ r cos φ` and `P`'s the heights past
/// `z₀ + ρ/t`, `ρ` the distance from its axis. At `n` and `2n` panels.
fn cone_in_frustum((ax, ay): (f64, f64), t: f64, n: u32) -> (f64, f64) {
    let rule = |n: u32| {
        let h = 1.0 / f64::from(n);
        let hp = PI / f64::from(n);
        let mut sum = 0.0;
        for i in 0..n {
            let y = (f64::from(i) + 0.5) * h;
            let r = frustum_radius(y);
            for j in 0..n {
                let phi = -PI / 2.0 + (f64::from(j) + 0.5) * hp;
                let (sp, cp) = phi.sin_cos();
                let (x, s) = (r * sp, r * cp);
                let rho = (x - ax).hypot(y - ay);
                let low = (CONE_Z + rho / t).max(-s);
                let high = s.min(CONE_Z + CONE_LEN);
                sum += (high - low).max(0.0) * r * cp;
            }
        }
        sum * h * hp
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

#[test]
fn a_cone_through_a_frustums_virtual_apex_builds_every_op() {
    let mut red = Vec::new();
    for (stance, (ax, ay)) in CONES {
        let t = ax.hypot(ay - APEX_Y) / (0.0 - CONE_Z);
        let big_r = t * CONE_LEN;
        let (vi, err) = cone_in_frustum((ax, ay), t, 1500);
        eprintln!("REVIEW-PROBE oracle {stance}: |F ∩ P| = {vi} ± {err}");
        for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
            let (f, sf) = frustum(&pose);
            let local = pose
                * Affine3::translation(Vec3::new(ax, ay, CONE_Z))
                * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0);
            let cone = posed(
                revolved(&[(0.0, 0.0), (big_r, CONE_LEN), (0.0, CONE_LEN)]),
                &local,
                "the cone",
            );
            let sc = Solid::Revolved {
                y0: 0.0,
                y1: CONE_LEN,
                r0: 0.0,
                k: t,
                window: None,
            }
            .posed(local);
            let vf = PI * (1.0 + 0.5 + 0.25) / 3.0;
            let vc = PI * big_r * big_r * CONE_LEN / 3.0;
            let label = format!("the cone ({stance}), {where_}");
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                every_op_builds(
                    &label,
                    (&f, &|q| sf.depth(q)),
                    (&cone, &|q| sc.depth(q)),
                    (vf, vc, vi),
                    (&pose, 10.0 * err + 1e-7, 1.1),
                );
            }));
            if r.is_err() {
                red.push(label);
            }
        }
    }
    assert!(red.is_empty(), "red: {red:?}");
}

/// `|G ∩ rod|`, the rod along `z` of radius `ρ` about `(x0, y0)`: the
/// midpoint rule in the rod's angle, split at the groove's heights.
fn rod_in_grooved(rho: f64, (x0, y0): (f64, f64), n: u32) -> (f64, f64) {
    let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
    let disc_between = |r: f64, a: f64, b: f64| {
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
    };
    let rule = |n: u32| {
        let mut total = 0.0;
        for (y_lo, y_hi) in [(0.0, 0.9), (0.9, 1.1), (1.1, 2.0)] {
            let (lo, hi) = (clamp(y_lo), clamp(y_hi));
            let step = (hi - lo) / f64::from(n);
            total += (0..n)
                .map(|i| {
                    let theta = lo + (f64::from(i) + 0.5) * step;
                    let (s, c) = theta.sin_cos();
                    let (y, w) = (y0 + rho * s, rho * c);
                    disc_between(grooved_radius(y), x0 - w, x0 + w) * rho * c
                })
                .sum::<f64>()
                * step;
        }
        total
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

fn grooved_volume() -> f64 {
    2.0 * PI / 3.0 - 0.018 * PI
}

#[test]
fn a_rod_through_a_grooved_cones_apex_builds_every_op() {
    let mut red = Vec::new();
    let (x0, y0): (f64, f64) = (1.0, 1.7);
    let rho = x0.hypot(y0 - APEX_Y);
    let (vi, err) = rod_in_grooved(rho, (x0, y0), 20_000);
    eprintln!("REVIEW-PROBE oracle grooved rod: {vi} ± {err}");
    for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
        let g = posed(revolved(&GROOVED), &pose, "the grooved cone");
        let inv = pose.inverse();
        let g_depth = move |q: Point3<f64>| meridian_depth(&GROOVED, inv.transform_point(q));
        let rod = posed(
            crate::common::cavity::rod(Point2::new(x0, y0), rho, -1.5, 1.5),
            &pose,
            "the rod",
        );
        let sr = Solid::Revolved {
            y0: -1.5,
            y1: 1.5,
            r0: rho,
            k: 0.0,
            window: None,
        }
        .posed(
            pose * Affine3::translation(Vec3::new(x0, y0, 0.0))
                * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0),
        );
        let label = format!("grooved × rod (node at its apex), {where_}");
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            every_op_builds(
                &label,
                (&g, &g_depth),
                (&rod, &|q| sr.depth(q)),
                (grooved_volume(), PI * rho * rho * 3.0, vi),
                (&pose, 10.0 * err + 1e-7, 2.1),
            );
        }));
        if r.is_err() {
            red.push(label);
        }
    }
    assert!(red.is_empty(), "red: {red:?}");
}

#[test]
fn a_ball_through_a_grooves_virtual_apex_builds_every_op() {
    let tol = Tol::witness();
    let mut red = Vec::new();
    let centre = Vec3::new(0.6, 1.5, 0.2);
    let radius = (Point3::origin() + centre - Point3::new(0.0, 1.8, 0.0)).norm();
    let annulus = |z: f64| (0.0..=2.0).contains(&z).then(|| (0.0, grooved_radius(z)));
    let (vi, err) = ball_in_revolved(
        radius,
        (centre.x.hypot(centre.z), centre.y),
        (annulus, &[0.0, 0.9, 1.1, 2.0]),
        20_000,
    );
    eprintln!("REVIEW-PROBE oracle grooved ball: {vi} ± {err}");
    for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
        let g = posed(revolved(&GROOVED), &pose, "the grooved cone");
        let inv = pose.inverse();
        let g_depth = move |q: Point3<f64>| meridian_depth(&GROOVED, inv.transform_point(q));
        let ball = posed(ball_poled_z(radius, centre, tol), &pose, "the ball");
        let at = pose.transform_point(Point3::origin() + centre);
        let ball_depth = move |q: Point3<f64>| radius - (q - at).norm();
        let label = format!("grooved × ball (through the groove's virtual apex), {where_}");
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            every_op_builds(
                &label,
                (&g, &g_depth),
                (&ball, &ball_depth),
                (grooved_volume(), 4.0 * PI * radius.powi(3) / 3.0, vi),
                (&pose, 10.0 * err + 1e-7, 2.1),
            );
        }));
        if r.is_err() {
            red.push(label);
        }
    }
    assert!(red.is_empty(), "red: {red:?}");
}

/// `F` cut off `δ` short of its apex: from its base at `y = 0` to its top
/// disc of radius `δ/2` at `y = 2 − δ`.
fn near_frustum(delta: f64, pose: &Affine3<f64>) -> (AtRestBody<f64>, Solid) {
    let top = APEX_Y - delta;
    let body = revolved(&[
        (0.0, 0.0),
        (frustum_radius(0.0), 0.0),
        (frustum_radius(top), top),
        (0.0, top),
    ]);
    (
        posed(body, pose, "the near frustum"),
        Solid::Revolved {
            y0: 0.0,
            y1: top,
            r0: frustum_radius(0.0),
            k: -0.5,
            window: None,
        }
        .posed(*pose),
    )
}

/// `|F_δ ∩ rod|`, as [`rod_in_grooved`] on `F`'s radius up to `2 − δ`.
fn rod_in_near(rho: f64, (x0, y0): (f64, f64), top: f64, n: u32) -> (f64, f64) {
    let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
    let disc_between = |r: f64, a: f64, b: f64| {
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
    };
    let rule = |n: u32| {
        let (lo, hi) = (clamp(0.0), clamp(top));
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

/// **A rod through the apex of a frustum cut off `δ` short of it**: the
/// PR's two rod poses (a touch and a node of the surfaces at the apex)
/// against `F_δ`, `δ = 10⁻³` and `10⁻⁶`, on the axes and turned.
#[test]
fn a_rod_through_a_nearly_whole_cones_apex_builds_every_op() {
    let mut red = Vec::new();
    for delta in [1e-3, 1e-6] {
        let top = APEX_Y - delta;
        for (stance, (x0, y0)) in [("touch", (0.53, 1.4)), ("node", (1.0, 1.7))] {
            let rho = f64::hypot(x0, y0 - APEX_Y);
            let (vi, err) = rod_in_near(rho, (x0, y0), top, 20_000);
            let (r0, r1) = (frustum_radius(0.0), frustum_radius(top));
            let vf = PI * top * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0;
            for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
                let (f, sf) = near_frustum(delta, &pose);
                let rod = posed(
                    crate::common::cavity::rod(Point2::new(x0, y0), rho, -1.5, 1.5),
                    &pose,
                    "the rod",
                );
                let sr = Solid::Revolved {
                    y0: -1.5,
                    y1: 1.5,
                    r0: rho,
                    k: 0.0,
                    window: None,
                }
                .posed(
                    pose * Affine3::translation(Vec3::new(x0, y0, 0.0))
                        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0),
                );
                let label = format!("F short by {delta:e} × rod ({stance}), {where_}");
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    every_op_builds(
                        &label,
                        (&f, &|q| sf.depth(q)),
                        (&rod, &|q| sr.depth(q)),
                        (vf, PI * rho * rho * 3.0, vi),
                        (&pose, 10.0 * err + 1e-7, 2.1),
                    );
                }));
                if r.is_err() {
                    red.push(label);
                }
            }
        }
    }
    assert!(red.is_empty(), "red: {red:?}");
}
