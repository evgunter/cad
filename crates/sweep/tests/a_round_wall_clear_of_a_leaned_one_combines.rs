//! **A round wall that stands clear of a leaned one combines with it**: a
//! post on a base little wider than itself, a peg beside the post, a disc or a
//! pin inside it, and the same in a leaned bore; then a ball, a cone and a
//! ring. No plane or common axis parts most of these pairs. Every result has a
//! closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{
    OPS, adds_up, combine, encloses, four, held, same,
};
use crate::a_plane_splits_a_leaned_wall::{LEAN, tol, volume};
use crate::an_arc_extrudes_along_any_lean::profile;
use ::profile::SketchPlane;
use geom_core::{Decide, Interval, Point2, Point3, RigidMotion, UnitVec3, Vec3};
use sweep::test_support::shear::twins;
use sweep::test_support::{ball_poled_z, finished, revolved_about_y};
use topo::{AtRestBody, AtRestPolicy, BooleanResult};

type Loop = Vec<(f64, f64, f64)>;

fn disc(x: f64, y: f64, r: f64) -> Loop {
    vec![(x + r, y, 1.0), (x - r, y, 1.0)]
}

fn slab() -> Loop {
    vec![
        (-5.0, -5.0, 0.0),
        (5.0, -5.0, 0.0),
        (5.0, 5.0, 0.0),
        (-5.0, 5.0, 0.0),
    ]
}

/// `loops` from the height `lo`, along `v`.
fn solid<T: Decide + AtRestPolicy>(loops: &[Loop], lo: f64, v: [f64; 3]) -> Arc<T::Finished> {
    let at = Point3::new(T::zero(), T::zero(), T::from_f64(lo));
    let loops: Vec<&'static [_]> = loops.iter().map(|l| &*l.clone().leak()).collect();
    let [body, _] = twins(&profile::<T>(SketchPlane::xy_at(at), &loops), v, tol());
    body
}

/// Which leaned body, the tool's loops and heights, and what the two share.
type Case = (&'static str, bool, Vec<Loop>, (f64, f64), f64);

fn cases() -> Vec<Case> {
    let (post, bore) = (false, true);
    let one = |x, y, r| vec![disc(x, y, r)];
    vec![
        ("a base", post, one(0.0, 0.0, 1.5), (-0.5, 0.0), 0.0),
        ("a snug base", post, one(0.0, 0.0, 1.1), (-0.5, 0.0), 0.0),
        ("a peg beside", post, one(2.0, 0.0, 0.5), (0.5, 1.0), 0.0),
        (
            "a hole beside",
            post,
            vec![slab(), disc(2.0, 0.0, 0.5)],
            (0.5, 1.0),
            0.5 * PI,
        ),
        (
            "a disc inside",
            post,
            one(0.3, -0.1, 0.5),
            (0.5, 1.0),
            0.125 * PI,
        ),
        (
            "a pin through",
            post,
            one(0.3, -0.1, 0.2),
            (-1.0, 3.0),
            0.08 * PI,
        ),
        (
            "a disc in a bore",
            bore,
            one(0.3, -0.1, 0.5),
            (0.5, 1.0),
            0.0,
        ),
        (
            "a pin in a bore",
            bore,
            one(0.3, -0.1, 0.2),
            (0.0, 2.0),
            0.0,
        ),
        (
            "a pin out of both ends of a bore",
            bore,
            one(0.3, -0.1, 0.2),
            (-1.0, 3.0),
            0.0,
        ),
    ]
}

fn leaned<T: Decide + AtRestPolicy>(bore: bool) -> Arc<T::Finished> {
    let one = disc(0.0, 0.0, 1.0);
    let loops = if bore { vec![slab(), one] } else { vec![one] };
    solid::<T>(&loops, 0.0, LEAN)
}

/// **Each combines as its closed form says.**
///
/// Mutants, each red: `elliptic_gap` never asked; its slabs never cut; its
/// wall read inside alone, or outside alone.
#[test]
fn a_round_wall_clear_of_a_leaned_one_combines() {
    for (what, bore, loops, (lo, hi), shared) in cases() {
        let body = leaned::<f64>(bore);
        let tool = solid::<f64>(&loops, lo, [0.0, 0.0, hi - lo]);
        let got = four(what, &body, &tool);
        same(what, got[1].volume, (shared, 0.0));
        adds_up(what, &got, volume(what, &body), volume(what, &tool));
    }
}

/// A sketch loop turned once about its y-axis, which is stood upright.
fn turned(loop_: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let verts = loop_
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
        .collect();
    let body = revolved_about_y(verts, sweep::Revolution::Full, tol());
    let x = UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0));
    let up = RigidMotion::rotation(x, FRAC_PI_2).unwrap();
    finished("turned", topo::transform_rigid(&body, &up).unwrap(), tol())
}

