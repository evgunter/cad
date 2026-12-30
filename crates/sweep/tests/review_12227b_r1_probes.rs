//! Review probes for PR 12227 (review 12227b-r1). Never merged.
//!
//! - New poses through a frustum's virtual apex and at a held apex, each
//!   op in both orders, on the axes and turned, at three ε (each test
//!   installs its own ε; nextest runs each in its own process).
//! - Mutant wrappers: each selects a mutant by `geom_brep::review_probe`
//!   and runs a row of the PR's or one of these.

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

fn eps(e: f64) {
    geom_core::Tolerance::init(geom_core::Tolerance::with_eps(e))
        .unwrap_or_else(|err| panic!("ε {e:e} does not install: {err:?}"));
    assert_eq!(Tol::witness().eps(), e);
}

fn mutant(m: u32) {
    geom_brep::review_probe::set(m);
}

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

fn revolved(points: &[(f64, f64)]) -> topo::Body<f64> {
    let tol = Tol::witness();
    let meridian = ProfileLoop::polygon(points.iter().map(|&(x, y)| Point2::new(x, y)));
    let mut body = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    body
}

/// The PR's frustum `F`: base radius 1 at `y = 0`, top ½ at `y = 1`,
/// virtual apex `(0, 2, 0)`.
fn frustum_truth() -> Solid {
    Solid::Revolved {
        y0: 0.0,
        y1: 1.0,
        r0: 1.0,
        k: -0.5,
        window: None,
    }
}
fn frustum_volume() -> f64 {
    PI * (1.0 + 0.5 + 0.25) / 3.0
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let n = dot(a, a).sqrt();
    [a[0] / n, a[1] / n, a[2] / n]
}
fn v3(a: [f64; 3]) -> Vec3<f64> {
    Vec3::new(a[0], a[1], a[2])
}

/// The rigid motion taking the cone `K₀` (apex `(0, 2, 0)`, axis toward
/// its base `−y`, half-angle `atan ½`, height 2) to the cone of apex `A`
/// and base-ward axis `d` whose side holds `(0, 2, 0)` at station `s`,
/// on the side `uh` points to.
fn cone_through_the_apex(d: [f64; 3], s: f64, uh: [f64; 3]) -> Affine3<f64> {
    let d = unit(d);
    let k = dot(uh, d);
    let u = unit([uh[0] - k * d[0], uh[1] - k * d[1], uh[2] - k * d[2]]);
    let p = [0.0, APEX_Y, 0.0];
    let a = [
        p[0] - s * d[0] - 0.5 * s * u[0],
        p[1] - s * d[1] - 0.5 * s * u[1],
        p[2] - s * d[2] - 0.5 * s * u[2],
    ];
    // (−y) × d.
    let axis = [-d[2], 0.0, d[0]];
    let angle = (-d[1]).acos();
    let rot = Affine3::rotation_about_axis(Point3::origin(), v3(unit(axis)), angle);
    let apex0 = rot.transform_point(Point3::new(0.0, APEX_Y, 0.0));
    let to = sub(a, [apex0.x, apex0.y, apex0.z]);
    let pose = Affine3::translation(v3(to)) * rot;
    // The side holds F's apex, the cone's own apex is `A`.
    let back = pose
        .inverse()
        .transform_point(Point3::new(0.0, APEX_Y, 0.0));
    let r = back.x.hypot(back.z);
    assert!(
        (r - fr(back.y)).abs() < 1e-12,
        "F's apex is off the cone: {back:?}"
    );
    pose
}

/// The midpoint-rule volume of `{min(f, g) > 0}` over F's box at `n` and
/// `2n` cells a side, and their difference.
fn grid_shared(f: &dyn Fn(Point3<f64>) -> f64, g: &dyn Fn(Point3<f64>) -> f64) -> (f64, f64) {
    let (lo, hi) = (Point3::new(-1.0, 0.0, -1.0), Point3::new(1.0, 1.0, 1.0));
    let at = |n| solid_truth::grid_volume(|q| f(q).min(g(q)), lo, hi, n);
    let (coarse, fine) = (at(90), at(180));
    (fine, (fine - coarse).abs())
}

