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

// ---- reviewer probes (never merged) ----
#[allow(non_snake_case, dead_code)]
mod rv {
    use super::*;
    use topo::BooleanResult;

    fn eps(e: f64) {
        geom_core::Tolerance::init_document_eps(e).expect("the probe's eps");
    }

    fn body_of(meridian: Vec<Point2<f64>>) -> topo::Body<f64> {
        let tol = Tol::witness();
        let mut body = revolve(
            &validated(vec![ProfileLoop::polygon(meridian)]),
            axis_y(),
            Revolution::Full,
            tol,
        )
        .expect("the meridian revolves")
        .body
        .into_body();
        body.merge_coplanar_faces(tol).unwrap();
        body
    }

    fn message(p: Box<dyn std::any::Any + Send>) -> String {
        if let Some(s) = p.downcast_ref::<String>() {
            return s.clone();
        }
        if let Some(s) = p.downcast_ref::<&str>() {
            return (*s).to_owned();
        }
        "a panic".to_owned()
    }

    fn short(s: String) -> String {
        s.chars().take(600).collect()
    }

    struct Case<'a> {
        label: String,
        f: &'a AtRestBody<f64>,
        sf: &'a Solid,
        o: &'a AtRestBody<f64>,
        so: &'a Solid,
        vf: f64,
        vo: f64,
        vi: Option<(f64, f64)>,
        lo: Point3<f64>,
        hi: Point3<f64>,
        pose: Affine3<f64>,
    }

    fn run(c: &Case<'_>) -> Vec<String> {
        let tol = Tol::witness();
        let pose = c.pose;
        let (vi, slack) = match c.vi {
            Some(v) => v,
            None => (
                solid_truth::grid_volume(
                    |q| {
                        let w = pose.transform_point(q);
                        c.sf.depth(w).min(c.so.depth(w))
                    },
                    c.lo,
                    c.hi,
                    64,
                ),
                0.05,
            ),
        };
        let points: Vec<Point3<f64>> = solid_truth::grid(
            Point3::new(c.lo.x - 0.1, c.lo.y - 0.05, c.lo.z - 0.1),
            Point3::new(c.hi.x + 0.1, c.hi.y + 0.1, c.hi.z + 0.1),
            7,
        )
        .into_iter()
        .map(|q| pose.transform_point(q))
        .collect();
        let ops: [(&str, Op, bool, f64); 6] = [
            ("F ∪ P", Op::Union, true, c.vf + c.vo - vi),
            ("P ∪ F", Op::Union, false, c.vf + c.vo - vi),
            ("F ∩ P", Op::Intersect, true, vi),
            ("P ∩ F", Op::Intersect, false, vi),
            ("F ∖ P", Op::Subtract, true, c.vf - vi),
            ("P ∖ F", Op::Subtract, false, c.vo - vi),
        ];
        let mut lines = vec![format!("{}: vi {vi:.8} slack {slack:.1e}", c.label)];
        let mut vols: [Option<f64>; 6] = [None; 6];
        for (k, (name, op, first, want)) in ops.into_iter().enumerate() {
            let (a, b) = if first { (c.f, c.o) } else { (c.o, c.f) };
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
                Op::Union => topo::union(a, b, tol),
                Op::Intersect => topo::intersect(a, b, tol),
                Op::Subtract => topo::subtract(a, b, tol),
            }));
            let truth = |q: Point3<f64>| {
                let (df, dn) = (c.sf.depth(q), c.so.depth(q));
                let (x, y) = if first { (df, dn) } else { (dn, df) };
                match op {
                    Op::Union => x.max(y),
                    Op::Intersect => x.min(y),
                    Op::Subtract => x.min(-y),
                }
            };
            let line = match got {
                Err(p) => format!("PANICKED {}", short(message(p))),
                Ok(Err(e)) => format!("REFUSED {}", short(format!("{e:?}"))),
                Ok(Ok(BooleanResult::Empty)) => "EMPTY".to_owned(),
                Ok(Ok(BooleanResult::Body(bb))) => {
                    let label = format!("{} {name}", c.label);
                    let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        solid_truth::assert_body_is(
                            &label,
                            &bb.body,
                            (want, 1e-9 * want.max(1.0) + slack),
                            &truth,
                            &[],
                            &points,
                        )
                    }));
                    match checked {
                        Ok(v) => {
                            vols[k] = Some(v);
                            format!("OK v={v:.10} want {want:.8}")
                        }
                        Err(p) => format!("WRONG {}", short(message(p))),
                    }
                }
            };
            lines.push(format!("  {name}: {line}"));
        }
        if let [Some(u), _, Some(i), _, Some(df), Some(dp)] = vols {
            lines.push(format!(
                "  identities: U+I-(F+P)={:.2e} (F-P)+I-F={:.2e} (P-F)+I-P={:.2e}",
                u + i - c.vf - c.vo,
                df + i - c.vf,
                dp + i - c.vo
            ));
        }
        lines
    }

    fn poses() -> [(&'static str, Affine3<f64>); 2] {
        [("on the axes", Affine3::identity()), ("turned", turned())]
    }

    fn apex() -> Point3<f64> {
        Point3::new(0.0, APEX_Y, 0.0)
    }

    /// A cone of half-angle `atan 0.4`, its own apex at `pa`, one generator
    /// through F's apex, turned 0.5 about that generator.
    fn cone_partner(node: bool, pose: &Affine3<f64>) -> (AtRestBody<f64>, Solid, f64) {
        let (h, r) = (3.5_f64, 1.4_f64);
        let beta = (r / h).atan();
        let (pa, side) = if node {
            (Point3::new(0.9, -0.5, 0.0), -1.0)
        } else {
            (Point3::new(2.0, -0.3, 0.0), 1.0)
        };
        let g = (apex() - pa).normalize();
        let g0 = Vec3::new(side * beta.sin(), beta.cos(), 0.0);
        let phi = g.y.atan2(g.x) - g0.y.atan2(g0.x);
        let rz = [phi, -phi]
            .into_iter()
            .map(|a| Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), a))
            .find(|m| {
                (m.transform_point(Point3::origin() + g0) - (Point3::origin() + g)).norm() < 1e-12
            })
            .expect("a turn about z takes the generator onto the line to F's apex");
        let place = Affine3::translation(pa - Point3::origin())
            * Affine3::rotation_about_axis(Point3::origin(), g, 0.5)
            * rz;
        let map = *pose * place;
        let solid = Solid::Revolved {
            y0: 0.0,
            y1: h,
            r0: 0.0,
            k: r / h,
            window: None,
        }
        .posed(map);
        let off = solid.depth(pose.transform_point(apex()));
        assert!(
            off.abs() < 1e-12,
            "F's apex lies on the partner's wall: {off:e}"
        );
        let body = posed(
            body_of(vec![
                Point2::new(0.0, 0.0),
                Point2::new(r, h),
                Point2::new(0.0, h),
            ]),
            &map,
            "the partner cone",
        );
        (body, solid, PI * r * r * h / 3.0)
    }

    /// A rod along `z` over `[z0, z1]` whose wall runs through F's apex.
    fn rod_part(
        (x0, y0): (f64, f64),
        (z0, z1): (f64, f64),
        pose: &Affine3<f64>,
    ) -> (AtRestBody<f64>, Solid, f64) {
        let rho = x0.hypot(y0 - APEX_Y);
        let body = posed(
            crate::common::cavity::rod(Point2::new(x0, y0), rho, z0, z1),
            pose,
            "the rod",
        );
        let mid = pose.transform_point(Point3::new(x0, y0, 0.5 * (z0 + z1)));
        let solid = [PI / 2.0, -PI / 2.0]
            .into_iter()
            .map(|a| {
                Solid::Revolved {
                    y0: z0,
                    y1: z1,
                    r0: rho,
                    k: 0.0,
                    window: None,
                }
                .posed(
                    *pose
                        * Affine3::translation(Vec3::new(x0, y0, 0.0))
                        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), a),
                )
            })
            .find(|s| s.depth(mid) > 0.0)
            .expect("one quarter turn about x stands the rod's truth on z");
        (body, solid, PI * rho * rho * (z1 - z0))
    }

    fn revolved(
        meridian: Vec<Point2<f64>>,
        solid: Solid,
        pose: &Affine3<f64>,
    ) -> (AtRestBody<f64>, Solid) {
        (
            posed(body_of(meridian), pose, "the revolved body"),
            solid.posed(*pose),
        )
    }

    fn wall(y0: f64, y1: f64) -> Solid {
        Solid::Revolved {
            y0,
            y1,
            r0: frustum_radius(y0),
            k: -0.5,
            window: None,
        }
    }

    fn rod_xy(node: bool) -> (f64, f64) {
        if node { (1.0, 1.7) } else { (0.53, 1.4) }
    }

    fn stance(node: bool) -> &'static str {
        if node { "node" } else { "touch" }
    }

    /// `rod_in_frustum` up to the height `top`.
    fn rod_in(rho: f64, (x0, y0): (f64, f64), top: f64, n: u32) -> (f64, f64) {
        let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
        let (lo, hi) = (clamp(0.0), clamp(top));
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

    fn cone_case(node: bool) -> Vec<String> {
        let mut out = Vec::new();
        for (where_, pose) in poses() {
            let (f, sf) = frustum(&pose);
            let (o, so, vo) = cone_partner(node, &pose);
            out.extend(run(&Case {
                label: format!("frustum x cone ({}), {where_}", stance(node)),
                f: &f,
                sf: &sf,
                o: &o,
                so: &so,
                vf: PI * 1.75 / 3.0,
                vo,
                vi: None,
                lo: Point3::new(-1.0, 0.0, -1.0),
                hi: Point3::new(1.0, 1.0, 1.0),
                pose,
            }));
        }
        out
    }

    fn halfrod_case(node: bool) -> Vec<String> {
        let mut out = Vec::new();
        for (where_, pose) in poses() {
            let (f, sf) = revolved(
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(1.0, 0.0),
                    Point2::new(0.0, 2.0),
                ],
                wall(0.0, 2.0),
                &pose,
            );
            let (o, so, vo) = rod_part(rod_xy(node), (0.05, 1.5), &pose);
            out.extend(run(&Case {
                label: format!("full cone x half rod ({}), {where_}", stance(node)),
                f: &f,
                sf: &sf,
                o: &o,
                so: &so,
                vf: 2.0 * PI / 3.0,
                vo,
                vi: None,
                lo: Point3::new(-1.0, 0.0, -1.0),
                hi: Point3::new(1.0, 2.0, 1.0),
                pose,
            }));
        }
        out
    }

    fn notch_case(node: bool) -> Vec<String> {
        let mut out = Vec::new();
        for (where_, pose) in poses() {
            let (f, sf) = revolved(
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(1.0, 0.0),
                    Point2::new(0.75, 0.5),
                    Point2::new(0.5, 0.5),
                    Point2::new(0.5, 0.6),
                    Point2::new(0.7, 0.6),
                    Point2::new(0.5, 1.0),
                    Point2::new(0.0, 1.0),
                ],
                Solid::Lumps(vec![
                    wall(0.0, 0.5),
                    Solid::Revolved {
                        y0: 0.5,
                        y1: 0.6,
                        r0: 0.5,
                        k: 0.0,
                        window: None,
                    },
                    wall(0.6, 1.0),
                ]),
                &pose,
            );
            let (o, so, vo) = rod_part(rod_xy(node), (-ROD_HALF, ROD_HALF), &pose);
            out.extend(run(&Case {
                label: format!("notched frustum x rod ({}), {where_}", stance(node)),
                f: &f,
                sf: &sf,
                o: &o,
                so: &so,
                vf: PI * 0.55575,
                vo,
                vi: None,
                lo: Point3::new(-1.0, 0.0, -1.0),
                hi: Point3::new(1.0, 1.0, 1.0),
                pose,
            }));
        }
        out
    }

    fn tall_case(node: bool) -> Vec<String> {
        let mut out = Vec::new();
        let top = 1.9;
        for (where_, pose) in poses() {
            let (f, sf) = revolved(
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(1.0, 0.0),
                    Point2::new(frustum_radius(top), top),
                    Point2::new(0.0, top),
                ],
                wall(0.0, top),
                &pose,
            );
            let (x0, y0) = rod_xy(node);
            let (o, so, vo) = rod_part((x0, y0), (-ROD_HALF, ROD_HALF), &pose);
            let (vi, err) = rod_in(x0.hypot(y0 - APEX_Y), (x0, y0), top, 20_000);
            let rt = frustum_radius(top);
            out.extend(run(&Case {
                label: format!("tall frustum x rod ({}), {where_}", stance(node)),
                f: &f,
                sf: &sf,
                o: &o,
                so: &so,
                vf: PI * top / 3.0 * (1.0 + rt + rt * rt),
                vo,
                vi: Some((vi, 10.0 * err)),
                lo: Point3::new(-1.0, 0.0, -1.0),
                hi: Point3::new(1.0, top, 1.0),
                pose,
            }));
        }
        out
    }

    fn ballnode_case(_node: bool) -> Vec<String> {
        let tol = Tol::witness();
        let centre = Vec3::new(1.5, 1.6, 0.2);
        let radius = (Point3::origin() + centre - apex()).norm();
        let mut out = Vec::new();
        for (where_, pose) in poses() {
            let (f, sf) = frustum(&pose);
            let ball = posed(ball_poled_z(radius, centre, tol), &pose, "the ball");
            let annulus = |z: f64| (0.0..=1.0).contains(&z).then(|| (0.0, frustum_radius(z)));
            let (vi, err) = ball_in_revolved(
                radius,
                (centre.x.hypot(centre.z), centre.y),
                (annulus, &[0.0, 1.0]),
                20_000,
            );
            let so = BallTruth {
                at: pose.transform_point(Point3::origin() + centre),
                radius,
            };
            out.extend(run_ball(&f, &sf, &ball, &so, vi, 10.0 * err, where_, pose));
        }
        out
    }

    struct BallTruth {
        at: Point3<f64>,
        radius: f64,
    }

    /// `run` for a ball partner, whose truth `Solid` has no variant for.
    #[allow(clippy::too_many_arguments)]
    fn run_ball(
        f: &AtRestBody<f64>,
        sf: &Solid,
        ball: &AtRestBody<f64>,
        so: &BallTruth,
        vi: f64,
        slack: f64,
        where_: &str,
        pose: Affine3<f64>,
    ) -> Vec<String> {
        let tol = Tol::witness();
        let (vf, vo) = (PI * 1.75 / 3.0, 4.0 * PI * so.radius.powi(3) / 3.0);
        let points: Vec<Point3<f64>> = solid_truth::grid(
            Point3::new(-1.1, -0.05, -1.1),
            Point3::new(1.1, 1.1, 1.1),
            7,
        )
        .into_iter()
        .map(|q| pose.transform_point(q))
        .collect();
        let ops: [(&str, Op, bool, f64); 6] = [
            ("F ∪ P", Op::Union, true, vf + vo - vi),
            ("P ∪ F", Op::Union, false, vf + vo - vi),
            ("F ∩ P", Op::Intersect, true, vi),
            ("P ∩ F", Op::Intersect, false, vi),
            ("F ∖ P", Op::Subtract, true, vf - vi),
            ("P ∖ F", Op::Subtract, false, vo - vi),
        ];
        let mut lines = vec![format!(
            "frustum x ball (node), {where_}: vi {vi:.8} slack {slack:.1e}"
        )];
        for (name, op, first, want) in ops {
            let (a, b) = if first { (f, ball) } else { (ball, f) };
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
                Op::Union => topo::union(a, b, tol),
                Op::Intersect => topo::intersect(a, b, tol),
                Op::Subtract => topo::subtract(a, b, tol),
            }));
            let truth = |q: Point3<f64>| {
                let (df, dn) = (sf.depth(q), so.radius - (q - so.at).norm());
                let (x, y) = if first { (df, dn) } else { (dn, df) };
                match op {
                    Op::Union => x.max(y),
                    Op::Intersect => x.min(y),
                    Op::Subtract => x.min(-y),
                }
            };
            let line = match got {
                Err(p) => format!("PANICKED {}", short(message(p))),
                Ok(Err(e)) => format!("REFUSED {}", short(format!("{e:?}"))),
                Ok(Ok(BooleanResult::Empty)) => "EMPTY".to_owned(),
                Ok(Ok(BooleanResult::Body(bb))) => {
                    let label = format!("ball {where_} {name}");
                    let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        solid_truth::assert_body_is(
                            &label,
                            &bb.body,
                            (want, 1e-9 * want.max(1.0) + slack),
                            &truth,
                            &[],
                            &points,
                        )
                    }));
                    match checked {
                        Ok(v) => format!("OK v={v:.10} want {want:.8}"),
                        Err(p) => format!("WRONG {}", short(message(p))),
                    }
                }
            };
            lines.push(format!("  {name}: {line}"));
        }
        lines
    }

    #[test]
    fn rvm_head__e6__cone_node() {
        eps(1e-6);
        let lines = cone_case(true);
        panic!("PROBE rvm_head__e6__cone_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e6__cone_touch() {
        eps(1e-6);
        let lines = cone_case(false);
        panic!("PROBE rvm_head__e6__cone_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e6__halfrod_node() {
        eps(1e-6);
        let lines = halfrod_case(true);
        panic!("PROBE rvm_head__e6__halfrod_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e6__halfrod_touch() {
        eps(1e-6);
        let lines = halfrod_case(false);
        panic!("PROBE rvm_head__e6__halfrod_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e6__notch_node() {
        eps(1e-6);
        let lines = notch_case(true);
        panic!("PROBE rvm_head__e6__notch_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e6__notch_touch() {
        eps(1e-6);
        let lines = notch_case(false);
        panic!("PROBE rvm_head__e6__notch_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e6__tall_node() {
        eps(1e-6);
        let lines = tall_case(true);
        panic!("PROBE rvm_head__e6__tall_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e6__tall_touch() {
        eps(1e-6);
        let lines = tall_case(false);
        panic!("PROBE rvm_head__e6__tall_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e6__ball_node() {
        eps(1e-6);
        let lines = ballnode_case(true);
        panic!("PROBE rvm_head__e6__ball_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e9__cone_node() {
        eps(1e-9);
        let lines = cone_case(true);
        panic!("PROBE rvm_head__e9__cone_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e9__cone_touch() {
        eps(1e-9);
        let lines = cone_case(false);
        panic!("PROBE rvm_head__e9__cone_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e9__halfrod_node() {
        eps(1e-9);
        let lines = halfrod_case(true);
        panic!("PROBE rvm_head__e9__halfrod_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e9__halfrod_touch() {
        eps(1e-9);
        let lines = halfrod_case(false);
        panic!("PROBE rvm_head__e9__halfrod_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e9__notch_node() {
        eps(1e-9);
        let lines = notch_case(true);
        panic!("PROBE rvm_head__e9__notch_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e9__notch_touch() {
        eps(1e-9);
        let lines = notch_case(false);
        panic!("PROBE rvm_head__e9__notch_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e9__tall_node() {
        eps(1e-9);
        let lines = tall_case(true);
        panic!("PROBE rvm_head__e9__tall_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e9__tall_touch() {
        eps(1e-9);
        let lines = tall_case(false);
        panic!("PROBE rvm_head__e9__tall_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e9__ball_node() {
        eps(1e-9);
        let lines = ballnode_case(true);
        panic!("PROBE rvm_head__e9__ball_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e12__cone_node() {
        eps(1.37e-12);
        let lines = cone_case(true);
        panic!("PROBE rvm_head__e12__cone_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e12__cone_touch() {
        eps(1.37e-12);
        let lines = cone_case(false);
        panic!("PROBE rvm_head__e12__cone_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e12__halfrod_node() {
        eps(1.37e-12);
        let lines = halfrod_case(true);
        panic!("PROBE rvm_head__e12__halfrod_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e12__halfrod_touch() {
        eps(1.37e-12);
        let lines = halfrod_case(false);
        panic!("PROBE rvm_head__e12__halfrod_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e12__notch_node() {
        eps(1.37e-12);
        let lines = notch_case(true);
        panic!("PROBE rvm_head__e12__notch_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e12__notch_touch() {
        eps(1.37e-12);
        let lines = notch_case(false);
        panic!("PROBE rvm_head__e12__notch_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e12__tall_node() {
        eps(1.37e-12);
        let lines = tall_case(true);
        panic!("PROBE rvm_head__e12__tall_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e12__tall_touch() {
        eps(1.37e-12);
        let lines = tall_case(false);
        panic!("PROBE rvm_head__e12__tall_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_head__e12__ball_node() {
        eps(1.37e-12);
        let lines = ballnode_case(true);
        panic!("PROBE rvm_head__e12__ball_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_mainlike__e9__cone_node() {
        eps(1e-9);
        let lines = cone_case(true);
        panic!("PROBE rvm_mainlike__e9__cone_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_mainlike__e9__cone_touch() {
        eps(1e-9);
        let lines = cone_case(false);
        panic!("PROBE rvm_mainlike__e9__cone_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_mainlike__e9__halfrod_node() {
        eps(1e-9);
        let lines = halfrod_case(true);
        panic!("PROBE rvm_mainlike__e9__halfrod_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_mainlike__e9__halfrod_touch() {
        eps(1e-9);
        let lines = halfrod_case(false);
        panic!(
            "PROBE rvm_mainlike__e9__halfrod_touch\n{}",
            lines.join("\n")
        );
    }
    #[test]
    fn rvm_mainlike__e9__notch_node() {
        eps(1e-9);
        let lines = notch_case(true);
        panic!("PROBE rvm_mainlike__e9__notch_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_mainlike__e9__notch_touch() {
        eps(1e-9);
        let lines = notch_case(false);
        panic!("PROBE rvm_mainlike__e9__notch_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_mainlike__e9__tall_node() {
        eps(1e-9);
        let lines = tall_case(true);
        panic!("PROBE rvm_mainlike__e9__tall_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_mainlike__e9__tall_touch() {
        eps(1e-9);
        let lines = tall_case(false);
        panic!("PROBE rvm_mainlike__e9__tall_touch\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_mainlike__e9__ball_node() {
        eps(1e-9);
        let lines = ballnode_case(true);
        panic!("PROBE rvm_mainlike__e9__ball_node\n{}", lines.join("\n"));
    }
    #[test]
    fn rvm_cone_ruled_operation__row_rod() {
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn rvm_cone_sphere_ball__row_ball() {
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn rvm_cover_as_ball__row_touch1() {
        crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn rvm_cover_as_ball__row_touch2() {
        crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn rvm_cover_as_ball__row_ball() {
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn rvm_cover_as_ball__row_conecone() {
        crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
    }
    #[test]
    fn rvm_apex_regardless__row_ball() {
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn rvm_no_window_sweep__row_touch1() {
        crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn rvm_no_window_sweep__row_touch2() {
        crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
    }
    #[test]
    fn rvm_no_window_sweep__row_ball() {
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn rvm_no_window_sweep__row_beside() {
        crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
    #[test]
    fn rvm_march_no_window__row_rod() {
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn rvm_march_no_window__row_ball() {
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn rvm_coverage_no_window__row_rod() {
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn rvm_coverage_no_window__row_ball() {
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn rvm_coverage_no_window__row_twocones() {
        crate::a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order();
    }
    #[test]
    fn rvm_node_keeps_window__row_apexball() {
        crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn rvm_node_keeps_window__row_apexballmoved() {
        crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_moved_cones_apex_builds_in_every_order();
    }
    #[test]
    fn rvm_node_keeps_window__row_apexrod() {
        crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
    }
    #[test]
    fn rvm_window_both_ends__row_baserim() {
        crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
    }
    #[test]
    fn rvm_mainlike__row_beside() {
        crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it();
    }
}
