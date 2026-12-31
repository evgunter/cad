//! **A rod or a ball through a frustum's virtual apex builds every op.**
//! The frustum `F` is the cone of half-angle `atan ½` about `+y` with its
//! apex at `(0, 2, 0)`, from its base disc of radius `1` at `y = 0` to its
//! top disc of radius `½` at `y = 1`, so no face of it reaches the apex,
//! which stands `1` past its top. Its partner's surface runs through that
//! apex and cuts `F`'s side and top:
//!
//! - a rod along `z` whose wall passes through the apex, its axis off
//!   `F`'s: its tangent plane there is tipped off `F`'s axis by less than
//!   `F`'s aperture (the apex on the wall is a touch of the two surfaces)
//!   or by more (a node);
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
/// and radius `ρ = |(x0, y0 − 2)|`, and the turn of its tangent plane
/// there off `F`'s axis against `F`'s aperture's complement
/// (`90° − atan ½ ≈ 63.4°`): less, a touch of the surfaces at the apex;
/// more, a node.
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
            "{stance}: the wall's tangent plane at the apex is tipped {tip}° off F's axis"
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

// ---- review 12227c-r1 probes (not for merge) ----

/// The frustum `F` mirrored across `y = ½`: base of radius 1 at `y = 1`,
/// top of radius ½ at `y = 0`, its apex at `(0, −1, 0)`.
fn review_mirrored_frustum(pose: &Affine3<f64>) -> (AtRestBody<f64>, Solid) {
    let tol = Tol::witness();
    let meridian = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(0.5, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let mut body = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    (
        posed(body, pose, "the mirrored frustum"),
        Solid::Revolved {
            y0: 0.0,
            y1: 1.0,
            r0: 0.5,
            k: 0.5,
            window: None,
        }
        .posed(*pose),
    )
}

fn review_poses() -> [(&'static str, Affine3<f64>); 2] {
    [("on the axes", Affine3::identity()), ("turned", turned())]
}

/// The mirrored frustum against the mirrored rods through its apex
/// `(0, −1, 0)`: the same volumes as `F`'s by the mirror.
#[test]
fn review_a_rod_through_a_mirrored_frustums_virtual_apex_builds_every_op() {
    for (stance, (x0, y0)) in RODS {
        let rho = x0.hypot(y0 - APEX_Y);
        for (where_, pose) in review_poses() {
            let (f, sf) = review_mirrored_frustum(&pose);
            let ym = 1.0 - y0;
            let rod = posed(
                crate::common::cavity::rod(Point2::new(x0, ym), rho, -ROD_HALF, ROD_HALF),
                &pose,
                "the rod",
            );
            let sr = Solid::Revolved {
                y0: -ROD_HALF,
                y1: ROD_HALF,
                r0: rho,
                k: 0.0,
                window: None,
            }
            .posed(
                pose * Affine3::translation(Vec3::new(x0, ym, 0.0))
                    * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0),
            );
            let (vi, err) = rod_in_frustum(rho, (x0, y0), 20_000);
            let vf = PI * (1.0 + 0.5 + 0.25) / 3.0;
            let vr = PI * rho * rho * 2.0 * ROD_HALF;
            every_op_builds(
                &format!("REVIEW mirrored rod ({stance}), {where_}"),
                (&f, &|q| sf.depth(q)),
                (&rod, &|q| sr.depth(q)),
                (vf, vr, vi),
                (&pose, 10.0 * err),
            );
        }
    }
}

/// The mirrored frustum against the mirrored ball through its apex.
#[test]
fn review_a_ball_through_a_mirrored_frustums_virtual_apex_builds_every_op() {
    let tol = Tol::witness();
    let centre = Vec3::new(0.6, 1.5, 0.2);
    let radius = (Point3::origin() + centre - Point3::new(0.0, APEX_Y, 0.0)).norm();
    let mirrored = Vec3::new(centre.x, 1.0 - centre.y, centre.z);
    for (where_, pose) in review_poses() {
        let (f, sf) = review_mirrored_frustum(&pose);
        let ball = posed(ball_poled_z(radius, mirrored, tol), &pose, "the ball");
        let at = pose.transform_point(Point3::origin() + mirrored);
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
            &format!("REVIEW mirrored ball, {where_}"),
            (&f, &|q| sf.depth(q)),
            (&ball, &ball_depth),
            (vf, vb, vi),
            (&pose, 10.0 * err),
        );
    }
}

