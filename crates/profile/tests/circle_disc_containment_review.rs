//! **A loop of arcs on one circle is read as its disc only where it is
//! that disc's boundary**: review rows for `point_in_loop`'s disc read
//! (`validate.rs`'s `one_circle`, `profile::Gate::CircleSide`).
//!
//! The disc read answers "inside" for a point inside the circle, where
//! ray parity counts the loop's crossings. The two agree on a loop that
//! winds the circle once. They part on one that winds it twice (parity
//! reads outside, the disc inside), and on one that winds it not at all,
//! so these rows ask that validation refuse such a loop before its
//! containment is read, or else read what parity reads.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Arc2, Point2, Tol};
use profile::{LoopRole, Profile, ProfileLoop, RawLoop, Segment, SketchPlane};

/// A loop of arcs on the circle about `(cx, cy)` of radius `r`, its
/// vertices at carrier angles `at`, each arc turning `sweep` to the next.
fn arcs(cx: f64, cy: f64, r: f64, at: &[f64], sweep: f64) -> ProfileLoop<f64> {
    RawLoop::new(
        at.iter()
            .map(|&a| {
                (
                    Point2::new(cx + r * a.cos(), cy + r * a.sin()),
                    Segment::Arc(Arc2 {
                        centre: Point2::new(cx, cy),
                        radius: r,
                        sweep,
                    }),
                )
            })
            .collect::<Vec<_>>(),
    )
}

fn square(h: f64) -> ProfileLoop<f64> {
    RawLoop::polygon([
        Point2::new(-h, -h),
        Point2::new(h, -h),
        Point2::new(h, h),
        Point2::new(-h, h),
    ])
}

fn roles(loops: Vec<ProfileLoop<f64>>) -> Result<Vec<LoopRole>, String> {
    Profile::new(SketchPlane::<f64>::xy(), loops)
        .validate(Tol::witness())
        .map(|vp| vp.loops().iter().map(|l| l.role()).collect())
        .map_err(|e| format!("{e}"))
}

/// **Three arcs of 240° wind the circle twice** (vertices at 0°, 240°
/// and 120°, all distinct): every pair of arcs is adjacent and on one
/// carrier, and each overlaps the next but one. Validation must refuse
/// the loop; if it does not, a square inside it must not be read as a
/// hole by the disc where parity reads it outside.
///
/// Red where a doubly wound loop of arcs validates.
#[test]
fn a_loop_of_arcs_winding_its_circle_twice_is_refused() {
    let twice = || {
        arcs(
            0.0,
            0.0,
            1.0,
            &[0.0, 4.0 * PI / 3.0, 2.0 * PI / 3.0],
            4.0 * PI / 3.0,
        )
    };
    let alone = roles(vec![twice()]);
    println!("alone: {alone:?}");
    let with_square = roles(vec![twice(), square(0.25)]);
    println!("around a square: {with_square:?}");
    assert!(alone.is_err(), "a doubly wound loop validates: {alone:?}");
    assert!(
        with_square.is_err(),
        "a doubly wound loop validates: {with_square:?}"
    );
}

/// **A semicircle and the same semicircle back bound no area**: the disc
/// read would put a point near the centre inside it. Validation must
/// refuse the loop.
///
/// Red where a loop of arcs that winds its circle zero times validates.
#[test]
fn a_loop_of_arcs_winding_its_circle_zero_times_is_refused() {
    let there_and_back = RawLoop::new([
        (
            Point2::new(1.0, 0.0),
            Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: 1.0,
                sweep: PI,
            }),
        ),
        (
            Point2::new(-1.0, 0.0),
            Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: 1.0,
                sweep: -PI,
            }),
        ),
    ]);
    let got = roles(vec![square(2.0), there_and_back]);
    println!("{got:?}");
    assert!(got.is_err(), "a zero-area loop of arcs validates: {got:?}");
}

/// **A circle of three arcs in a square**: the disc read nests it as
/// parity does, a hole of the square (an island in that hole is deeper than a profile holds,
/// so a third loop is not asked).
#[test]
fn a_circle_of_three_arcs_nests_as_parity_nests_it() {
    let third = 2.0 * PI / 3.0;
    let at = [0.1, 0.1 + third, 0.1 + 2.0 * third];
    let got = roles(vec![square(2.0), arcs(0.0, 0.0, 1.5, &at, third)]);
    println!("{got:?}");
    let got = got.unwrap_or_else(|e| panic!("concentric circles: {e}"));
    assert_eq!(got[0], LoopRole::Outer);
    assert_eq!(got[1], LoopRole::Hole);
}
