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
use topo::{AtRestBody, BooleanError};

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
    f: (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    o: (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    volumes: (f64, f64, f64),
    (pose, slack): (&Affine3<f64>, f64),
) {
    every_op_is(label, f, o, volumes, (pose, slack, 1.1), &|_| {
        Outcome::Builds
    });
}

/// What one op of a row answers: its closed form, or a refusal the
/// predicate names.
#[derive(Clone, Copy)]
enum Outcome {
    Builds,
    Refuses(&'static str, fn(&BooleanError) -> bool),
}

/// [`every_op_builds`], each op answering as `want` says by its name
/// (`"F ∪ P"`, …), the grid reaching up to `top` along `F`'s axis.
fn every_op_is(
    label: &str,
    (f, f_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (o, o_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (vf, vo, vi): (f64, f64, f64),
    (pose, slack, top): (&Affine3<f64>, f64, f64),
    want: &dyn Fn(&str) -> Outcome,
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
    for (op, got, truth, first, v) in runs {
        let label = format!("{label}, {op}");
        match want(op) {
            Outcome::Builds => {
                solid_truth::assert_is(
                    &label,
                    &got,
                    Want::Body(v, 1e-9 * v.max(1.0) + slack),
                    &depth(truth, first),
                    &[],
                    &points,
                );
            }
            Outcome::Refuses(what, named) => match &got {
                Err(e) if named(e) => {}
                other => panic!("{label}: wanted a refusal ({what}), got {other:?}"),
            },
        }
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

/// A solid of revolution about `y` from its meridian `(r, y)` polygon,
/// moved by `pose`.
fn revolved(meridian: &[(f64, f64)], pose: &Affine3<f64>, what: &str) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let meridian = ProfileLoop::polygon(meridian.iter().map(|&(r, y)| Point2::new(r, y)));
    let mut body = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    posed(body, pose, what)
}

/// The rod of [`RODS`]' pose `(x0, y0)` along `z` over `[z0, z1]`, moved
/// by `pose`, with its truth and volume.
fn rod_over(
    (x0, y0): (f64, f64),
    (z0, z1): (f64, f64),
    pose: &Affine3<f64>,
) -> (AtRestBody<f64>, Solid, f64) {
    let rho = x0.hypot(y0 - APEX_Y);
    let rod = posed(
        crate::common::cavity::rod(Point2::new(x0, y0), rho, z0, z1),
        pose,
        "the rod",
    );
    // A wall about `y` over `[z0, z1]` turned a quarter about `x` onto
    // `−z`'s side or `z`'s: the one whose middle holds the rod's.
    let mid = pose.transform_point(Point3::new(x0, y0, 0.5 * (z0 + z1)));
    let truth = [PI / 2.0, -PI / 2.0]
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
        .expect("a quarter turn about x stands the rod's truth on z");
    (rod, truth, PI * rho * rho * (z1 - z0))
}

/// **The solid of revolution of radius `radius(y)` ∩ the rod of radius
/// `rho` along `z` about `(x0, y0)`, the rod's heights past the solid's
/// reach**, as [`rod_in_frustum`] over `y ∈ [cuts₀, cuts_last]`, split at
/// each of `cuts` where `radius` jumps.
fn rod_in_revolved(
    rho: f64,
    (x0, y0): (f64, f64),
    radius: &dyn Fn(f64) -> f64,
    cuts: &[f64],
    n: u32,
) -> (f64, f64) {
    let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
    let rule = |n: u32| {
        cuts.windows(2)
            .map(|w| {
                let (lo, hi) = (clamp(w[0]), clamp(w[1]));
                let step = (hi - lo) / f64::from(n);
                (0..n)
                    .map(|i| {
                        let theta = lo + (f64::from(i) + 0.5) * step;
                        let (s, c) = theta.sin_cos();
                        let (y, w) = (y0 + rho * s, rho * c);
                        disc_between(radius(y), x0 - w, x0 + w) * rho * c
                    })
                    .sum::<f64>()
                    * step
            })
            .sum::<f64>()
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

/// Whether `e` is the carry's refusal of an apex touch it cannot mint.
fn an_unminted_apex_touch(e: &BooleanError) -> bool {
    matches!(
        e,
        BooleanError::GermSectionUnbuilt {
            why: topo::SectionUnbuilt::Carry(geom_brep::CarryRefusal::Unminted(
                geom_brep::NoCarrier::ApexTouch
            )),
            ..
        }
    )
}

/// Whether `e` is the march's refusal of a tube no probe rung read.
fn a_silent_tube_probe(e: &BooleanError) -> bool {
    matches!(
        e,
        BooleanError::GermSectionUnbuilt {
            why: topo::SectionUnbuilt::Carry(geom_brep::CarryRefusal::March(
                geom_brep::SsiError::TubeProbeSilent { .. }
            )),
            ..
        }
    )
}

/// **A rod stopping short of a whole cone's apex reads the apex the cone
/// holds** (C3): the cone of `F`'s carrier from its base at `y = 0` to its
/// apex, every face of it reaching the apex, against each of [`RODS`] cut
/// to `z ∈ [0.05, 1.5]`, so the rod's wall runs through the apex's line
/// but its face stops `0.05` short of it. The pair's cover stands clear of
/// the apex in space, but its window along the cone's axis reaches the
/// apex, so the sweep's domain holds it, and the apex's form is read as
/// over a ball: at the node the pair builds every op, as on main; at the
/// touch the carry refuses the touch it lists
/// (`GermSectionUnbuilt { why: Carry(Unminted(ApexTouch)) }`), as on main.
/// At `ε = 1e-6` the node's ops refuse at the cone's pierce of the rod's
/// near cap (`CurvedPierceEscalated { ConicQuadricRead::Disc }`), on main
/// as well. On the axes and turned, in both member orders.
///
/// Red where the stance is read on the cover's nearest from the apex
/// (PR 12227's frozen head, mutant `stance-by-nearest`): the node pose
/// turned refuses `RulingRead::BranchStraddle` with the apex inside the
/// domain `ConeStance::Clear` claims it excludes, and the touch panics at
/// the debug coverage (`ssi::march_cone_ruled`).
#[test]
fn a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
    let tol = Tol::witness();
    for (stance, (x0, y0)) in RODS {
        let rho = x0.hypot(y0 - APEX_Y);
        // The rod's heights `z ∈ [0.05, 1.5]` inside the cone at each of its
        // slices across the cone's axis, by the midpoint rule in `x`.
        let slice = |y: f64, w: f64| {
            let r = frustum_radius(y);
            let (a, b) = ((x0 - w).max(-r), (x0 + w).min(r));
            if b <= a {
                return 0.0;
            }
            let m = 400;
            let h = (b - a) / f64::from(m);
            (0..m)
                .map(|j| {
                    let x = a + (f64::from(j) + 0.5) * h;
                    ((r * r - x * x).max(0.0).sqrt().min(1.5) - 0.05).max(0.0)
                })
                .sum::<f64>()
                * h
        };
        let rule = |n: u32| {
            let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
            let (lo, hi) = (clamp(0.0), clamp(APEX_Y));
            let step = (hi - lo) / f64::from(n);
            (0..n)
                .map(|i| {
                    let theta = lo + (f64::from(i) + 0.5) * step;
                    let (s, c) = theta.sin_cos();
                    slice(y0 + rho * s, rho * c) * rho * c
                })
                .sum::<f64>()
                * step
        };
        let (coarse, vi) = (rule(4000), rule(8000));
        let node = stance == "node";
        let want = |_: &str| {
            if !node {
                Outcome::Refuses("the carry's apex touch", an_unminted_apex_touch)
            } else if tol.eps() >= 1e-6 {
                Outcome::Refuses("the pierce of the rod's near cap", |e| {
                    matches!(
                        e,
                        BooleanError::CurvedPierceEscalated { asked: diag, .. }
                            if diag.predicate == geom_brep::ConicQuadricRead::Disc.erased()
                    )
                })
            } else {
                Outcome::Builds
            }
        };
        for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
            let cone = revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, APEX_Y)], &pose, "the cone");
            let sc = Solid::Revolved {
                y0: 0.0,
                y1: APEX_Y,
                r0: frustum_radius(0.0),
                k: -0.5,
                window: None,
            }
            .posed(pose);
            let (rod, sr, vr) = rod_over((x0, y0), (0.05, 1.5), &pose);
            every_op_is(
                &format!("the whole cone × the rod short of its apex ({stance}), {where_}"),
                (&cone, &|q| sc.depth(q)),
                (&rod, &|q| sr.depth(q)),
                (2.0 * PI / 3.0, vr, vi),
                (&pose, 10.0 * (vi - coarse).abs() + 1e-7, 2.1),
                &want,
            );
        }
    }
}

/// **A rod through the apex of a frustum cut off a thousandth short of
/// it builds every op**: `F`'s carrier from its base at `y = 0` to its top
/// disc of radius `½·10⁻³` at `y = 2 − 10⁻³`, against each of [`RODS`]
/// (the rods whole, past `F`'s reach), on the axes and turned, in both
/// member orders. The cover's window along the axis ends the apex's side
/// at the faces' own top (less the door's pad), `10⁻³` short of the apex:
/// the apex is `ConeStance::Clear`, and the arcs crossing the top's rim
/// keep their room past it. At `ε = 1e-6` the node's pose turned refuses
/// at its march (`TubeProbeSilent`, of every probe rung); main refuses
/// every pose here (the node `Escalated(Coincidence(Section, Moot))`, the
/// touch `Carry(Unminted(ApexTouch))`).
///
/// Red where the window's end the apex stands past is moved halfway to
/// the apex (PR 12227's frozen head, mutant `near-halved`: the node turned
/// refuses `TubeProbeSilent` at the default ε), or where that end is
/// dropped (`hi-dropped`: `F`'s faces stand on the axis's negative
/// stations, so this is the window's `hi`).
#[test]
fn a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op() {
    let tol = Tol::witness();
    let top = APEX_Y - 1e-3;
    for (stance, (x0, y0)) in RODS {
        let rho = x0.hypot(y0 - APEX_Y);
        let (vi, err) = rod_in_revolved(rho, (x0, y0), &frustum_radius, &[0.0, top], 20_000);
        let (r0, r1) = (frustum_radius(0.0), frustum_radius(top));
        let vf = PI * top * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0;
        for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
            let f = revolved(
                &[(0.0, 0.0), (r0, 0.0), (r1, top), (0.0, top)],
                &pose,
                "the frustum",
            );
            let sf = Solid::Revolved {
                y0: 0.0,
                y1: top,
                r0,
                k: -0.5,
                window: None,
            }
            .posed(pose);
            let (rod, sr, vr) = rod_over((x0, y0), (-ROD_HALF, ROD_HALF), &pose);
            let refuses = stance == "node" && where_ == "turned" && tol.eps() >= 1e-6;
            every_op_is(
                &format!("F short by 1e-3 × the rod ({stance}), {where_}"),
                (&f, &|q| sf.depth(q)),
                (&rod, &|q| sr.depth(q)),
                (vf, vr, vi),
                (&pose, 10.0 * err + 1e-7, 2.1),
                &|_| {
                    if refuses {
                        Outcome::Refuses("the march's silent tube probe", a_silent_tube_probe)
                    } else {
                        Outcome::Builds
                    }
                },
            );
        }
    }
}

/// The grooved cone's meridian: the cone of `F`'s carrier from its base
/// at `y = 0` to its apex, a groove `0.1` deep cut into its side over
/// `y ∈ [0.9, 1.1]`, so one carrier holds a face that reaches the apex
/// (above the groove) and a frustum's (below it), and the groove's floor
/// is a frustum of its own.
const GROOVED: [(f64, f64); 7] = [
    (0.0, 0.0),
    (1.0, 0.0),
    (0.55, 0.9),
    (0.45, 0.9),
    (0.35, 1.1),
    (0.45, 1.1),
    (0.0, APEX_Y),
];

/// The grooved cone's radius at height `y`.
fn grooved_radius(y: f64) -> f64 {
    if (0.9..1.1).contains(&y) {
        frustum_radius(y) - 0.1
    } else {
        frustum_radius(y)
    }
}

/// The signed distance from `p` to the solid of revolution about `y` of
/// the meridian `poly` (`(r, y)`, its axis edge left out), positive inside.
fn meridian_depth(poly: &[(f64, f64)], p: Point3<f64>) -> f64 {
    let (r, y) = (p.x.hypot(p.z), p.y);
    let mut best = f64::INFINITY;
    let mut inside = false;
    for (i, &a) in poly.iter().enumerate() {
        let b = poly[(i + 1) % poly.len()];
        if (a.1 > y) != (b.1 > y) && r < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            inside = !inside;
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

/// **A rod through a grooved cone's apex builds every op, but on the axes
/// at `ε = 1e-6`**: the grooved cone ([`GROOVED`]) against the node's rod
/// of [`RODS`], whole, on the axes and turned, in both member orders. The
/// face above the groove reaches the apex, a node of the two surfaces
/// there, so its pair is cut by its cover's ball alone; the face below
/// the groove is a frustum's, `ConeStance::Clear`. On the axes at
/// `ε = 1e-6` every op refuses at the march's open end: a step from
/// `1.08e-3` inside the cover's ball lands `3.8e-6` past its sphere, in
/// the band (`Escalated { BranchOpenEnd }`), where main, whose march ends
/// at the operation's ball, builds. Filed
/// (`work/sectcone/a-cone-pairs-march-step-landing-in-band-past-its-exits-sphere-escalates.md`).
#[test]
fn a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
    let tol = Tol::witness();
    let (x0, y0) = RODS[1].1;
    let rho = x0.hypot(y0 - APEX_Y);
    let (vi, err) = rod_in_revolved(
        rho,
        (x0, y0),
        &grooved_radius,
        &[0.0, 0.9, 1.1, APEX_Y],
        20_000,
    );
    let vg = 2.0 * PI / 3.0 - 0.018 * PI;
    for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
        let g = revolved(&GROOVED, &pose, "the grooved cone");
        let inv = pose.inverse();
        let (rod, sr, vr) = rod_over((x0, y0), (-ROD_HALF, ROD_HALF), &pose);
        let refuses = where_ == "on the axes" && tol.eps() >= 1e-6;
        every_op_is(
            &format!("the grooved cone × the rod (node), {where_}"),
            (&g, &|q| meridian_depth(&GROOVED, inv.transform_point(q))),
            (&rod, &|q| sr.depth(q)),
            (vg, vr, vi),
            (&pose, 10.0 * err + 1e-7, 2.1),
            &|_| {
                if refuses {
                    Outcome::Refuses("the march's open end in band", |e| {
                        matches!(
                            e,
                            BooleanError::GermSectionUnbuilt {
                                why: topo::SectionUnbuilt::Carry(geom_brep::CarryRefusal::March(
                                    geom_brep::SsiError::Escalated {
                                        decision: geom_brep::TraceDecision::BranchOpenEnd,
                                        ..
                                    }
                                )),
                                ..
                            }
                        )
                    })
                } else {
                    Outcome::Builds
                }
            },
        );
    }
}

/// **A box face through a whole cone's axis, stopping short of its apex,
/// builds every op** (plane × cone in the class above): the cone of `F`'s
/// carrier from its base to its apex against the box `x ∈ [−1, 0]`,
/// `y ∈ [−½, 2½]`, `z ∈ [0.05, 1.5]`, whose face `x = 0` holds the cone's
/// axis, so its plane meets the cone in two generators crossing at the
/// apex, while the face stops `0.05` short of it. Plane × cone reads the
/// apex by the cover's nearest from it (`plane_cone`'s `holds`), so the
/// generators are listed with no node and each cut by the cover's ranges
/// along it and along the axis; the section has no march, and every op
/// builds at every ε. On the axes and turned, in both member orders; the
/// intersection, a quarter-cone less the strip `z < 0.05`, slice by slice
/// in closed form.
#[test]
fn a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op() {
    let tol = Tol::witness();
    let z0 = 0.05;
    let quarter = |r: f64| {
        if r <= z0 {
            0.0
        } else {
            r * r * PI / 4.0 - (z0 / 2.0 * (r * r - z0 * z0).sqrt() + r * r / 2.0 * (z0 / r).asin())
        }
    };
    let rule = |n: u32| {
        let h = APEX_Y / f64::from(n);
        (0..n)
            .map(|i| quarter(frustum_radius((f64::from(i) + 0.5) * h)))
            .sum::<f64>()
            * h
    };
    let (coarse, vi) = (rule(20_000), rule(40_000));
    let (lo, hi) = (Point3::new(-1.0, -0.5, z0), Point3::new(0.0, 2.5, 1.5));
    for (where_, pose) in [("on the axes", Affine3::identity()), ("turned", turned())] {
        let cone = revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, APEX_Y)], &pose, "the cone");
        let sc = Solid::Revolved {
            y0: 0.0,
            y1: APEX_Y,
            r0: frustum_radius(0.0),
            k: -0.5,
            window: None,
        }
        .posed(pose);
        let brick = posed(
            sweep::test_support::brick((lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z), tol),
            &pose,
            "the box",
        );
        let inv = pose.inverse();
        let sb = move |q: Point3<f64>| {
            let p = inv.transform_point(q);
            (p.x - lo.x)
                .min(hi.x - p.x)
                .min(p.y - lo.y)
                .min(hi.y - p.y)
                .min(p.z - lo.z)
                .min(hi.z - p.z)
        };
        every_op_is(
            &format!("the whole cone × the box beside its apex, {where_}"),
            (&cone, &|q| sc.depth(q)),
            (&brick, &sb),
            (2.0 * PI / 3.0, 3.0 * 1.45, vi),
            (&pose, 10.0 * (vi - coarse).abs() + 1e-9, 2.1),
            &|_| Outcome::Builds,
        );
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod lane_mut {
    #[test]
    fn mut__none__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__none__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__none__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__none__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op() {
        geom_brep::set_lane_mutant("");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__none__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__none__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op() {
        geom_brep::set_lane_mutant("");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__cone_ruled_operation__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__cone_ruled_operation__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__cone_ruled_operation__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds()
     {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__cone_ruled_operation__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__cone_ruled_operation__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band()
     {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__cone_ruled_operation__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("cone-ruled-operation");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__cone_sphere_ball__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__cone_sphere_ball__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__cone_sphere_ball__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__cone_sphere_ball__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__cone_sphere_ball__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__cone_sphere_ball__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("cone-sphere-ball");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__cover_as_ball__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__cover_as_ball__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__cover_as_ball__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__cover_as_ball__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
    {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__cover_as_ball__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__cover_as_ball__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
    {
        geom_brep::set_lane_mutant("cover-as-ball");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__apex_regardless__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__apex_regardless__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__apex_regardless__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__apex_regardless__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__apex_regardless__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__apex_regardless__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("apex-regardless");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__no_window_sweep__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__no_window_sweep__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__no_window_sweep__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__no_window_sweep__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__no_window_sweep__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__no_window_sweep__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("no-window-sweep");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__march_no_window__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__march_no_window__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__march_no_window__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__march_no_window__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__march_no_window__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__march_no_window__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("march-no-window");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__coverage_no_window__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__coverage_no_window__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__coverage_no_window__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds()
    {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__coverage_no_window__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__coverage_no_window__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band()
    {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__coverage_no_window__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("coverage-no-window");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__node_keeps_window__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__node_keeps_window__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__node_keeps_window__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds()
    {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__node_keeps_window__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__node_keeps_window__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band()
    {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__node_keeps_window__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("node-keeps-window");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__window_both_ends__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__window_both_ends__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__window_both_ends__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__window_both_ends__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__window_both_ends__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__window_both_ends__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("window-both-ends");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__stance_by_nearest__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__stance_by_nearest__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__stance_by_nearest__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds()
    {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__stance_by_nearest__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__stance_by_nearest__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band()
    {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__stance_by_nearest__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op()
     {
        geom_brep::set_lane_mutant("stance-by-nearest");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__near_halved__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__near_halved__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__near_halved__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__near_halved__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__near_halved__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__near_halved__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op() {
        geom_brep::set_lane_mutant("near-halved");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__hi_dropped__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__hi_dropped__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__hi_dropped__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__hi_dropped__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__hi_dropped__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__hi_dropped__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op() {
        geom_brep::set_lane_mutant("hi-dropped");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__lo_dropped__a_rod_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_rod_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__lo_dropped__a_ball_through_a_frustums_virtual_apex_builds_every_op() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_ball_through_a_frustums_virtual_apex_builds_every_op();
    }
    #[test]
    fn mut__lo_dropped__a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_rod_stopping_short_of_a_whole_cones_apex_reads_the_apex_it_holds();
    }
    #[test]
    fn mut__lo_dropped__a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_rod_through_a_frustum_a_thousandth_short_of_its_apex_builds_every_op();
    }
    #[test]
    fn mut__lo_dropped__a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band();
    }
    #[test]
    fn mut__lo_dropped__a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op() {
        geom_brep::set_lane_mutant("lo-dropped");
        super::a_box_face_through_a_whole_cones_axis_short_of_its_apex_builds_every_op();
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
}