/// **Every op of `a` and `b`, both orders, against a grid truth**: each op
/// must build, pass tier 3 and agree with the depths on the grid; its
/// volume within `slack` of the grid's estimate of the intersection; and
/// the measured volumes must close inclusion–exclusion to `1e-7`.
fn review_every_op_consistent(
    label: &str,
    (a, da): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (b, db): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (va, vb): (f64, f64),
    (lo, hi): (Point3<f64>, Point3<f64>),
    slack: f64,
) -> Option<String> {
    let tol = Tol::witness();
    let vi = solid_truth::grid_volume(|q| da(q).min(db(q)), lo, hi, 110);
    let points = solid_truth::grid(lo, hi, 9);
    let mut report = Vec::new();
    let mut measured = std::collections::BTreeMap::new();
    let runs = [
        ("A ∪ B", topo::union(a, b, tol), 0u8, va + vb - vi),
        ("B ∪ A", topo::union(b, a, tol), 0, va + vb - vi),
        ("A ∩ B", topo::intersect(a, b, tol), 1, vi),
        ("B ∩ A", topo::intersect(b, a, tol), 1, vi),
        ("A ∖ B", topo::subtract(a, b, tol), 2, va - vi),
        ("B ∖ A", topo::subtract(b, a, tol), 3, vb - vi),
    ];
    for (op, got, kind, v) in runs {
        let truth = |q: Point3<f64>| match kind {
            0 => da(q).max(db(q)),
            1 => da(q).min(db(q)),
            2 => da(q).min(-db(q)),
            _ => db(q).min(-da(q)),
        };
        match &got {
            Err(e) => report.push(format!("{op}: REFUSED {e:?}")),
            Ok(topo::BooleanResult::Empty) => report.push(format!("{op}: EMPTY")),
            Ok(topo::BooleanResult::Body(bb)) => {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    solid_truth::assert_body_is(op, &bb.body, (v, slack), &truth, &[], &points)
                }));
                match r {
                    Ok(got_v) => {
                        measured.insert(op, got_v);
                        report.push(format!("{op}: built {got_v:.9} (grid {v:.6})"));
                    }
                    Err(e) => {
                        let msg = e
                            .downcast_ref::<String>()
                            .cloned()
                            .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                            .unwrap_or_default();
                        report.push(format!("{op}: WRONG {msg}"));
                    }
                }
            }
        }
    }
    let m = |k: &str| measured.get(k).copied();
    if let (Some(u), Some(i)) = (m("A ∪ B"), m("A ∩ B")) {
        let gap = u + i - va - vb;
        if gap.abs() > 1e-7 {
            report.push(format!("inclusion–exclusion off by {gap:e}"));
        }
    }
    if let (Some(d), Some(i)) = (m("A ∖ B"), m("A ∩ B")) {
        let gap = d + i - va;
        if gap.abs() > 1e-7 {
            report.push(format!("A ∖ B + A ∩ B − |A| off by {gap:e}"));
        }
    }
    let bad = report.iter().any(|r| {
        r.contains("REFUSED")
            || r.contains("WRONG")
            || r.contains("EMPTY")
            || r.contains(" off by ")
    });
    bad.then(|| format!("{label}:\n  {}", report.join("\n  ")))
}

