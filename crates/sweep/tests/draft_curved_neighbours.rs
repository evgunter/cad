//! **`topo::draft_faces` on a wall that crosses a curved face which
//! holds** (`docs/DRAFT-DESIGN.md`): holes and pockets through the wall,
//! and bosses on it.
//!
//! The closed forms read nothing the door computes. A cylinder between
//! two planes that each cut it right across holds `πr²` times the length
//! of its axis between them, whatever the planes' leans, so a hole or a
//! boss is read off the one point where its axis meets the turned wall. A
//! ball holds the cap on one side of the wall, a cone the oblique cone
//! under it, and a feature with a centre of symmetry on the pivot line
//! has half of it on each side.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point2, Point3, Vec3};
use sweep::test_support::{
    ball_poled_y, extruded, finished, lofted_cylinder, revolved_about_y_at, sketch_from_axes,
};
use topo::{Body, DraftError, FaceKey, draft_faces};

use super::draft_plane_walls::{
    DEG, Done, Lane, TWO, at_rest, block, block_volume, facing, from_level, keys, less, normal_of,
    rect, slab, tol, upright,
};

/// The round bar of radius `r` whose axis runs from `from` to `to`.
fn bar<T: Lane>(from: [f64; 3], to: [f64; 3], r: f64) -> Body<T> {
    let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
    let along = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let length = along.iter().map(|x| x * x).sum::<f64>().sqrt();
    let w = v(along);
    // Any direction across the axis.
    let u = w.cross(v(if along[1] == 0.0 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    }));
    let circle = vec![
        (Point2::new(T::from_f64(-r), T::zero()), T::one()),
        (Point2::new(T::from_f64(r), T::zero()), T::one()),
    ];
    extruded(
        sketch_from_axes(
            Point3::new(from[0], from[1], from[2]).map(T::from_f64),
            u,
            w.cross(u),
            tol(),
        ),
        vec![profile::test_support::bulge_loop(circle)],
        T::from_f64(length),
        tol(),
    )
}

fn with<T: Lane>(base: Body<T>, more: Body<T>) -> Body<T> {
    let (base, more) = (
        finished("the base", base, tol()),
        finished("the boss", more, tol()),
    );
    let out = topo::union(&base, &more, tol()).expect("the fixture's union succeeds");
    let body: &Body<T> = &out.body().expect("a union holds material").body;
    body.clone()
}

/// The block's `x = 4` wall, and its `x = 0` one.
fn ends<T: Lane>(body: &Body<T>) -> [FaceKey; 2] {
    [
        facing(body, [1.0, 0.0, 0.0], [4.0, 0.1, 0.1]),
        facing(body, [-1.0, 0.0, 0.0], [0.0, 0.1, 0.1]),
    ]
}

/// The body's volume holds `want`. A face that an ellipse bounds is
/// integrated in cells, so the bracket is wider than a box's.
#[track_caller]
fn volume_is<T: Lane>(body: &Done<T>, want: f64) {
    let v = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the drafted body measures")
        .enclosure
        .volume_bracket();
    let (lo, hi) = (v.lo() - 1e-10, v.hi() + 1e-10);
    assert!(
        lo <= want && want <= hi && hi - lo <= 1e-4,
        "volume [{lo}, {hi}], closed form {want}"
    );
}

/// Drafts `walls` and holds the result to `want` and the operand's keys.
#[track_caller]
fn drafts_to<T: Lane>(body: Body<T>, walls: &[FaceKey], z0: f64, angle: f64, want: f64) -> Done<T> {
    let operand = at_rest(body);
    let out = draft_faces(&operand, walls, from_level(z0, angle), tol())
        .unwrap_or_else(|e| panic!("z0 = {z0}, {angle}: {e}\n{e:?}"));
    volume_is::<T>(&out.body, want);
    assert_eq!(keys::<T>(&operand), keys::<T>(&out.body));
    out.body
}

/// What drafting `n` of the block's end walls takes off it.
fn off_the_ends(n: f64, z0: f64, angle: f64) -> f64 {
    // ∫₀² (z − z₀) dz over the 3 across.
    n * 3.0 * angle.tan() * (2.0 - 2.0 * z0)
}

