//! Reviewer probes for PR 12227 (r2). Each `p_*` test reports and always
//! fails, so its report shows in the log; each `mut_*` test runs a named
//! row under a mutant switch and is expected to fail.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common::{axis_y, validated};
use core::fmt::Write as _;
use core::sync::atomic::Ordering;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{ball_poled_z, finished};
use sweep::{Revolution, revolve};
use topo::{AtRestBody, Body, BooleanResult};

fn flags(bits: u32) {
    geom_brep::pair_section::PROBE_FLAGS.store(bits, Ordering::Relaxed);
}

fn eps(e: Option<f64>) {
    if let Some(e) = e {
        geom_core::tolerance::Tolerance::init(geom_core::tolerance::Tolerance::with_eps(e))
            .expect("the first commitment of this process");
    }
}

fn turned() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.3, -0.2, 0.1))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, -2.0, 0.5).normalize(), 0.7)
}

fn posed(body: Body<f64>, pose: &Affine3<f64>, what: &str) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        what,
        topo::transform_rigid(&body, &geom_core::test_support::rigid(pose, tol)).unwrap(),
        tol,
    )
}

/// The solid of revolution of the polygon `poly` about `y`.
fn revolved(poly: &[(f64, f64)]) -> Body<f64> {
    let tol = Tol::witness();
    let meridian = ProfileLoop::polygon(poly.iter().map(|&(x, y)| Point2::new(x, y)));
    let mut body = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    body
}

/// The full cone: apex `(0, 2, 0)`, base radius 1 at `y = 0`.
fn cone_k() -> Body<f64> {
    revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, 2.0)])
}

/// The frustum of the PR's rows: the same cone from `y = 0` to `y = 1`.
fn frustum_f() -> Body<f64> {
    revolved(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)])
}

fn outcome(r: &Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    let tol = Tol::witness();
    match r {
        Ok(BooleanResult::Empty) => "Empty".to_owned(),
        Ok(BooleanResult::Body(bb)) => {
            let v = topo::test_support::pinned_volume("probe", &bb.body, tol).volume;
            let tier3 = match topo::validate_geometric(&bb.body, tol) {
                Ok(()) => "tier3 ok".to_owned(),
                Err(e) => format!("TIER3 RED {} errors", e.len()),
            };
            format!("Body {:?} volume {v:.12} {tier3}", bb.kind)
        }
        Err(e) => {
            let s = format!("{e:?}");
            format!("REFUSED {}", s.chars().take(260).collect::<String>())
        }
    }
}

fn every_op(out: &mut String, label: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    let tol = Tol::witness();
    let runs = [
        ("A ∪ B", topo::union(a, b, tol)),
        ("B ∪ A", topo::union(b, a, tol)),
        ("A ∩ B", topo::intersect(a, b, tol)),
        ("B ∩ A", topo::intersect(b, a, tol)),
        ("A ∖ B", topo::subtract(a, b, tol)),
        ("B ∖ A", topo::subtract(b, a, tol)),
    ];
    for (op, r) in &runs {
        writeln!(out, "{label} | {op} | {}", outcome(r)).unwrap();
    }
}