/// A full cone of half-angle 30° from its apex at the origin along `+y`,
/// height 1.5, moved by `map`; its truth.
fn review_cone(map: Affine3<f64>, pose: &Affine3<f64>) -> (AtRestBody<f64>, Solid, f64) {
    let tol = Tol::witness();
    let k = (PI / 6.0).tan();
    let h = 1.5;
    let meridian = ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(k * h, h),
        Point2::new(0.0, h),
    ]);
    let body = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the cone revolves")
        .body
        .into_body();
    let body = topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, tol)).unwrap();
    (
        posed(body, pose, "the cone"),
        Solid::Revolved {
            y0: 0.0,
            y1: h,
            r0: 0.0,
            k,
            window: None,
        }
        .posed(*pose * map),
        PI * (k * h).powi(2) * h / 3.0,
    )
}

/// **A cone whose side runs through `F`'s virtual apex** (cone × cone,
/// `F` ruled, its apex on the partner): a full cone of half-angle 30°, its
/// apex at `(−0.3, 0.6, 0)` inside `F`, its axis turned 30° either way off
/// the line to `F`'s apex `(0, 2, 0)`, so that line is one of its rulings.
#[test]
fn review_a_cone_through_a_frustums_virtual_apex_builds_every_op() {
    let mut bad: Vec<String> = Vec::new();
    let apex_p = Vec3::new(-0.3, 0.6, 0.0);
    let v = Vec3::new(0.0, APEX_Y, 0.0) - apex_p;
    let phi_v = v.y.atan2(v.x);
    for side in [-1.0f64, 1.0] {
        let theta = phi_v + side * PI / 6.0 - PI / 2.0;
        let map = Affine3::translation(apex_p)
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), theta);
        let local = map.inverse().transform_point(Point3::new(0.0, APEX_Y, 0.0));
        let k = (PI / 6.0).tan();
        assert!(
            (local.x.hypot(local.z) - k * local.y).abs() < 1e-12 && local.y > 0.0 && local.y < 1.5,
            "F's apex on the cone's side: {local:?}"
        );
        for (where_, pose) in review_poses() {
            let (f, sf) = frustum(&pose);
            let (p, sp, vp) = review_cone(map, &pose);
            let vf = PI * (1.0 + 0.5 + 0.25) / 3.0;
            bad.extend(review_every_op_consistent(
                &format!("REVIEW cone (side {side}), {where_}"),
                (&f, &|q| sf.depth(q)),
                (&p, &|q| sp.depth(q)),
                (vf, vp),
                review_box(&pose, 1.05),
                5e-3,
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The box the grid truth is read over: `F`'s neighbourhood, moved by
/// `pose` as a box of its corners' hull.
fn review_box(pose: &Affine3<f64>, top: f64) -> (Point3<f64>, Point3<f64>) {
    let mut lo = Point3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let mut hi = Point3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for i in 0..8 {
        let q = Point3::new(
            if i & 1 == 0 { -1.05 } else { 1.05 },
            if i & 2 == 0 { -0.05 } else { top },
            if i & 4 == 0 { -1.05 } else { 1.05 },
        );
        let q = pose.transform_point(q);
        lo = Point3::new(lo.x.min(q.x), lo.y.min(q.y), lo.z.min(q.z));
        hi = Point3::new(hi.x.max(q.x), hi.y.max(q.y), hi.z.max(q.z));
    }
    (lo, hi)
}

/// `F` with a groove `r ≥ 0.6`, `y ∈ [0.5, 0.7]`, so two faces of its
/// side lie on one cone; with `to_apex` the upper face runs up to the
/// apex `(0, 2, 0)` (a full cone, its apex held by a face).
fn review_grooved(
    pose: &Affine3<f64>,
    to_apex: bool,
) -> (AtRestBody<f64>, Box<dyn Fn(Point3<f64>) -> f64>, f64) {
    let tol = Tol::witness();
    let mut pts = vec![
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.75, 0.5),
        Point2::new(0.6, 0.5),
        Point2::new(0.6, 0.7),
        Point2::new(0.65, 0.7),
    ];
    if to_apex {
        pts.push(Point2::new(0.0, APEX_Y));
    } else {
        pts.push(Point2::new(0.5, 1.0));
        pts.push(Point2::new(0.0, 1.0));
    }
    let meridian = ProfileLoop::polygon(pts);
    let mut body = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the grooved meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    let y1 = if to_apex { APEX_Y } else { 1.0 };
    let cone = Solid::Revolved {
        y0: 0.0,
        y1,
        r0: 1.0,
        k: -0.5,
        window: None,
    }
    .posed(*pose);
    let inv = pose.inverse();
    let depth = move |q: Point3<f64>| {
        let l = inv.transform_point(q);
        let rho = l.x.hypot(l.z);
        let groove = (rho - 0.6).min(l.y - 0.5).min(0.7 - l.y);
        cone.depth(q).min(-groove)
    };
    // |cone part| − |groove|, the groove `∫ π(r(y)² − 0.36) dy` over
    // `[0.5, 0.7]`, `r = (2 − y)/2`.
    let whole = if to_apex {
        PI * 2.0 / 3.0
    } else {
        PI * (1.0 + 0.5 + 0.25) / 3.0
    };
    let cube = |y: f64| -(2.0 - y).powi(3) / 12.0 - 0.36 * y;
    let groove = PI * (cube(0.7) - cube(0.5));
    (
        posed(body, pose, "the grooved cone"),
        Box::new(depth),
        whole - groove,
    )
}

/// **The rods through the apex against `F` grooved** (two faces of one
/// cone, both clear of the apex) and against the grooved full cone (one
/// face holds the apex, one far).
#[test]
fn review_a_rod_through_a_grooved_cones_apex_builds_every_op() {
    let mut bad: Vec<String> = Vec::new();
    for to_apex in [false, true] {
        for (stance, (x0, y0)) in RODS {
            let rho = x0.hypot(y0 - APEX_Y);
            for (where_, pose) in review_poses() {
                let (g, gd, vg) = review_grooved(&pose, to_apex);
                let rod = posed(
                    crate::common::cavity::rod(Point2::new(x0, y0), rho, -ROD_HALF, ROD_HALF),
                    &pose,
                    "the rod",
                );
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
                let vr = PI * rho * rho * 2.0 * ROD_HALF;
                let (lo, hi) = review_box(&pose, if to_apex { APEX_Y + 0.05 } else { 1.05 });
                bad.extend(review_every_op_consistent(
                    &format!("REVIEW grooved (to apex {to_apex}) rod ({stance}), {where_}"),
                    (&g, &*gd),
                    (&rod, &|q| sr.depth(q)),
                    (vg, vr),
                    (lo, hi),
                    1e-2,
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **Two frusta on one double cone, either side of its apex** `(0, 2, 0)`
/// (one body of two lumps: `F`, and its mirror on the far nappe over
/// `y ∈ [3, 4]`), against a rod whose wall runs through the apex with its
/// tangent plane there through the axis (a node of the surfaces), meeting
/// both lumps. No face reaches the apex.
#[test]
fn review_a_rod_through_the_apex_between_two_frusta_builds_every_op() {
    let tol = Tol::witness();
    let mut bad: Vec<String> = Vec::new();
    for (where_, pose) in review_poses() {
        let lower = ProfileLoop::polygon([
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(0.5, 1.0),
            Point2::new(0.0, 1.0),
        ]);
        let upper = ProfileLoop::polygon([
            Point2::new(0.0, 3.0),
            Point2::new(0.5, 3.0),
            Point2::new(1.0, 4.0),
            Point2::new(0.0, 4.0),
        ]);
        let one = |m: ProfileLoop<f64>| {
            let mut b = revolve(&validated(vec![m]), axis_y(), Revolution::Full, tol)
                .expect("the meridian revolves")
                .body
                .into_body();
            b.merge_coplanar_faces(tol).unwrap();
            posed(b, &pose, "a frustum")
        };
        let (l, u) = (one(lower), one(upper));
        let g = match topo::union(&l, &u, tol) {
            Ok(topo::BooleanResult::Body(bb)) => bb.body,
            other => panic!("REVIEW the two frusta's union: {other:?}"),
        };
        let truth = Solid::Lumps(vec![
            Solid::Revolved {
                y0: 0.0,
                y1: 1.0,
                r0: 1.0,
                k: -0.5,
                window: None,
            },
            Solid::Revolved {
                y0: 3.0,
                y1: 4.0,
                r0: 0.5,
                k: 0.5,
                window: None,
            },
        ])
        .posed(pose);
        let (x0, y0, rho) = (2.0, APEX_Y, 2.0);
        let rod = posed(
            crate::common::cavity::rod(Point2::new(x0, y0), rho, -ROD_HALF, ROD_HALF),
            &pose,
            "the rod",
        );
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
        let vg = 2.0 * PI * (1.0 + 0.5 + 0.25) / 3.0;
        let vr = PI * rho * rho * 2.0 * ROD_HALF;
        let mut lo = Point3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut hi = Point3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for i in 0..8 {
            let q = pose.transform_point(Point3::new(
                if i & 1 == 0 { -1.05 } else { 1.05 },
                if i & 2 == 0 { -0.05 } else { 4.05 },
                if i & 4 == 0 { -1.05 } else { 1.05 },
            ));
            lo = Point3::new(lo.x.min(q.x), lo.y.min(q.y), lo.z.min(q.z));
            hi = Point3::new(hi.x.max(q.x), hi.y.max(q.y), hi.z.max(q.z));
        }
        bad.extend(review_every_op_consistent(
            &format!("REVIEW two frusta, rod (node), {where_}"),
            (&g, &|q| truth.depth(q)),
            (&rod, &|q| sr.depth(q)),
            (vg, vr),
            (lo, hi),
            1e-2,
        ));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[cfg(test)]
mod review_12227c {
    fn set(k: u32) {
        geom_brep::REVIEW_MUTANT.store(k, core::sync::atomic::Ordering::Relaxed);
    }
    macro_rules! m {
        ($name:ident, $k:literal, $row:ident) => {
            #[test]
            fn $name() {
                set($k);
                super::$row();
            }
        };
    }
    m!(
        m0_fr,
        0,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m0_fb,
        0,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m1_fr,
        1,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m2_fb,
        2,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m2_mb,
        2,
        review_a_ball_through_a_mirrored_frustums_virtual_apex_builds_every_op
    );
    m!(
        m3_fb,
        3,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m4_fb,
        4,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m4_fr,
        4,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m5_fb,
        5,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m5_fr,
        5,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m6_fr,
        6,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m6_fb,
        6,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m7_fr,
        7,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m7_fb,
        7,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m10_fr,
        10,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m10_fb,
        10,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m10_mr,
        10,
        review_a_rod_through_a_mirrored_frustums_virtual_apex_builds_every_op
    );
    m!(
        m10_mb,
        10,
        review_a_ball_through_a_mirrored_frustums_virtual_apex_builds_every_op
    );
    m!(
        m10_kc,
        10,
        review_a_cone_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m11_mr,
        11,
        review_a_rod_through_a_mirrored_frustums_virtual_apex_builds_every_op
    );
    m!(
        m11_mb,
        11,
        review_a_ball_through_a_mirrored_frustums_virtual_apex_builds_every_op
    );
    m!(
        m12_fr,
        12,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m12_fb,
        12,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m12_kc,
        12,
        review_a_cone_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m14_fr,
        14,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m14_fb,
        14,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m15_fr,
        15,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m15_fb,
        15,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m16_fb,
        16,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m19_fb,
        19,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m20_fr,
        20,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m20_fb,
        20,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m20_kc,
        20,
        review_a_cone_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m22_fr,
        22,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m11_fr,
        11,
        a_rod_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m11_fb,
        11,
        a_ball_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m11_kc,
        11,
        review_a_cone_through_a_frustums_virtual_apex_builds_every_op
    );
    m!(
        m12_mr,
        12,
        review_a_rod_through_a_mirrored_frustums_virtual_apex_builds_every_op
    );
    m!(
        m12_mb,
        12,
        review_a_ball_through_a_mirrored_frustums_virtual_apex_builds_every_op
    );
}
