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
use topo::{Body, DraftError, DraftQuestion, FaceKey, NeighbourLimit, SectionVerdict, draft_faces};

use super::draft_plane_walls::{TWO, block_volume, keys, normal_of, upright};
use crate::common::draft_scene::{
    DEG, Done, Lane, at_rest, block, facing, from_level, less, rect, slab, tol,
};

/// The round bar of radius `r` whose axis runs from `from` to `to`.
pub(super) fn bar<T: Lane>(from: [f64; 3], to: [f64; 3], r: f64) -> Body<T> {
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

pub(super) fn with<T: Lane>(base: Body<T>, more: Body<T>) -> Body<T> {
    let (base, more) = (
        finished("the base", base, tol()),
        finished("the boss", more, tol()),
    );
    let out = topo::union(&base, &more, tol()).expect("the fixture's union succeeds");
    let body: &Body<T> = &out.body().expect("a union holds material").body;
    body.clone()
}

/// The block's `x = 4` wall, and its `x = 0` one.
pub(super) fn ends<T: Lane>(body: &Body<T>) -> [FaceKey; 2] {
    [
        facing(body, [1.0, 0.0, 0.0], [4.0, 0.1, 0.1]),
        facing(body, [-1.0, 0.0, 0.0], [0.0, 0.1, 0.1]),
    ]
}

/// The body's volume holds `want`. A face that an ellipse bounds is
/// integrated in cells, so the bracket is wider than a box's.
#[track_caller]
pub(super) fn volume_is<T: Lane>(body: &Done<T>, want: f64) {
    volume_within::<T>(body, want, 1e-4);
}

/// `body`'s volume is `want`, read no wider than `width`. Its bracket's own
/// width is handed back.
#[track_caller]
fn volume_within<T: Lane>(body: &Done<T>, want: f64, width: f64) -> f64 {
    let v = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the drafted body measures")
        .enclosure
        .volume_bracket();
    let (lo, hi) = (v.lo() - 1e-10, v.hi() + 1e-10);
    assert!(
        lo <= want && want <= hi && hi - lo <= width,
        "volume [{lo}, {hi}], closed form {want}, no wider than {width}"
    );
    hi - lo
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
pub(super) fn along_x<T: Lane>(body: &Body<T>, to: [f64; 3]) -> Body<T> {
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
    cone_at(slope, 1.0)
}

/// The same cone with its axis at the height `z`.
fn cone_at<T: Lane>(slope: f64, z: f64) -> Body<T> {
    let at = |x: f64, y: f64| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero());
    let raw = revolved_about_y_at(
        vec![at(0.0, 0.0), at(2.0 * slope, 2.0), at(0.0, 2.0)],
        sweep::Revolution::Full,
        tol(),
    );
    along_x(&raw, [3.0, 1.5, z])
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

/// The ring that the groove is cut with, and its two radii.
const RING: (f64, f64) = (0.6, 0.15);

fn ring_tool<T: Lane>() -> Body<T> {
    let (big, small) = RING;
    let circle = vec![
        (Point2::new(T::from_f64(big - small), T::zero()), T::one()),
        (Point2::new(T::from_f64(big + small), T::zero()), T::one()),
    ];
    let ring = revolved_about_y_at(circle, sweep::Revolution::Full, tol());
    along_x(&ring, [4.0, 1.5, 1.0])
}

/// A ring let half into the wall, its axis square to the wall or along
/// it: its centre is on the pivot line, so the turned wall halves it.
fn ring_grooved<T: Lane>() -> (Body<T>, Vec<FaceKey>, f64) {
    let (big, small) = RING;
    let body = less(block::<T>(), ring_tool());
    // The groove leaves the wall in two faces, and they turn as one.
    let wall: Vec<FaceKey> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| normal_of(&body, f).is_some_and(|n| n[0] > 0.5))
        .collect();
    assert_eq!(wall.len(), 2);
    let cut = PI * PI * big * small * small;
    (body, wall, 24.0 - cut)
}

/// The bracket of a volume that a traced edge bounds widens with ε
/// (`work/quad/the-volume-beside-a-traced-edge-widens-faster-than-eps.md`), so
/// this one is held to the part that drafting first and cutting after makes.
#[test]
fn a_ring_shaped_groove_matches_its_closed_form() {
    let (body, wall, want) = ring_grooved::<f64>();
    let operand = at_rest(body);
    let pull = || from_level(1.0, 3.0 * DEG);
    let out = draft_faces(&operand, &wall, pull(), tol()).unwrap();
    assert_eq!(keys::<f64>(&operand), keys::<f64>(&out.body));
    let plain = at_rest(block::<f64>());
    let first = draft_faces(&plain, &ends(&plain)[..1], pull(), tol()).unwrap();
    let first: &Body<f64> = &first.body;
    let cut_after = at_rest(less(first.clone(), ring_tool()));
    let width = volume_within(&cut_after, want, 0.1);
    volume_within(&out.body, want, 4.0 * width);
}

/// A tilted plane's section of a torus is traced, which only `f64` does.
#[test]
fn a_ring_shaped_groove_refuses_at_interval_by_the_scalar() {
    let (body, wall, _) = ring_grooved::<Interval>();
    let error = draft_faces(&at_rest(body), &wall, from_level(1.0, 3.0 * DEG), tol()).unwrap_err();
    assert!(
        matches!(
            error,
            DraftError::NeighbourUnserved {
                kind: geom::SurfaceKind::Torus,
                why: NeighbourLimit::Scalar(_),
                ..
            }
        ),
        "{error:?}"
    );
    assert!(error.to_string().contains("at f64"), "{error}");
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
    // A face beside a spline is measured to a width that ε sets, so the
    // drafted body's is held to the operand's.
    let operand = at_rest(body);
    let width = volume_within::<f64>(&operand, 64.0 - 4.0 * PI, f64::INFINITY);
    let out = draft_faces(&operand, &[wall], from_level(0.0, angle), tol())
        .unwrap_or_else(|e| panic!("{e}\n{e:?}"));
    volume_within::<f64>(&out.body, want, 1.25 * width + 1e-4);
    assert_eq!(keys::<f64>(&operand), keys::<f64>(&out.body));
}

/// A straight-sided slot with round ends, through the wall: its flat
/// sides run smoothly into its round ends, and none of them turns.
fn a_round_ended_slot<T: Lane>() {
    let (r, half) = (0.3, 0.5);
    let pt = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    // In y and z, about the slot's middle.
    let stadium = vec![
        (pt(-half, -r), T::zero()),
        (pt(half, -r), T::one()),
        (pt(half, r), T::zero()),
        (pt(-half, r), T::one()),
    ];
    let slot = extruded(
        sketch_from_axes(
            Point3::new(-1.0, 1.5, 1.2).map(T::from_f64),
            Vec3::unit_y(),
            Vec3::unit_z(),
            tol(),
        ),
        vec![profile::test_support::bulge_loop(stadium)],
        T::from_f64(6.0),
        tol(),
    );
    let body = less(block::<T>(), slot);
    let wall = ends(&body)[0];
    let angle = 5.0 * DEG;
    let hole = (PI * r * r + 4.0 * r * half) * (4.0 - 1.2 * angle.tan());
    let want = 24.0 - off_the_ends(1.0, 0.0, angle) - hole;
    drafts_to(body, &[wall], 0.0, angle, want);
}

#[test]
fn a_round_ended_slot_matches_its_closed_form() {
    a_round_ended_slot::<f64>();
}

#[test]
fn a_round_ended_slot_matches_its_closed_form_at_interval() {
    a_round_ended_slot::<Interval>();
}

/// A half-round channel along the top, which cuts the edge that the wall
/// and the top meet in: the wall's corners are on the channel's own edges.
fn a_channel_in_the_top<T: Lane>() {
    let r = 0.6;
    let body = less(block::<T>(), bar([-1.0, 1.5, 2.0], [5.0, 1.5, 2.0], r));
    let walls = ends(&body);
    let angle = 4.0 * DEG;
    // The half disc's centroid is 4r/3π under the top.
    let deep = 2.0 - 4.0 * r / (3.0 * PI);
    for n in [1, 2] {
        let lean = n as f64;
        let cut = 0.5 * PI * r * r * (4.0 - lean * deep * angle.tan());
        let want = 24.0 - off_the_ends(lean, 0.0, angle) - cut;
        drafts_to(body.clone(), &walls[..n], 0.0, angle, want);
    }
}

#[test]
fn a_channel_in_the_top_matches_its_closed_form() {
    a_channel_in_the_top::<f64>();
}

#[test]
fn a_channel_in_the_top_matches_its_closed_form_at_interval() {
    a_channel_in_the_top::<Interval>();
}

/// How far a wall `a` from the axis of a round corner of radius `r` lies
/// along it from the axis' own level, on the corner's far side of the turn
/// where the arc is `over` a quarter.
fn along_the_wall(r: f64, a: f64, over: bool) -> f64 {
    let p = (r * r - a * a).sqrt();
    if over { -p } else { p }
}

/// The block with its upright edge at `(4, 3)` rounded at radius 0.5 by an
/// arc of `share` of a quarter's bulge, so that the round meets both walls
/// at a shallow angle, and the distance from its axis to either wall.
fn shallow_round<T: Lane>(share: f64) -> (Body<T>, f64) {
    let r = 0.5;
    let bulge = share * (PI / 8.0).tan();
    // The arc turns by 4·atan(bulge), evenly about the diagonal.
    let start = PI / 4.0 - 2.0 * bulge.atan();
    let (a, p) = (r * start.cos(), r * start.sin());
    let pt = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    let outline = vec![
        (pt(0.0, 0.0), T::zero()),
        (pt(4.0, 0.0), T::zero()),
        (pt(4.0, 3.0 - a + p), T::from_f64(bulge)),
        (pt(4.0 - a + p, 3.0), T::zero()),
        (pt(0.0, 3.0), T::zero()),
    ];
    let body = extruded(
        sweep::test_support::sketch_at(T::zero()),
        vec![profile::test_support::bulge_loop(outline)],
        T::from_f64(2.0),
        tol(),
    );
    (body, a)
}

/// The area of the rounded block's outline with its walls moved in by `ex`
/// and `ey`: the polygon through its corners, and the arc's segment.
fn shallow_outline(a: f64, over: bool, [ex, ey]: [f64; 2]) -> f64 {
    let r = 0.5;
    let [px, py] = [ex, ey].map(|e| along_the_wall(r, a - e, over));
    let cut = (a - ex - py) * (a - ey - px);
    let turn = PI / 2.0 - px.atan2(a - ex) - py.atan2(a - ey);
    (4.0 - ex) * (3.0 - ey) - 0.5 * cut + 0.5 * r * r * (turn - turn.sin())
}

/// A round that its walls meet at a shallow angle, a little short of a
/// quarter or a little over it. The search for a corner on it oversteps by
/// whole turns, and the round's edge keeps the turn that it is on.
fn a_round_met_at_a_shallow_angle<T: Lane>() {
    for share in [0.95, 0.99, 1.01] {
        let (body, a) = shallow_round::<T>(share);
        let walls = [
            facing(&body, [1.0, 0.0, 0.0], [4.0, 0.1, 0.1]),
            facing(&body, [0.0, 1.0, 0.0], [0.1, 3.0, 0.1]),
        ];
        // In u² = z, along which the outline is smooth where the wall is
        // all but tangent to the round.
        let area = |u: f64| 2.0 * u * shallow_outline(a, share > 1.0, [u * u * TWO.tan(); 2]);
        let n = 20_000;
        let h = 2.0_f64.sqrt() / f64::from(n);
        let want = (0..=n)
            .map(|i| {
                let weight = match i {
                    0 => 1.0,
                    i if i == n => 1.0,
                    i if i % 2 == 1 => 4.0,
                    _ => 2.0,
                };
                weight * area(f64::from(i) * h)
            })
            .sum::<f64>()
            * h
            / 3.0;
        drafts_to(body, &walls, 0.0, TWO, want);
    }
}

#[test]
fn a_round_met_at_a_shallow_angle_keeps_its_turn() {
    a_round_met_at_a_shallow_angle::<f64>();
}

/// At ε 1e-6 and at the least ε the corner on the round is read wider than
/// the band, and the draft says that it cannot decide
/// (`work/newverbs/a-corner-beside-a-round-is-undecided-at-interval-at-a-coarse-eps.md`).
#[test]
fn a_round_met_at_a_shallow_angle_keeps_its_turn_at_interval() {
    let zero = geom_core::Band::linear(tol()).unwrap().zero();
    if zero > test_utils::least_eps() && zero < 1e-7 {
        a_round_met_at_a_shallow_angle::<Interval>();
        return;
    }
    for share in [0.95, 0.99, 1.01] {
        let (body, _) = shallow_round::<Interval>(share);
        let wall = facing(&body, [1.0, 0.0, 0.0], [4.0, 0.1, 0.1]);
        let side = facing(&body, [0.0, 1.0, 0.0], [0.1, 3.0, 0.1]);
        let error =
            draft_faces(&at_rest(body), &[wall, side], from_level(0.0, TWO), tol()).unwrap_err();
        let undecided = matches!(
            error,
            DraftError::Undecided {
                question: DraftQuestion::Crosses,
                ..
            }
        );
        assert!(undecided, "{share}: {error:?}");
    }
}

/// An offset wall takes its corner along the same round, by the same search.
#[test]
fn a_wall_offset_along_a_shallow_round_keeps_its_turn() {
    for share in [0.95, 0.99, 1.01] {
        for e in [0.02, 0.07] {
            let (body, a) = shallow_round::<f64>(share);
            let wall = facing(&body, [1.0, 0.0, 0.0], [4.0, 0.1, 0.1]);
            let mut moved = Body::clone(&body);
            let one = geom_core::WorkAllowance::ONE;
            topo::replace_face_offset(&mut moved, wall, -e, tol(), one)
                .unwrap_or_else(|error| panic!("{share}, {e}: {error}"));
            let want = 2.0 * shallow_outline(a, share > 1.0, [e, 0.0]);
            volume_is::<f64>(&at_rest(moved), want);
        }
    }
}

/// A shallow round groove that runs level along the wall, at the pivot. The
/// wall's edges on it are two lines before the turn and after it, and both
/// new ones pass nearest where the one old edge was.
fn a_groove_along_the_wall<T: Lane>() {
    let (r, deep, angle) = (0.5, 0.025, 20.0 * DEG);
    let x = 4.0 + r - deep;
    let body = less(block::<T>(), bar([x, -1.0, 1.0], [x, 4.0, 1.0], r));
    // The groove parts the wall in two.
    let walls: Vec<FaceKey> = upright(&body)
        .into_iter()
        .filter(|&f| normal_of(&body, f).is_some_and(|n| n[0] > 0.9))
        .collect();
    assert_eq!(walls.len(), 2);
    let off = (r - deep) * angle.cos();
    let cut = r * r * (off / r).acos() - off * (r * r - off * off).sqrt();
    drafts_to(body, &walls, 1.0, angle, 24.0 - 3.0 * cut);
}

#[test]
fn a_groove_along_the_wall_matches_its_closed_form() {
    a_groove_along_the_wall::<f64>();
}

#[test]
fn a_groove_along_the_wall_matches_its_closed_form_at_interval() {
    a_groove_along_the_wall::<Interval>();
}

/// A blind hole into an upright edge, square to it and halving its angle:
/// at each corner on it, two drafted walls meet the bore.
fn bored_edge<T: Lane>() -> (Body<T>, Vec<FaceKey>, f64) {
    let (r, deep, h) = (0.3, 1.0, 0.9);
    let side = core::f64::consts::FRAC_1_SQRT_2;
    let at = |d: f64| [4.0 + d * side, 3.0 + d * side, h];
    let body = less(block::<T>(), bar(at(-deep), at(1.0), r));
    // The bore's floor is upright too, and stays.
    let walls: Vec<FaceKey> = upright(&body)
        .into_iter()
        .filter(|&f| normal_of(&body, f).is_some_and(|n| n[0].abs() > 0.9 || n[1].abs() > 0.9))
        .collect();
    assert_eq!(walls.len(), 4);
    let angle = 5.0 * DEG;
    // At a level where the bore is `2w` across, it runs from its floor to
    // the edge less what the two walls take off its corners, `w²`.
    let edge_in = 2.0_f64.sqrt() * h * angle.tan();
    let hole = PI * r * r * (deep - edge_in) - 4.0 * r.powi(3) / 3.0;
    (body, walls, block_volume(0.0, angle) - hole)
}

#[test]
fn a_hole_into_an_upright_edge_matches_its_closed_form() {
    let (body, walls, want) = bored_edge::<f64>();
    drafts_to(body, &walls, 0.0, 5.0 * DEG, want);
}

/// At the least ε the drafted body is finished but for a rim's image in its
/// chart, which reads a twentieth wider than the band: the draft says that
/// it cannot decide.
#[test]
fn a_hole_into_an_upright_edge_matches_its_closed_form_at_interval() {
    let (body, walls, want) = bored_edge::<Interval>();
    let band = geom_core::Band::linear(tol()).unwrap();
    if band.zero() > test_utils::least_eps() {
        drafts_to(body, &walls, 0.0, 5.0 * DEG, want);
        return;
    }
    let error = draft_faces(&at_rest(body), &walls, from_level(0.0, 5.0 * DEG), tol()).unwrap_err();
    let DraftError::NotValid { findings } = &error else {
        panic!("{error:?}");
    };
    assert!(
        findings.as_slice().iter().all(|finding| matches!(
            finding,
            topo::ValidationError::Pcurve {
                finding: topo::PcurveMintError::Certify {
                    error: geom_brep::PcurveCertifyError::Escalated { .. },
                    ..
                },
            }
        )),
        "{error:?}"
    );
}

// ---- What the draft refuses, before it writes anything. ----

/// `body` with `wall` drafted by `degrees` from the level plane at `z0`.
fn draft(body: &Done<f64>, wall: FaceKey, z0: f64, degrees: f64) -> Result<(), DraftError<f64>> {
    draft_faces(body, &[wall], from_level(z0, degrees * DEG), tol()).map(|_| ())
}

/// The refusal says what can be done, and names the drafted wall.
#[track_caller]
fn names(error: &DraftError<f64>, wall: FaceKey, recourse: &str) {
    let named = match error {
        DraftError::Interfere { wall, .. }
        | DraftError::SweptPast { wall, .. }
        | DraftError::LeavesNeighbour { wall, .. }
        | DraftError::NeighbourUnserved { wall, .. } => *wall,
        other => panic!("{other:?}"),
    };
    assert_eq!(named, wall, "{error:?}");
    let said = error.to_string();
    assert!(said.contains(recourse), "{said}");
}

/// **A blind pocket whose floor the wall comes in to**: it drafts short of
/// the floor, and refuses where the wall cuts the floor or is past it.
#[test]
fn a_wall_that_reaches_a_pockets_floor_refuses() {
    // The floor is at x = 3.8, and the pocket is from z = 1.2 to 1.8.
    let body = less(block::<f64>(), bar([3.8, 1.5, 1.5], [5.0, 1.5, 1.5], 0.3));
    let wall = ends(&body)[0];
    let operand = at_rest(body);
    draft(&operand, wall, 0.0, 5.0).unwrap();
    for degrees in [6.5, 8.0, 12.0] {
        let error = draft(&operand, wall, 0.0, degrees).unwrap_err();
        names(&error, wall, "use an angle nearer to zero");
    }
}

/// **A hole near the wall's edge**: it climbs outward, so a wall that leans
/// out meets it higher. The rim stays in the wall at 10°, and at 20° it
/// would run across the wall's top edge.
#[test]
fn a_rim_that_would_leave_its_wall_refuses() {
    let (r, angle) = (0.3, 10.0 * DEG);
    let at = |x: f64| [x, 1.5, 1.4 + 0.5 * (x - 4.0)];
    let body = less(block::<f64>(), bar(at(3.0), at(5.2), r));
    let wall = ends(&body)[0];
    let operand = at_rest(body.clone());
    for degrees in [-20.0, -35.0] {
        let error = draft(&operand, wall, 0.0, degrees).unwrap_err();
        names(&error, wall, "use an angle nearer to zero");
    }
    // The axis is 1 along x from the pocket's floor to the old wall, and
    // meets x = 4 + z·t where z = 1.4 + (x − 4)/2.
    let t = angle.tan();
    let x = 1.4 * t / (1.0 - 0.5 * t);
    let hole = PI * r * r * (1.0 + x) * 1.25_f64.sqrt();
    let want = 24.0 + 6.0 * t - hole;
    drafts_to(body, &[wall], 0.0, -angle, want);
}

/// **Two rims that would run into each other**: one hole level, and one
/// that comes down to it outside the old wall.
#[test]
fn a_rim_that_would_reach_another_refuses() {
    let at = |x: f64| [x, 1.5, 1.5 - 0.6 * (x - 4.0)];
    let body = less(
        less(block::<f64>(), bar([3.0, 1.5, 0.8], [5.2, 1.5, 0.8], 0.2)),
        bar(at(3.4), at(4.4), 0.2),
    );
    let wall = ends(&body)[0];
    let operand = at_rest(body);
    draft(&operand, wall, 0.0, -5.0).unwrap();
    for degrees in [-26.0, -30.0] {
        let error = draft(&operand, wall, 0.0, degrees).unwrap_err();
        names(&error, wall, "use an angle nearer to zero");
    }
}

/// **A hole that would vanish**: the wall comes in past a dimple 0.1 deep,
/// and no longer meets the ball at all.
#[test]
fn a_wall_that_leaves_a_dimple_behind_refuses() {
    let ball = ball_poled_y(0.5, Vec3::zero(), tol());
    let body = less(block::<f64>(), along_x(&ball, [4.4, 1.5, 1.4]));
    let wall = ends(&body)[0];
    let operand = at_rest(body);
    draft(&operand, wall, 0.0, 2.0).unwrap();
    let error = draft(&operand, wall, 0.0, 8.0).unwrap_err();
    assert!(
        matches!(error, DraftError::LeavesNeighbour { .. }),
        "{error:?}"
    );
    names(&error, wall, "use an angle nearer to zero");
}

/// **A cone the turned wall would cut in an open curve**: past the angle
/// of the cone's own side the section is a hyperbola, which does not close
/// round the pocket's mouth as the old edge does, so no key could carry over.
/// A cut makes the edges anew, so drafting first is the way through.
#[test]
fn a_cone_cut_in_a_hyperbola_refuses() {
    let body = less(block::<f64>(), cone(0.9));
    let wall = ends(&body)[0];
    let operand = at_rest(body);
    draft(&operand, wall, 1.0, 3.0).unwrap();
    let error = draft(&operand, wall, 1.0, 50.0).unwrap_err();
    assert!(
        matches!(
            error,
            DraftError::NeighbourUnserved {
                kind: geom::SurfaceKind::Cone,
                why: NeighbourLimit::Section(SectionVerdict::OpenConic { .. }),
                ..
            }
        ),
        "{error:?}"
    );
    names(&error, wall, "draft the wall first");
    let plain = at_rest(block::<f64>());
    let first = draft_faces(
        &plain,
        &ends(&plain)[..1],
        from_level(1.0, 50.0 * DEG),
        tol(),
    );
    let first = first.unwrap();
    let first: &Body<f64> = &first.body;
    less(first.clone(), cone(0.9));
}

/// A ball whose poles are on the old wall: the wall uncovers one.
#[test]
fn a_ball_whose_pole_the_wall_uncovers_refuses() {
    let ball = || sweep::test_support::ball_poled_z(0.5, Vec3::new(4.0, 1.5, 1.0), tol());
    let body = less(block::<f64>(), ball());
    let wall = ends(&body)[0];
    let error = draft(&at_rest(body), wall, 1.0, 5.0).unwrap_err();
    names(&error, wall, "draft the wall first");
    let plain = at_rest(block::<f64>());
    let first = draft_faces(
        &plain,
        &ends(&plain)[..1],
        from_level(1.0, 5.0 * DEG),
        tol(),
    )
    .unwrap();
    let first: &Body<f64> = &first.body;
    less(first.clone(), ball());
}

/// **Of two walls that cross one ball, the one that uncovers its pole is
/// named**, whichever is selected first: the other drafts alone.
#[test]
fn the_wall_that_uncovers_a_pole_is_the_one_named() {
    let ball = sweep::test_support::ball_poled_z(0.5, Vec3::new(4.0, 2.7, 1.0), tol());
    let body = less(block::<f64>(), ball);
    let wall = ends(&body)[0];
    let side = facing(&body, [0.0, 1.0, 0.0], [0.5, 3.0, 0.5]);
    let operand = at_rest(body);
    draft(&operand, side, 1.0, 5.0).unwrap();
    for walls in [[wall, side], [side, wall]] {
        let error = draft_faces(&operand, &walls, from_level(1.0, 5.0 * DEG), tol()).unwrap_err();
        assert!(
            matches!(
                error,
                DraftError::NeighbourUnserved {
                    wall: named,
                    why: NeighbourLimit::Uncovered,
                    ..
                } if named == wall
            ),
            "{error:?}"
        );
    }
}

/// **Of two drafted walls, the one that is at fault is named**, whichever is
/// selected first: a dimple left behind, a pocket's floor reached, and a rim
/// that runs off its wall are each at one wall, and the other drafts alone.
#[test]
fn of_two_walls_the_one_at_fault_is_named() {
    let ball = ball_poled_y(0.5, Vec3::zero(), tol());
    let slanted = |x: f64| [x, 1.5, 1.4 + 0.5 * (x - 4.0)];
    let parts = [
        (along_x(&ball, [4.4, 1.5, 1.4]), 8.0),
        (bar([3.8, 1.5, 1.5], [5.0, 1.5, 1.5], 0.3), 12.0),
        (bar(slanted(3.0), slanted(5.2), 0.3), -20.0),
    ];
    for (tool, degrees) in parts {
        let body = less(block::<f64>(), tool);
        let [wall, other] = ends(&body);
        let operand = at_rest(body);
        draft(&operand, other, 0.0, degrees).unwrap();
        for walls in [[wall, other], [other, wall]] {
            let error =
                draft_faces(&operand, &walls, from_level(0.0, degrees * DEG), tol()).unwrap_err();
            names(&error, wall, "use an angle nearer to zero");
        }
    }
}

/// **A window through a boss**: a loop of the boss's round face, which the
/// wall leaves alone, runs into or passes whole.
#[test]
fn a_window_in_a_boss_is_kept_or_refused() {
    let (r, h) = (0.4, 1.2);
    let boss = with(block::<f64>(), bar([3.0, 1.5, h], [6.0, 1.5, h], r));
    // Level through the boss, clear of the seams along its top and bottom:
    // `x` from 4.3 to 4.4, and 0.2 high.
    let body = less(
        boss,
        slab(&[&rect((4.3, 4.4), (0.5, 2.5))], (h - 0.1, h + 0.1)),
    );
    let wall = ends(&body)[0];
    let operand = at_rest(body.clone());
    let across = draft(&operand, wall, 0.0, -16.0).unwrap_err();
    names(&across, wall, "use an angle nearer to zero");
    let past = draft(&operand, wall, 0.0, -30.0).unwrap_err();
    assert!(
        matches!(past, DraftError::Passes { wall: Some(w), .. } if w == wall),
        "{past:?}"
    );
    let angle = -10.0 * DEG;
    let wall_at = 4.0 - h * angle.tan();
    // The boss is 2·√(r² − s²) across at `s` off its middle.
    let across = 0.1 * (r * r - 0.01_f64).sqrt() + r * r * (0.1 / r).asin();
    let window = 0.1 * 2.0 * across;
    let want = 24.0 - off_the_ends(1.0, 0.0, angle) + PI * r * r * (6.0 - wall_at) - window;
    drafts_to(body, &[wall], 0.0, angle, want);
}

/// **A conical groove that breaks out of the top**, whose edge on the top is
/// an arc of a hyperbola that ends at the wall. A wall that moves in shortens
/// the arc, and the part is the one that drafting first and cutting after
/// gives. One that moves out past the arc's end refuses: nothing lengthens the
/// arc, at any angle, so the refusal offers drafting first.
#[test]
fn a_conical_groove_drafts_where_its_arc_gets_shorter() {
    for (slope, up) in [(0.5, 1.8), (0.7, 1.6), (0.5, 2.1)] {
        let body = less(block::<f64>(), cone_at(slope, up));
        let wall = ends(&body)[0];
        let operand = at_rest(body);
        let plain = at_rest(block::<f64>());
        for (z0, degrees) in [(0.0, 0.01), (0.0, 5.0), (1.0, 1.0), (2.0, -5.0), (2.0, 5.0)] {
            let pull = || from_level(z0, degrees * DEG);
            let first = draft_faces(&plain, &ends(&plain)[..1], pull(), tol()).unwrap();
            let first: &Body<f64> = &first.body;
            let want = at_rest(less(first.clone(), cone_at(slope, up)));
            let read = |body| {
                topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
                    .expect("the part measures")
                    .enclosure
                    .volume_bracket()
            };
            let out = draft_faces(&operand, &[wall], pull(), tol())
                .unwrap_or_else(|e| panic!("{slope} {up}, {z0}, {degrees}: {e}"));
            let (got, want) = (read(&out.body), read(&want));
            assert!(
                got.lo() <= want.hi() && want.lo() <= got.hi() && got.hi() - got.lo() < 2e-5,
                "{slope} {up}, {z0}, {degrees}: {got:?}, and cut after {want:?}"
            );
            assert_eq!(keys::<f64>(&operand), keys::<f64>(&out.body));
        }
        for (z0, degrees) in [(0.0, -0.01), (0.0, -5.0), (1.0, -1.0)] {
            let error = draft(&operand, wall, z0, degrees).unwrap_err();
            names(&error, wall, "draft the wall first");
        }
    }
}