fn poses() -> [(&'static str, Affine3<f64>); 2] {
    [("axes", Affine3::identity()), ("turned", turned())]
}

/// S1: the full cone (its apex held by its face) and a rod whose wall's
/// surface runs through the apex while the rod's wall face stands `z0`
/// clear of it along the rod (the rod starts at `z = z0`).
fn s1(out: &mut String) {
    for (form, (x0, y0)) in [("node", (1.0, 1.7)), ("touch", (0.53, 1.4))] {
        let rho = f64::hypot(x0, y0 - 2.0);
        for z0 in [0.01, 0.03, 0.25] {
            for (where_, pose) in poses() {
                let k = posed(cone_k(), &pose, "the cone");
                let rod = posed(
                    crate::common::cavity::rod(Point2::new(x0, y0), rho, z0, 1.5),
                    &pose,
                    "the rod",
                );
                every_op(out, &format!("S1 {form} z0 {z0} {where_}"), &k, &rod);
            }
        }
    }
}

/// S1b: the full cone and the full-length rod through its apex (the PR's
/// frustum rods, against the cone that holds the apex).
fn s1b(out: &mut String) {
    for (form, (x0, y0)) in [("node", (1.0, 1.7)), ("touch", (0.53, 1.4))] {
        let rho = f64::hypot(x0, y0 - 2.0);
        for (where_, pose) in poses() {
            let k = posed(cone_k(), &pose, "the cone");
            let rod = posed(
                crate::common::cavity::rod(Point2::new(x0, y0), rho, -1.5, 1.5),
                &pose,
                "the rod",
            );
            every_op(out, &format!("S1b {form} {where_}"), &k, &rod);
        }
    }
}

/// A cone of base radius `r` and height `h`, its apex at `apex`, its
/// axis (apex to base) along `d` (unit).
fn cone_at(r: f64, h: f64, apex: Point3<f64>, d: Vec3<f64>) -> Affine3<f64> {
    let _ = r;
    let down = Vec3::new(0.0, -1.0, 0.0);
    let w = down.cross(d).normalize();
    let angle = down.dot(d).clamp(-1.0, 1.0).acos();
    let rot = Affine3::rotation_about_axis(Point3::origin(), w, angle);
    let at = rot.transform_point(Point3::new(0.0, h, 0.0));
    Affine3::translation(apex - at) * rot
}

/// S2: the frustum `F` and a cone `B` whose surface runs through `F`'s
/// virtual apex `(0, 2, 0)`; and `B` against the full cone, which holds it.
fn s2(out: &mut String) {
    let p = Point3::new(0.0, 2.0, 0.0);
    let (r, h) = (1.2_f64, 1.5_f64);
    let beta = (r / h).atan();
    for (name, apex_b, toward) in [
        ("b1", Point3::new(1.4, 1.9, 0.2), Vec3::new(0.0, -1.0, 0.0)),
        (
            "b2",
            Point3::new(0.9, 2.6, -0.3),
            Vec3::new(-0.3, -1.0, 0.2),
        ),
    ] {
        let u = (p - apex_b).normalize();
        let v = (toward - u * toward.dot(u)).normalize();
        let d = u * beta.cos() + v * beta.sin();
        let place = cone_at(r, h, apex_b, d);
        let on = (p - apex_b).dot(d) / (p - apex_b).norm() - beta.cos();
        writeln!(
            out,
            "S2 {name}: F's apex on B's surface, residual {on:e}; its distance from B's apex {} (B's slant {})",
            (p - apex_b).norm(),
            r.hypot(h)
        )
        .unwrap();
        for (where_, pose) in poses() {
            let b = posed(
                revolved(&[(0.0, 0.0), (r, 0.0), (0.0, h)]),
                &(pose * place),
                "the cone B",
            );
            let f = posed(frustum_f(), &pose, "the frustum");
            every_op(out, &format!("S2 {name} F×B {where_}"), &f, &b);
            let k = posed(cone_k(), &pose, "the cone");
            every_op(out, &format!("S2 {name} K×B {where_}"), &k, &b);
        }
    }
}

/// S3: two faces on one cone carrier (the full cone less a slab across
/// its axis: a tip that holds the apex and a frustum), against a rod and a
/// ball through the apex.
fn s3(out: &mut String) {
    let tol = Tol::witness();
    let slab =
        crate::common::cavity::brick(Point3::new(-2.0, 0.8, -2.0), Point3::new(2.0, 1.2, 2.0));
    let two = crate::common::cavity::cut("slab", &cone_k(), &slab);
    for (where_, pose) in poses() {
        let k2 = posed(two.clone(), &pose, "the cone in two");
        for (form, (x0, y0)) in [("node", (1.0, 1.7)), ("touch", (0.53, 1.4))] {
            let rho = f64::hypot(x0, y0 - 2.0);
            let rod = posed(
                crate::common::cavity::rod(Point2::new(x0, y0), rho, -1.5, 1.5),
                &pose,
                "the rod",
            );
            every_op(out, &format!("S3 rod {form} {where_}"), &k2, &rod);
        }
        let centre = Vec3::new(0.6, 1.5, 0.2);
        let radius = (Point3::origin() + centre - Point3::new(0.0, 2.0, 0.0)).norm();
        let ball = posed(ball_poled_z(radius, centre, tol), &pose, "the ball");
        every_op(out, &format!("S3 ball {where_}"), &k2, &ball);
    }
}

/// S5: the full cone against a rod and a ball through its apex, each cut
/// back by a brick so that its curved face stands clear of the apex
/// across (the half `x ≤ 0.15` removed) while its extent along the
/// cone's axis still spans the apex's station.
fn s5(out: &mut String) {
    let tol = Tol::witness();
    let brick =
        crate::common::cavity::brick(Point3::new(-4.0, -4.0, -4.0), Point3::new(0.15, 4.0, 4.0));
    let (x0, y0) = (1.0, 1.7);
    let rho = f64::hypot(x0, y0 - 2.0);
    let rod = crate::common::cavity::cut(
        "rod",
        &crate::common::cavity::rod(Point2::new(x0, y0), rho, -1.5, 1.5),
        &brick,
    );
    let centre = Vec3::new(0.6, 1.5, 0.2);
    let radius = (Point3::origin() + centre - Point3::new(0.0, 2.0, 0.0)).norm();
    let ball = crate::common::cavity::cut("ball", &ball_poled_z(radius, centre, tol), &brick);
    for (where_, pose) in poses() {
        let k = posed(cone_k(), &pose, "the cone");
        let rod = posed(rod.clone(), &pose, "the cut rod");
        every_op(out, &format!("S5 cut rod (node) {where_}"), &k, &rod);
        let ball = posed(ball.clone(), &pose, "the cut ball");
        every_op(out, &format!("S5 cut ball {where_}"), &k, &ball);
    }
}

fn report(bits: u32, e: Option<f64>, scenario: fn(&mut String)) {
    flags(bits);
    eps(e);
    let mut out = String::new();
    writeln!(out, "flags {bits} eps {:e}", Tol::witness().eps()).unwrap();
    scenario(&mut out);
    panic!("PROBE REPORT\n{out}");
}

macro_rules! probes {
    ($($name:ident: $bits:expr, $eps:expr, $scenario:ident;)*) => {
        $(#[test]
        fn $name() {
            report($bits, $eps, $scenario);
        })*
    };
}

const LEAST: f64 = 1.37e-12;

probes! {
    p_s1_head_default: 0, None, s1;
    p_s1_main_default: 3, None, s1;
    p_s1_head_1e6: 0, Some(1e-6), s1;
    p_s1_main_1e6: 3, Some(1e-6), s1;
    p_s1_head_least: 0, Some(LEAST), s1;
    p_s1_main_least: 3, Some(LEAST), s1;
    p_s1b_head_default: 0, None, s1b;
    p_s1b_main_default: 3, None, s1b;
    p_s1b_head_1e6: 0, Some(1e-6), s1b;
    p_s1b_main_1e6: 3, Some(1e-6), s1b;
    p_s1b_head_least: 0, Some(LEAST), s1b;
    p_s1b_main_least: 3, Some(LEAST), s1b;
    p_s2_head_default: 0, None, s2;
    p_s2_main_default: 3, None, s2;
    p_s2_head_1e6: 0, Some(1e-6), s2;
    p_s2_main_1e6: 3, Some(1e-6), s2;
    p_s2_head_least: 0, Some(LEAST), s2;
    p_s2_main_least: 3, Some(LEAST), s2;
    p_s3_head_default: 0, None, s3;
    p_s3_main_default: 3, None, s3;
    p_s3_head_1e6: 0, Some(1e-6), s3;
    p_s3_main_1e6: 3, Some(1e-6), s3;
    p_s3_head_least: 0, Some(LEAST), s3;
    p_s3_main_least: 3, Some(LEAST), s3;
    p_s5_head_default: 0, None, s5;
    p_s5_main_default: 3, None, s5;
    p_s5_head_1e6: 0, Some(1e-6), s5;
    p_s5_main_1e6: 3, Some(1e-6), s5;
    p_s5_head_least: 0, Some(LEAST), s5;
    p_s5_main_least: 3, Some(LEAST), s5;
}

macro_rules! mutants {
    ($($name:ident: $bits:expr, $row:path;)*) => {
        $(#[test]
        fn $name() {
            flags($bits);
            $row();
        })*
    };
}

mutants! {
    mut_cone_ruled_operation__rod_frustum: 1, crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    mut_cone_sphere_ball__ball_frustum: 2, crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    mut_cone_sphere_ball__ball_beside_apex: 2, crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it;
    mut_cover_as_ball__touch: 4, crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall;
    mut_cover_as_ball__touch_turned: 4, crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall;
    mut_cover_as_ball__ball_frustum: 4, crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    mut_cover_as_ball__rod_frustum_unnamed: 4, crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    mut_cover_as_ball__cone_cone_named_green: 4, crate::a_closed_conic_in_the_partners_face::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op;
    mut_apex_regardless__ball_frustum: 8, crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    mut_apex_regardless__rod_frustum_unnamed: 8, crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    mut_no_window_sweep__touch: 16, crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall;
    mut_no_window_sweep__touch_turned: 16, crate::a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall;
    mut_no_window_sweep__ball_frustum: 16, crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    mut_no_window_sweep__ball_beside_apex: 16, crate::the_two_implicit_faces_asked_first::a_ball_at_a_cones_apex_builds_over_it_and_beside_it;
    mut_march_no_window__rod_frustum: 32, crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    mut_march_no_window__ball_frustum: 32, crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    mut_coverage_no_window__rod_frustum: 64, crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    mut_coverage_no_window__ball_frustum: 64, crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    mut_coverage_no_window__two_cones: 64, crate::a_cone_with_a_ball_or_a_cone_in_every_order::two_cones_in_general_pose_build_in_every_order;
    mut_node_keeps_window__ball_apex: 128, crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order;
    mut_node_keeps_window__ball_moved_apex: 128, crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_moved_cones_apex_builds_in_every_order;
    mut_node_keeps_window__rod_or_cone_apex: 128, crate::a_cone_with_a_ball_or_a_cone_in_every_order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order;
    mut_holds_ignores_ball__rod_frustum: 512, crate::a_partner_through_a_frustums_virtual_apex::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    mut_holds_ignores_ball__ball_frustum: 512, crate::a_partner_through_a_frustums_virtual_apex::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    mut_window_both_ends__base_rim: 256, crate::a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band;
}