/// Every op of `F` and `other` in both orders: each body its truth's
/// volume within `slack` (and its pad), tier 3, `point_in_solid` on a grid
/// through `pose`; then the six volumes close against the measured `∩`.
fn every_op_builds(
    label: &str,
    (f, f_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (o, o_depth): (&AtRestBody<f64>, &dyn Fn(Point3<f64>) -> f64),
    (vf, vo, vi): (f64, f64, f64),
    (pose, slack): (&Affine3<f64>, f64),
) {
    let tol = Tol::witness();
    let points: Vec<_> = solid_truth::grid(
        Point3::new(-1.13, -0.07, -1.13),
        Point3::new(1.17, 2.43, 1.17),
        8,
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
    let mut got = Vec::new();
    for (op, r, truth, first, v) in runs {
        let label = format!("{label}, {op}");
        let measured = solid_truth::assert_is(
            &label,
            &r,
            Want::Body(v, 1e-9 * v.max(1.0) + slack),
            &depth(truth, first),
            &[],
            &points,
        );
        println!("[probe] {label}: {measured} against {v} (± {slack:e})");
        got.push(measured);
    }
    let [u1, u2, i1, i2, d1, d2] = got[..] else {
        unreachable!()
    };
    let close = 1e-6;
    for (what, a, b) in [
        ("∪ both orders", u1, u2),
        ("∩ both orders", i1, i2),
        ("∪ + ∩ = |F| + |P|", u1 + i1, vf + vo),
        ("F ∖ P = |F| − ∩", d1, vf - i1),
        ("P ∖ F = |P| − ∩", d2, vo - i1),
    ] {
        assert!((a - b).abs() <= close, "{label}: {what}: {a} against {b}");
    }
}

fn poses() -> [(&'static str, Affine3<f64>); 2] {
    [("on the axes", Affine3::identity()), ("turned", turned())]
}

/// P1: `F` against a cone whose side holds `F`'s virtual apex, a touch of
/// the surfaces there and a node, every op in both orders.
fn p1_a_cone_through_a_frustums_virtual_apex() {
    let cones = [
        ("touch", ([0.35, -1.0, 0.15], 0.6, [1.0, 0.0, 0.0])),
        ("node", ([0.6, -1.0, 0.15], 0.75, [-1.0, -0.55, 0.3])),
    ];
    for (stance, (d, s, uh)) in cones {
        let at_rest = cone_through_the_apex(d, s, uh);
        let cone_truth = || Solid::Revolved {
            y0: 0.0,
            y1: 2.0,
            r0: 1.0,
            k: -0.5,
            window: None,
        };
        let (vi, err) = {
            let (f, c) = (frustum_truth(), cone_truth().posed(at_rest));
            grid_shared(&|q| f.depth(q), &|q| c.depth(q))
        };
        for (where_, pose) in poses() {
            let f = posed(
                revolved(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)]),
                &pose,
                "F",
            );
            let c = posed(
                revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, 2.0)]),
                &(pose * at_rest),
                "the cone",
            );
            let (sf, sc) = (
                frustum_truth().posed(pose),
                cone_truth().posed(pose * at_rest),
            );
            every_op_builds(
                &format!("P1 the cone ({stance}), {where_}"),
                (&f, &|q| sf.depth(q)),
                (&c, &|q| sc.depth(q)),
                (frustum_volume(), 2.0 * PI / 3.0, vi),
                (&pose, (10.0 * err).max(4e-3)),
            );
        }
    }
}