/// A level hole of radius 0.5 through both end walls, one of them drafted
/// and then both.
fn a_hole_through<T: Lane>() {
    let r = 0.5;
    for (z0, h, angle) in [(0.0, 1.0, TWO), (1.4, 0.9, 10.0 * DEG), (2.0, 1.0, -TWO)] {
        let body = less(block::<T>(), bar([-1.0, 1.5, h], [5.0, 1.5, h], r));
        let walls = ends(&body);
        for n in [1, 2] {
            let lean = n as f64;
            let hole = PI * r * r * (4.0 - lean * (h - z0) * angle.tan());
            let want = 24.0 - off_the_ends(lean, z0, angle) - hole;
            drafts_to(body.clone(), &walls[..n], z0, angle, want);
        }
    }
}

#[test]
fn a_hole_through_one_wall_and_two_matches_its_closed_form() {
    a_hole_through::<f64>();
}

#[test]
fn a_hole_through_one_wall_and_two_matches_its_closed_form_at_interval() {
    a_hole_through::<Interval>();
}

/// Every upright wall of the bored block, the ends crossed by the hole
/// and the sides not.
#[test]
fn a_hole_through_a_block_drafted_all_round() {
    let body = less(block::<f64>(), bar([-1.0, 1.5, 1.0], [5.0, 1.5, 1.0], 0.5));
    let walls = upright(&body);
    let hole = PI * 0.25 * (4.0 - 2.0 * TWO.tan());
    drafts_to(body, &walls, 0.0, TWO, block_volume(0.0, TWO) - hole);
}

/// A hole that is not square to the pull: its axis climbs `slope` along
/// `x` and runs aside by `aside`.
fn a_leaning_hole<T: Lane>() {
    let r = 0.3;
    for (slope, aside) in [(0.2, 0.0), (0.1, 0.15)] {
        let at = |x: f64| [x, 1.5 + aside * (x - 2.0), 1.0 + slope * (x - 2.0)];
        let body = less(block::<T>(), bar(at(-1.0), at(5.0), r));
        let walls = ends(&body);
        let t = (5.0 * DEG).tan();
        // The axis meets x = 4 − z·t where x·(1 + slope·t) is
        // 4 − t·(1 − 2·slope).
        let x = (4.0 - t * (1.0 - 2.0 * slope)) / (1.0 + slope * t);
        let hole = PI * r * r * x * (1.0 + slope * slope + aside * aside).sqrt();
        let want = 24.0 - off_the_ends(1.0, 0.0, 5.0 * DEG) - hole;
        drafts_to(body, &walls[..1], 0.0, 5.0 * DEG, want);
    }
}

#[test]
fn a_hole_askew_to_the_pull_matches_its_closed_form() {
    a_leaning_hole::<f64>();
}

#[test]
fn a_hole_askew_to_the_pull_matches_its_closed_form_at_interval() {
    a_leaning_hole::<Interval>();
}

/// A blind round pocket in the wall and a round boss on it, which stops
/// 1 outside the block.
fn a_pocket_and_a_boss<T: Lane>() {
    let r = 0.4;
    let (h, angle) = (1.2, 6.0 * DEG);
    for z0 in [0.0, 1.0] {
        let wall_at = 4.0 - (h - z0) * angle.tan();
        let plain = 24.0 - off_the_ends(1.0, z0, angle);
        let pocket = less(block::<T>(), bar([3.0, 1.5, h], [5.0, 1.5, h], r));
        let wall = ends(&pocket)[0];
        drafts_to(
            pocket,
            &[wall],
            z0,
            angle,
            plain - PI * r * r * (wall_at - 3.0),
        );
        let boss = with(block::<T>(), bar([3.0, 1.5, h], [5.0, 1.5, h], r));
        let wall = ends(&boss)[0];
        drafts_to(
            boss,
            &[wall],
            z0,
            angle,
            plain + PI * r * r * (5.0 - wall_at),
        );
    }
}

#[test]
fn a_pocket_and_a_boss_match_their_closed_forms() {
    a_pocket_and_a_boss::<f64>();
}

#[test]
fn a_pocket_and_a_boss_match_their_closed_forms_at_interval() {
    a_pocket_and_a_boss::<Interval>();
}