/// **A ball, a cone and a ring clear of a leaned wall combine with it**, by
/// the same proof, which reads a partner by its cover alone.
///
/// Mutant, red on the balls: `sphere_extent_scan` refusing an elliptic wall
/// that the ball's box reaches.
#[test]
fn a_ball_a_cone_and_a_ring_clear_of_a_leaned_wall_combine() {
    let (post, bore) = (leaned::<f64>(false), leaned::<f64>(true));
    let ball = |x, y| {
        let at = Vec3::new(x, y, 1.0);
        finished("the ball", ball_poled_z(0.5, at, tol()), tol())
    };
    let cone = turned(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.2, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ]);
    let ring = turned(&[(0.4, 1.0, 1.0), (0.2, 1.0, 1.0)]);
    let round = turned(&[(2.6, 1.0, 1.0), (2.0, 1.0, 1.0)]);
    let of_ring = 2.0 * PI * PI * 0.3 * 0.01;
    for (what, body, tool, shared) in [
        ("a ball inside", &post, &ball(0.35, -0.2), PI / 6.0),
        ("a ball beside", &post, &ball(2.2, 0.1), 0.0),
        ("a ball in a bore", &bore, &ball(0.35, -0.2), 0.0),
        ("a cone inside", &post, &cone, 0.13 * PI),
        ("a cone in a bore", &bore, &cone, 0.0),
        ("a ring inside", &post, &ring, of_ring),
        ("a ring in a bore", &bore, &ring, 0.0),
        ("a ring round it", &post, &round, 0.0),
    ] {
        let got = four(what, body, tool);
        same(what, got[1].volume, (shared, 0.0));
        adds_up(what, &got, volume(what, body), volume(what, tool));
    }
}

/// **At `Interval` each result encloses what the point scalar builds.**
#[test]
fn a_round_wall_clear_of_a_leaned_one_combines_at_the_enclosure_scalar() {
    for (name, bore, loops, (lo, hi), _) in cases() {
        let up = [0.0, 0.0, hi - lo];
        let (body, tool) = (leaned::<f64>(bore), solid::<f64>(&loops, lo, up));
        let (wide_body, wide_tool) = (leaned::<Interval>(bore), solid::<Interval>(&loops, lo, up));
        for (op, op_name) in OPS.iter().enumerate() {
            let what = format!("{name}, {op_name}");
            let at: BooleanResult<f64> =
                combine(op, &body, &tool).unwrap_or_else(|e| panic!("{what}: {e}"));
            let wide = combine(op, &wide_body, &wide_tool)
                .unwrap_or_else(|e| panic!("{what}, boxed: {e:?}"));
            encloses(&what, &wide, &held(&what, at));
        }
    }
}

/// Review row, red at 4287c8db0: **a level rod let into a leaned post is never
/// clear of it, however the pair is turned.** The rod's axis lies in the planes
/// of the post's rims, so on paper a slab's plane runs along the rod's wall;
/// turned, it runs along it to a rounding, and the section there is 1e16 long.
#[test]
fn review_a_rod_let_into_a_leaned_post_is_never_clear() {
    let turned = |body: &AtRestBody<f64>, by: &RigidMotion<f64>| {
        finished("turned", topo::transform_rigid(body, by).unwrap(), tol())
    };
    let post = solid::<f64>(&[disc(0.0, 0.0, 1.0)], 0.0, [0.7, 0.0, 2.0]);
    let (r, long) = (0.4, 2.0);
    let rod = solid::<f64>(&[disc(0.0, 0.0, r)], -0.5 * long, [0.0, 0.0, long]);
    // The post's section square to its axis, by its two semi-axes, and the
    // contact where the wall's normal is at 45° to both.
    let axis = Vec3::new(0.7, 0.0, 2.0).normalize();
    let (u, w) = (
        Vec3::new(0.0, 1.0, 0.0),
        axis.cross(Vec3::new(0.0, 1.0, 0.0)),
    );
    let short = axis.z;
    let normal = (u + w).normalize();
    let h = (1.0 + short * short).sqrt();
    let contact = u * (1.0 / h) + w * (short * short / h) + Vec3::new(0.35, 0.0, 1.0);
    let level = UnitVec3::squared(Vec3::new(0.0, 0.0, 1.0).cross(normal));
    for depth in [0.0, 0.03] {
        let middle = Vec3::new(0.0, 0.0, 0.0) + contact + normal * (r - depth);
        let turn = level.get().y.atan2(level.get().x);
        let z = UnitVec3::squared(Vec3::new(0.0, 0.0, 1.0));
        let y = UnitVec3::squared(Vec3::new(0.0, 1.0, 0.0));
        let laid = turned(&rod, &RigidMotion::rotation(y, FRAC_PI_2).unwrap());
        let laid = turned(&laid, &RigidMotion::rotation(z, turn).unwrap());
        let laid = turned(&laid, &RigidMotion::translation(middle).unwrap());
        let mut lost = Vec::new();
        for i in 1..=60 {
            let about = UnitVec3::squared(Vec3::new(0.3, -0.5, 0.8));
            let by = RigidMotion::rotation(about, 0.05 * f64::from(i)).unwrap();
            if let Ok(met) = combine(1, &turned(&post, &by), &turned(&laid, &by)) {
                lost.push((i, held("the meet", met).volume));
            }
        }
        assert!(
            lost.is_empty(),
            "let in {depth}: answered at the turns {lost:?}"
        );
    }
}