/// P2: `F` against a rod whose wall runs through `F`'s virtual apex, its
/// axis tilted `0.5` about `x` through the apex (not square to `F`'s
/// axis, unlike the PR's rods), a touch's pose and a node's.
fn p2_an_oblique_rod_through_a_frustums_virtual_apex() {
    const HALF: f64 = 2.5;
    let tilt = Affine3::rotation_about_axis(Point3::new(0.0, APEX_Y, 0.0), Vec3::unit_x(), 0.5);
    for (stance, (x0, y0)) in [("touch", (0.53, 1.4)), ("node", (1.0, 1.7))] {
        let rho = f64::hypot(x0, y0 - APEX_Y);
        let rod_at_rest = tilt
            * Affine3::translation(Vec3::new(x0, y0, 0.0))
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0);
        let rod_truth = || Solid::Revolved {
            y0: -HALF,
            y1: HALF,
            r0: rho,
            k: 0.0,
            window: None,
        };
        let (vi, err) = {
            let (f, r) = (frustum_truth(), rod_truth().posed(rod_at_rest));
            grid_shared(&|q| f.depth(q), &|q| r.depth(q))
        };
        for (where_, pose) in poses() {
            let f = posed(
                revolved(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)]),
                &pose,
                "F",
            );
            let rod = posed(
                topo::transform_rigid(
                    &crate::common::cavity::rod(Point2::new(x0, y0), rho, -HALF, HALF),
                    &geom_core::test_support::rigid(&tilt, Tol::witness()),
                )
                .unwrap(),
                &pose,
                "the rod",
            );
            let (sf, sr) = (
                frustum_truth().posed(pose),
                rod_truth().posed(pose * rod_at_rest),
            );
            every_op_builds(
                &format!("P2 the oblique rod ({stance}), {where_}"),
                (&f, &|q| sf.depth(q)),
                (&rod, &|q| sr.depth(q)),
                (frustum_volume(), PI * rho * rho * 2.0 * HALF, vi),
                (&pose, (10.0 * err).max(4e-3)),
            );
        }
    }
}

/// P3: `F` against balls through its virtual apex the PR's row does not
/// try: one whose tangent plane there is a touch's (`32°` off the axis)
/// and one whose is a node's (`74.5°`).
fn p3_balls_through_a_frustums_virtual_apex() {
    let tol = Tol::witness();
    for (stance, centre) in [
        ("touch", Vec3::new(0.3, 1.2, -0.4)),
        ("node", Vec3::new(0.85, 1.75, 0.3)),
    ] {
        let radius = (Point3::origin() + centre - Point3::new(0.0, APEX_Y, 0.0)).norm();
        let annulus = |z: f64| (0.0..=1.0).contains(&z).then(|| (0.0, fr(z)));
        let (vi, err) = ball_in_revolved(
            radius,
            (centre.x.hypot(centre.z), centre.y),
            (annulus, &[0.0, 1.0]),
            20_000,
        );
        for (where_, pose) in poses() {
            let f = posed(
                revolved(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)]),
                &pose,
                "F",
            );
            let ball = posed(ball_poled_z(radius, centre, tol), &pose, "the ball");
            let at = pose.transform_point(Point3::origin() + centre);
            let sf = frustum_truth().posed(pose);
            every_op_builds(
                &format!("P3 the ball ({stance}), {where_}"),
                (&f, &|q| sf.depth(q)),
                (&ball, &move |q: Point3<f64>| radius - (q - at).norm()),
                (frustum_volume(), 4.0 * PI * radius.powi(3) / 3.0, vi),
                (&pose, 10.0 * err),
            );
        }
    }
}