/// A ball-shaped dimple in the wall, its centre on the wall and off it.
fn a_dimple<T: Lane>() {
    let r = 0.5;
    for (x, h) in [(4.0, 1.0), (4.2, 1.1)] {
        // Its poles are off the wall, along the wall's normal.
        let ball = ball_poled_y(T::from_f64(r), Vec3::zero(), tol());
        let body = less(block::<T>(), along_x(&ball, [x, 1.5, h]));
        let wall = ends(&body)[0];
        let angle = 5.0 * DEG;
        // How far the centre stands outside the turned wall, which leans
        // about z = 1.
        let d = (x - 4.0) * angle.cos() + (h - 1.0) * angle.sin();
        let cap = PI * (r - d).powi(2) * (2.0 * r + d) / 3.0;
        drafts_to(body, &[wall], 1.0, angle, 24.0 - cap);
    }
}

#[test]
fn a_dimple_matches_its_cap() {
    a_dimple::<f64>();
}

#[test]
fn a_dimple_matches_its_cap_at_interval() {
    a_dimple::<Interval>();
}

/// `body`, built about the `y` axis at the origin, with that axis turned
/// onto `x` and the origin moved to `to`.
fn along_x<T: Lane>(body: &Body<T>, to: [f64; 3]) -> Body<T> {
    let zero = || Point3::new(T::zero(), T::zero(), T::zero());
    let turn = geom_core::Affine3::rotation_about_axis(
        zero(),
        Vec3::unit_z(),
        T::from_f64(-core::f64::consts::FRAC_PI_2),
    );
    let turned =
        topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let by = Vec3::new(to[0], to[1], to[2]).map(T::from_f64);
    topo::transform_rigid(&turned, &geom_core::RigidMotion::translation(by).unwrap()).unwrap()
}

/// The cone with its apex 1 inside the `x = 4` wall at mid height, opening
/// by `slope` to 1 outside it.
fn cone<T: Lane>(slope: f64) -> Body<T> {
    let at = |x: f64, y: f64| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero());
    let raw = revolved_about_y_at(
        vec![at(0.0, 0.0), at(2.0 * slope, 2.0), at(0.0, 2.0)],
        sweep::Revolution::Full,
        tol(),
    );
    along_x(&raw, [3.0, 1.5, 1.0])
}

/// A conical pocket, its axis square to the pull: the turned wall cuts it
/// in an ellipse.
fn a_conical_pocket<T: Lane>() {
    let slope: f64 = 0.5;
    let body = less(block::<T>(), cone(slope));
    let wall = ends(&body)[0];
    let angle = 6.0 * DEG;
    let t = angle.tan();
    for z0 in [1.0, 0.4] {
        // The wall crosses the axis `a` from the apex, and its trace on the
        // cone projects along the axis to an ellipse.
        let a = 1.0 - (1.0 - z0) * t;
        let across = PI * (slope * a).powi(2) / (1.0 - (slope * t).powi(2)).powf(1.5);
        let want = 24.0 - off_the_ends(1.0, z0, angle) - a * across / 3.0;
        drafts_to(body.clone(), &[wall], z0, angle, want);
    }
}

#[test]
fn a_conical_pocket_matches_its_closed_form() {
    a_conical_pocket::<f64>();
}

#[test]
fn a_conical_pocket_matches_its_closed_form_at_interval() {
    a_conical_pocket::<Interval>();
}

/// A ring let half into the wall, its axis square to the wall or along
/// it: its centre is on the pivot line, so the turned wall halves it.
fn a_ring_shaped_groove<T: Lane>() {
    let (big, small) = (0.6, 0.15);
    let circle = vec![
        (Point2::new(T::from_f64(big - small), T::zero()), T::one()),
        (Point2::new(T::from_f64(big + small), T::zero()), T::one()),
    ];
    let ring = revolved_about_y_at(circle, sweep::Revolution::Full, tol());
    let body = less(block::<T>(), along_x(&ring, [4.0, 1.5, 1.0]));
    // The groove leaves the wall in two faces, and they turn as one.
    let wall: Vec<FaceKey> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| normal_of(&body, f).is_some_and(|n| n[0] > 0.5))
        .collect();
    assert_eq!(wall.len(), 2);
    drafts_to(
        body,
        &wall,
        1.0,
        3.0 * DEG,
        24.0 - PI * PI * big * small * small,
    );
}

#[test]
fn a_ring_shaped_groove_matches_its_closed_form() {
    a_ring_shaped_groove::<f64>();
}

