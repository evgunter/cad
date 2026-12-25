//! **A body with round edges combines with a leaned post that its edges
//! stand clear of**: the post on a round base and through it, and beside and
//! inside the hole of a plate. Every result has a closed form, since a level
//! slice of the post is a unit disc however it leans.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use std::sync::Arc;

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{
    OPS, adds_up, combine, encloses, four, held, same,
};
use crate::a_plane_splits_a_leaned_wall::{DISC, LEAN, both, tol, volume};
use crate::an_arc_extrudes_along_any_lean::profile;
use ::profile::SketchPlane;
use geom_core::{Decide, Interval, Point3};
use sweep::test_support::shear::{HalfSpace, twins};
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

/// `loops`, upright from the height `lo` to `hi`.
fn upright<T: Decide + AtRestPolicy>(loops: &[Loop], (lo, hi): (f64, f64)) -> Arc<T::Finished> {
    let at = Point3::new(T::zero(), T::zero(), T::from_f64(lo));
    let loops: Vec<&'static [_]> = loops.iter().map(|l| &*l.clone().leak()).collect();
    let [body, _] = twins(
        &profile::<T>(SketchPlane::xy_at(at), &loops),
        [0.0, 0.0, hi - lo],
        tol(),
    );
    body
}

/// A tool by its loops and heights, and what it shares with the post.
type Case = (&'static str, Vec<Loop>, (f64, f64), f64);

/// Bases that the post stands on, stands in and runs through. The post's
/// wall runs on below its foot, where it crosses the base's lower rim, or
/// grazes it, and no face of it is there.
fn bases() -> Vec<Case> {
    let graze = 1.0 / (0.5 * LEAN[0]).hypot(0.5 * LEAN[1]);
    vec![
        (
            "on a round base",
            vec![disc(0.0, 0.0, 2.0)],
            (-0.5, 0.0),
            0.0,
        ),
        (
            "on a wide base",
            vec![disc(0.3, -0.2, 4.0)],
            (-0.5, 0.0),
            0.0,
        ),
        (
            "on a deep base",
            vec![disc(0.0, 0.0, 2.0)],
            (-6.0, 0.0),
            0.0,
        ),
        (
            "on a base whose lower rim the wall grazes",
            vec![disc(0.0, 0.0, 2.0)],
            (-graze, 0.0),
            0.0,
        ),
        (
            "sunk in a round base",
            vec![disc(0.0, 0.0, 2.0)],
            (-3.0, 0.5),
            0.5,
        ),
        (
            "through a round plate",
            vec![disc(0.0, 0.0, 2.5)],
            (0.5, 1.0),
            0.5,
        ),
    ]
}

/// Plates with a hole round the post, and beside it.
fn plates() -> Vec<Case> {
    let holed = |x, y, r| vec![slab(), disc(x, y, r)];
    vec![
        ("in a hole", holed(0.3, -0.1, 1.6), (0.5, 1.0), 0.0),
        ("in a wide hole", holed(0.3, -0.1, 2.8), (0.5, 1.0), 0.0),
        ("beside a hole", holed(0.0, 1.6, 0.5), (0.5, 1.0), 0.5),
        (
            "beside a hole at a corner",
            holed(2.0, -2.0, 1.0),
            (0.5, 1.0),
            0.5,
        ),
    ]
}

fn combines(cases: Vec<Case>) {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    for (what, loops, heights, deep) in cases {
        let tool = upright::<f64>(&loops, heights);
        let got = four(what, &post, &tool);
        same(what, got[1].volume, (PI * deep, 0.0));
        adds_up(what, &got, (PI * LEAN[2], 0.0), volume(what, &tool));
    }
}

/// **A leaned post combines with a round base**, whose rims stand clear of
/// the wall or meet it past the post's end.
///
/// Mutants, each red: the elliptic wall left out of the arc's root lanes in
/// `reduce::curved_face_arm`; the interior-loop guard reading a pair with no
/// arm that the operand gate has proved apart; a refused span named whole
/// where a stretch of it is.
#[test]
fn a_leaned_post_combines_with_a_round_base() {
    combines(bases());
}

/// **A leaned post combines with a plate that has a hole round it or beside
/// it.** The mutants are the base's.
#[test]
fn a_leaned_post_combines_with_a_holed_plate() {
    combines(plates());
}

/// **An ellipse for an edge**: a round base cut by a leaning plane, with the
/// post through the cut. The post's axis meets the plane at the height that
/// the shared part comes up to, the plane's cut of the post being as much
/// over that height as under it.
#[test]
fn a_leaned_post_combines_with_a_base_cut_on_the_slant() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let base: &AtRestBody<f64> = &upright::<f64>(&[disc(0.0, 0.0, 3.0)], (-1.0, 2.5));
    for tilt in [[0.2, 0.1, 1.0], [-0.1, 0.25, 1.0]] {
        let what = format!("the cut square to {tilt:?}");
        let plane = HalfSpace::new([0.0, 0.0, 1.0], tilt).split_plane(tol());
        let cut = topo::split(base, &plane, tol()).unwrap();
        let cut = cut.below.body().unwrap();
        let got = four(&what, &post, cut);
        let up = 1.0 / (1.0 + 0.5 * (tilt[0] * LEAN[0] + tilt[1] * LEAN[1]));
        same(&what, got[1].volume, (PI * up, 0.0));
        adds_up(&what, &got, (PI * LEAN[2], 0.0), volume(&what, cut));
    }
}

/// **At `Interval` each result encloses what the point scalar builds.**
#[test]
fn a_round_edge_clear_of_a_leaned_wall_combines_at_the_enclosure_scalar() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let [wide_post, _] = both::<Interval>(&[DISC], LEAN);
    let post: &AtRestBody<f64> = &post;
    for (name, loops, heights, _) in bases().into_iter().chain(plates()) {
        let tool = upright::<f64>(&loops, heights);
        let wide_tool = upright::<Interval>(&loops, heights);
        for (op, op_name) in OPS.iter().enumerate() {
            let what = format!("{name}, {op_name}");
            let at: BooleanResult<f64> =
                combine(op, post, &tool).unwrap_or_else(|e| panic!("{what}: {e}"));
            let wide = combine(op, &wide_post, &wide_tool)
                .unwrap_or_else(|e| panic!("{what}, boxed: {e:?}"));
            encloses(&what, &wide, &held(&what, at));
        }
    }
}