/// P4: two faces on one cone carrier, the apex held: `F` with a neck of
/// radius `0.2` from `y = 1` to `1.6` and the cone's tip above it to the
/// apex `(0, 2, 0)`, against a ball through the apex whose tangent plane
/// there is a node's (`69.5°`), and a touch's (`41.9°`).
fn p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex() {
    let tol = Tol::witness();
    let meridian = [
        (0.0, 0.0),
        (1.0, 0.0),
        (0.5, 1.0),
        (0.2, 1.0),
        (0.2, 1.6),
        (0.0, 2.0),
    ];
    let v_body = frustum_volume() + PI * 0.04 * 0.6 + PI * 0.04 * 0.4 / 3.0;
    let truth = || {
        Solid::Lumps(vec![
            frustum_truth(),
            Solid::Revolved {
                y0: 1.0,
                y1: 1.6,
                r0: 0.2,
                k: 0.0,
                window: None,
            },
            Solid::Revolved {
                y0: 1.6,
                y1: 2.0,
                r0: 0.2,
                k: -0.5,
                window: None,
            },
        ])
    };
    let profile = |y: f64| match y {
        y if (0.0..=1.0).contains(&y) => Some((0.0, fr(y))),
        y if (1.0..=1.6).contains(&y) => Some((0.0, 0.2)),
        y if (1.6..=2.0).contains(&y) => Some((0.0, fr(y))),
        _ => None,
    };
    for (stance, centre) in [
        ("node", Vec3::new(0.8, 1.7, 0.1)),
        ("touch", Vec3::new(0.5, 1.4, 0.2)),
    ] {
        let radius = (Point3::origin() + centre - Point3::new(0.0, APEX_Y, 0.0)).norm();
        let (vi, err) = ball_in_revolved(
            radius,
            (centre.x.hypot(centre.z), centre.y),
            (profile, &[0.0, 1.0, 1.6, 2.0]),
            20_000,
        );
        for (where_, pose) in poses() {
            let body = posed(revolved(&meridian), &pose, "the necked cone");
            let ball = posed(ball_poled_z(radius, centre, tol), &pose, "the ball");
            let at = pose.transform_point(Point3::origin() + centre);
            let st = truth().posed(pose);
            every_op_builds(
                &format!("P4 the ball ({stance}), {where_}"),
                (&body, &|q| st.depth(q)),
                (&ball, &move |q: Point3<f64>| radius - (q - at).norm()),
                (v_body, 4.0 * PI * radius.powi(3) / 3.0, vi),
                (&pose, 10.0 * err),
            );
        }
    }
}

