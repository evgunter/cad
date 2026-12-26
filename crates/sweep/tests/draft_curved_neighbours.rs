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

use geom_core::{Interval, Point2, Point3, Tol, Vec3};
use sweep::blend::build::fillet_edges;
use sweep::test_support::{ball_poled, ball_poled_z_at, extruded, finished, sketch_from_axes};
use topo::{Body, DraftError, FaceKey, NeighbourLimit, draft_faces};

use super::draft_plane_walls::{
    DEG, Done, Lane, TWO, at_rest, block, block_volume, facing, from_level, keys, less, rect, slab,
    tol, upright, volume_is,
};

/// The round bar of radius `r` whose axis runs from `from` to `to`.
fn bar<T: Lane>(from: [f64; 3], to: [f64; 3], r: f64) -> Body<T> {
    let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
    let along = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let length = along.iter().map(|x| x * x).sum::<f64>().sqrt();
    let across = if along[1] == 0.0 {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = v(across);
    let w = v(along);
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
    let out = topo::unite(&base, &more, tol()).expect("the fixture's union succeeds");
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
        let c = Vec3::new(x, 1.5, h).map(T::from_f64);
        let body = less(block::<T>(), ball_poled_z_at(T::from_f64(r), c, tol()));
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