#[test]
fn a_ring_shaped_groove_matches_its_closed_form_at_interval() {
    a_ring_shaped_groove::<Interval>();
}

/// A round hole whose walls are splines, through a 4 cube.
#[test]
fn a_spline_walled_hole_matches_its_closed_form() {
    let raw = lofted_cylinder(6.0, tol());
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::unit_y(),
        core::f64::consts::FRAC_PI_2,
    );
    let raw = topo::transform_rigid(&raw, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let to = geom_core::RigidMotion::translation(Vec3::new(-1.0, 2.0, 2.0)).unwrap();
    let body = less(
        slab::<f64>(&[&rect((0.0, 4.0), (0.0, 4.0))], (0.0, 4.0)),
        topo::transform_rigid(&raw, &to).unwrap(),
    );
    let wall = ends(&body)[0];
    let angle = 3.0 * DEG;
    let want = 64.0 - 32.0 * angle.tan() - PI * (4.0 - 2.0 * angle.tan());
    drafts_to(body, &[wall], 0.0, angle, want);
}

// ---- What the draft refuses, before it writes anything. ----

/// The refusal of a draft of the block with a hole of radius `r` at
/// height `h` through its ends.
fn refused(h: f64, r: f64, z0: f64, angle: f64) -> (DraftError<f64>, FaceKey) {
    let body = less(block::<f64>(), bar([-1.0, 1.5, h], [5.0, 1.5, h], r));
    let wall = ends(&body)[0];
    let operand = at_rest(body);
    match draft_faces(&operand, &[wall], from_level(z0, angle), tol()) {
        Err(error) => (error, wall),
        Ok(_) => panic!("h = {h}, r = {r}, z0 = {z0}, {angle} drafts"),
    }
}

/// **A hole near the wall's edge**: the turned wall's end comes in to the
/// hole's own, and past it.
#[test]
fn a_blind_pocket_the_wall_passes_refuses() {
    // 0.2 deep, its floor at x = 3.8.
    let body = less(block::<f64>(), bar([3.8, 1.5, 1.5], [5.0, 1.5, 1.5], 0.3));
    let wall = ends(&body)[0];
    let operand = at_rest(body);
    for (angle, serves) in [(5.0, true), (6.5, false), (8.0, false), (12.0, false)] {
        let out = draft_faces(&operand, &[wall], from_level(0.0, angle * DEG), tol());
        eprintln!(
            "PROBE pocket {angle}: {:?}",
            out.as_ref()
                .map(|_| ())
                .map_err(|e| format!("{e} || {e:?}"))
        );
        assert_eq!(out.is_ok(), serves);
    }
}

#[test]
fn probe_refusals() {
    // The top edge of the wall slides in the top; the rim stays in the wall.
    let (e, _) = refused(1.0, 0.5, 0.0, 70.0 * DEG);
    eprintln!("PROBE steep hole: {e} || {e:?}");
    // A cone whose far side the turned wall runs along.
    for (slope, angle) in [
        (0.9, 48.0),
        (0.9, 50.0),
        (0.5, 20.0),
        (0.5, 30.0),
        (0.5, 64.0),
    ] {
        let body = less(block::<f64>(), cone(slope));
        let wall = ends(&body)[0];
        let operand = at_rest(body);
        let out = draft_faces(&operand, &[wall], from_level(1.0, angle * DEG), tol());
        eprintln!(
            "PROBE cone {slope} {angle}: {:?}",
            out.map(|_| ()).map_err(|e| format!("{e} || {e:?}"))
        );
    }
    // Two holes, one across the other inside the wall.
    let cross = less(
        less(block::<f64>(), bar([-1.0, 1.5, 0.6], [5.0, 1.5, 0.6], 0.3)),
        bar([3.5, 1.5, 0.3], [3.5, 1.5, 3.0], 0.25),
    );
    let wall = ends(&cross)[0];
    let operand = at_rest(cross);
    for angle in [5.0, 20.0, 30.0] {
        let out = draft_faces(&operand, &[wall], from_level(0.0, angle * DEG), tol());
        eprintln!(
            "PROBE cross {angle}: {:?}",
            out.map(|_| ()).map_err(|e| format!("{e} || {e:?}"))
        );
    }
}