// ---- generated wrappers ----
#[test]
fn review_12227b_r1_m0_fr_rod() {
    mutant(0);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m0_fr_ball() {
    mutant(0);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m0_touch() {
    mutant(0);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m0_touch_turned() {
    mutant(0);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m0_conecone() {
    mutant(0);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m0_ball_apex() {
    mutant(0);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m0_node_ball() {
    mutant(0);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m0_node_ball_moved() {
    mutant(0);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_moved_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m0_node_rod() {
    mutant(0);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m0_base_rim() {
    mutant(0);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m0_two_cones() {
    mutant(0);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order();
}
#[test]
fn review_12227b_r1_m0_cone_ball() {
    mutant(0);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_cone_and_a_ball_off_its_axis_build_in_every_order();
}
#[test]
fn review_12227b_r1_e6_p1() {
    eps(1e-6);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_e6_p2() {
    eps(1e-6);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_e6_p3() {
    eps(1e-6);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_e6_p4() {
    eps(1e-6);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_e6_fr_rod() {
    eps(1e-6);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_e6_fr_ball() {
    eps(1e-6);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_e6_ball_apex() {
    eps(1e-6);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_e9_p1() {
    eps(1e-9);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_e9_p2() {
    eps(1e-9);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_e9_p3() {
    eps(1e-9);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_e9_p4() {
    eps(1e-9);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_e12_p1() {
    eps(1.37e-12);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_e12_p2() {
    eps(1.37e-12);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_e12_p3() {
    eps(1.37e-12);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_e12_p4() {
    eps(1.37e-12);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_e12_fr_rod() {
    eps(1.37e-12);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_e12_fr_ball() {
    eps(1.37e-12);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_e12_ball_apex() {
    eps(1.37e-12);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m1_fr_rod() {
    mutant(1);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m1_fr_ball() {
    mutant(1);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m1_touch() {
    mutant(1);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m1_touch_turned() {
    mutant(1);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m1_conecone() {
    mutant(1);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m1_ball_apex() {
    mutant(1);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m1_node_ball() {
    mutant(1);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m1_node_rod() {
    mutant(1);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m1_base_rim() {
    mutant(1);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m1_p1() {
    mutant(1);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m1_p2() {
    mutant(1);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m1_p3() {
    mutant(1);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m1_p4() {
    mutant(1);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m2_fr_rod() {
    mutant(2);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m2_fr_ball() {
    mutant(2);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m2_touch() {
    mutant(2);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m2_touch_turned() {
    mutant(2);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m2_conecone() {
    mutant(2);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m2_ball_apex() {
    mutant(2);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m2_node_ball() {
    mutant(2);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m2_node_rod() {
    mutant(2);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m2_base_rim() {
    mutant(2);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m2_p1() {
    mutant(2);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m2_p2() {
    mutant(2);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m2_p3() {
    mutant(2);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m2_p4() {
    mutant(2);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m3_fr_rod() {
    mutant(3);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m3_fr_ball() {
    mutant(3);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m3_touch() {
    mutant(3);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m3_touch_turned() {
    mutant(3);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m3_conecone() {
    mutant(3);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m3_ball_apex() {
    mutant(3);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m3_node_ball() {
    mutant(3);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m3_node_rod() {
    mutant(3);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m3_base_rim() {
    mutant(3);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m3_p1() {
    mutant(3);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m3_p2() {
    mutant(3);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m3_p3() {
    mutant(3);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m3_p4() {
    mutant(3);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m4_fr_rod() {
    mutant(4);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m4_fr_ball() {
    mutant(4);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m4_touch() {
    mutant(4);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m4_touch_turned() {
    mutant(4);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m4_conecone() {
    mutant(4);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m4_ball_apex() {
    mutant(4);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m4_node_ball() {
    mutant(4);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m4_node_rod() {
    mutant(4);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m4_base_rim() {
    mutant(4);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m4_p1() {
    mutant(4);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m4_p2() {
    mutant(4);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m4_p3() {
    mutant(4);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m4_p4() {
    mutant(4);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m5_fr_rod() {
    mutant(5);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m5_fr_ball() {
    mutant(5);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m5_touch() {
    mutant(5);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m5_touch_turned() {
    mutant(5);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m5_conecone() {
    mutant(5);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m5_ball_apex() {
    mutant(5);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m5_node_ball() {
    mutant(5);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m5_node_rod() {
    mutant(5);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m5_base_rim() {
    mutant(5);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m5_p1() {
    mutant(5);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m5_p2() {
    mutant(5);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m5_p3() {
    mutant(5);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m5_p4() {
    mutant(5);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m6_fr_rod() {
    mutant(6);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m6_fr_ball() {
    mutant(6);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m6_touch() {
    mutant(6);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m6_touch_turned() {
    mutant(6);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m6_conecone() {
    mutant(6);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m6_ball_apex() {
    mutant(6);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m6_node_ball() {
    mutant(6);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m6_node_rod() {
    mutant(6);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m6_base_rim() {
    mutant(6);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m6_p1() {
    mutant(6);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m6_p2() {
    mutant(6);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m6_p3() {
    mutant(6);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m6_p4() {
    mutant(6);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m6_node_ball_moved() {
    mutant(6);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_moved_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m7_fr_rod() {
    mutant(7);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m7_fr_ball() {
    mutant(7);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m7_touch() {
    mutant(7);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m7_touch_turned() {
    mutant(7);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m7_conecone() {
    mutant(7);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m7_ball_apex() {
    mutant(7);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m7_node_ball() {
    mutant(7);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m7_node_rod() {
    mutant(7);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m7_base_rim() {
    mutant(7);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m7_p1() {
    mutant(7);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m7_p2() {
    mutant(7);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m7_p3() {
    mutant(7);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m7_p4() {
    mutant(7);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m7_two_cones() {
    mutant(7);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order();
}
#[test]
fn review_12227b_r1_m7_cone_ball() {
    mutant(7);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_cone_and_a_ball_off_its_axis_build_in_every_order();
}
#[test]
fn review_12227b_r1_m8_fr_rod() {
    mutant(8);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m8_fr_ball() {
    mutant(8);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m8_touch() {
    mutant(8);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m8_touch_turned() {
    mutant(8);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m8_conecone() {
    mutant(8);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m8_ball_apex() {
    mutant(8);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m8_node_ball() {
    mutant(8);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m8_node_rod() {
    mutant(8);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m8_base_rim() {
    mutant(8);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m8_p1() {
    mutant(8);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m8_p2() {
    mutant(8);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m8_p3() {
    mutant(8);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m8_p4() {
    mutant(8);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m8_two_cones() {
    mutant(8);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order();
}
#[test]
fn review_12227b_r1_m8_cone_ball() {
    mutant(8);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_cone_and_a_ball_off_its_axis_build_in_every_order();
}
#[test]
fn review_12227b_r1_m9_fr_rod() {
    mutant(9);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m9_fr_ball() {
    mutant(9);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m9_touch() {
    mutant(9);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m9_touch_turned() {
    mutant(9);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m9_conecone() {
    mutant(9);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m9_ball_apex() {
    mutant(9);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m9_node_ball() {
    mutant(9);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m9_node_rod() {
    mutant(9);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m9_base_rim() {
    mutant(9);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m9_p1() {
    mutant(9);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m9_p2() {
    mutant(9);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m9_p3() {
    mutant(9);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m9_p4() {
    mutant(9);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m11_fr_rod() {
    mutant(11);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m11_fr_ball() {
    mutant(11);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m11_touch() {
    mutant(11);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m11_touch_turned() {
    mutant(11);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m11_conecone() {
    mutant(11);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m11_ball_apex() {
    mutant(11);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m11_node_ball() {
    mutant(11);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m11_node_rod() {
    mutant(11);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m11_base_rim() {
    mutant(11);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m11_p1() {
    mutant(11);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m11_p2() {
    mutant(11);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m11_p3() {
    mutant(11);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m11_p4() {
    mutant(11);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m12_fr_rod() {
    mutant(12);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m12_fr_ball() {
    mutant(12);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m12_touch() {
    mutant(12);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m12_touch_turned() {
    mutant(12);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m12_conecone() {
    mutant(12);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m12_ball_apex() {
    mutant(12);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m12_node_ball() {
    mutant(12);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m12_node_rod() {
    mutant(12);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m12_base_rim() {
    mutant(12);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m12_p1() {
    mutant(12);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m12_p2() {
    mutant(12);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m12_p3() {
    mutant(12);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m12_p4() {
    mutant(12);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m13_fr_rod() {
    mutant(13);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m13_fr_ball() {
    mutant(13);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m13_touch() {
    mutant(13);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m13_touch_turned() {
    mutant(13);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m13_conecone() {
    mutant(13);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m13_ball_apex() {
    mutant(13);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m13_node_ball() {
    mutant(13);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m13_node_rod() {
    mutant(13);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m13_base_rim() {
    mutant(13);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m13_p1() {
    mutant(13);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m13_p2() {
    mutant(13);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m13_p3() {
    mutant(13);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m13_p4() {
    mutant(13);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m14_fr_rod() {
    mutant(14);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m14_fr_ball() {
    mutant(14);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m14_touch() {
    mutant(14);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m14_touch_turned() {
    mutant(14);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m14_conecone() {
    mutant(14);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m14_ball_apex() {
    mutant(14);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m14_node_ball() {
    mutant(14);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m14_node_rod() {
    mutant(14);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m14_base_rim() {
    mutant(14);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m14_p1() {
    mutant(14);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m14_p2() {
    mutant(14);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m14_p3() {
    mutant(14);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m14_p4() {
    mutant(14);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m16_fr_rod() {
    mutant(16);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m16_fr_ball() {
    mutant(16);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m16_touch() {
    mutant(16);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m16_touch_turned() {
    mutant(16);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m16_conecone() {
    mutant(16);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m16_ball_apex() {
    mutant(16);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m16_node_ball() {
    mutant(16);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m16_node_rod() {
    mutant(16);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m16_base_rim() {
    mutant(16);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m16_p1() {
    mutant(16);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m16_p2() {
    mutant(16);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m16_p3() {
    mutant(16);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m16_p4() {
    mutant(16);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m17_fr_rod() {
    mutant(17);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m17_fr_ball() {
    mutant(17);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m17_touch() {
    mutant(17);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m17_touch_turned() {
    mutant(17);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m17_conecone() {
    mutant(17);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m17_ball_apex() {
    mutant(17);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m17_node_ball() {
    mutant(17);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m17_node_rod() {
    mutant(17);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m17_base_rim() {
    mutant(17);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m17_p1() {
    mutant(17);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m17_p2() {
    mutant(17);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m17_p3() {
    mutant(17);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m17_p4() {
    mutant(17);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m18_fr_rod() {
    mutant(18);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m18_fr_ball() {
    mutant(18);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m18_touch() {
    mutant(18);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m18_touch_turned() {
    mutant(18);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m18_conecone() {
    mutant(18);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m18_ball_apex() {
    mutant(18);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m18_node_ball() {
    mutant(18);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m18_node_rod() {
    mutant(18);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m18_base_rim() {
    mutant(18);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m18_p1() {
    mutant(18);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m18_p2() {
    mutant(18);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m18_p3() {
    mutant(18);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m18_p4() {
    mutant(18);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m19_fr_rod() {
    mutant(19);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m19_fr_ball() {
    mutant(19);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m19_touch() {
    mutant(19);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m19_touch_turned() {
    mutant(19);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m19_conecone() {
    mutant(19);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m19_ball_apex() {
    mutant(19);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m19_node_ball() {
    mutant(19);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m19_node_rod() {
    mutant(19);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m19_base_rim() {
    mutant(19);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m19_p1() {
    mutant(19);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m19_p2() {
    mutant(19);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m19_p3() {
    mutant(19);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m19_p4() {
    mutant(19);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m20_fr_rod() {
    mutant(20);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m20_fr_ball() {
    mutant(20);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m20_touch() {
    mutant(20);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m20_touch_turned() {
    mutant(20);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m20_conecone() {
    mutant(20);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m20_ball_apex() {
    mutant(20);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m20_node_ball() {
    mutant(20);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m20_node_rod() {
    mutant(20);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m20_base_rim() {
    mutant(20);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m20_p1() {
    mutant(20);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m20_p2() {
    mutant(20);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m20_p3() {
    mutant(20);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m20_p4() {
    mutant(20);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m20_two_cones() {
    mutant(20);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order();
}
#[test]
fn review_12227b_r1_m20_cone_ball() {
    mutant(20);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_cone_and_a_ball_off_its_axis_build_in_every_order();
}
#[test]
fn review_12227b_r1_m21_fr_rod() {
    mutant(21);
    crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m21_fr_ball() {
    mutant(21);
    crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op();
}
#[test]
fn review_12227b_r1_m21_touch() {
    mutant(21);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m21_touch_turned() {
    mutant(21);
    crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall();
}
#[test]
fn review_12227b_r1_m21_conecone() {
    mutant(21);
    crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op();
}
#[test]
fn review_12227b_r1_m21_ball_apex() {
    mutant(21);
    crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it(
    );
}
#[test]
fn review_12227b_r1_m21_node_ball() {
    mutant(21);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m21_node_rod() {
    mutant(21);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order();
}
#[test]
fn review_12227b_r1_m21_base_rim() {
    mutant(21);
    crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band();
}
#[test]
fn review_12227b_r1_m21_p1() {
    mutant(21);
    p1_a_cone_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m21_p2() {
    mutant(21);
    p2_an_oblique_rod_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m21_p3() {
    mutant(21);
    p3_balls_through_a_frustums_virtual_apex();
}
#[test]
fn review_12227b_r1_m21_p4() {
    mutant(21);
    p4_two_faces_on_one_carrier_and_a_ball_through_the_held_apex();
}
#[test]
fn review_12227b_r1_m21_two_cones() {
    mutant(21);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order();
}
#[test]
fn review_12227b_r1_m21_cone_ball() {
    mutant(21);
    crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_cone_and_a_ball_off_its_axis_build_in_every_order();
}
