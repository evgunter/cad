//! Review rows of PR 10287, on a branch that never merges.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Circle, Curve3, Frame};
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};

use super::{Span, meet};

const Z: f64 = 1e-9;

fn circle(at: Point3<f64>, axis: Vec3<f64>, r: f64) -> Curve3<f64> {
    let out = Vec3::new(1.0, 0.0, 0.0);
    let out = (out - axis * axis.dot(out)).normalize();
    Curve3::Circle(Circle::new(Frame::new(at, axis, out), Size::fixture(r)))
}

fn line(o: Point3<f64>, dir: Vec3<f64>) -> Curve3<f64> {
    Curve3::line(o, UnitVec3::squared(dir))
}

fn read(a: &Span<'_, f64>, b: &Span<'_, f64>, band: Band) -> [Result<usize, String>; 2] {
    [(a, b), (b, a)].map(|(a, b)| {
        meet(a, b, band)
            .map(|m| m.points.len())
            .map_err(|e| format!("{:?}", e.fault))
    })
}

/// **A small closed circle that crosses a large one twice is not read
/// apart** (`RED` on the PR's head and on main): `5 µm` of radius on a circle
/// of `1 m`, leaning `0.18 mrad` toward its centre, so within `0.9 ε` of its
/// plane. With the small circle first, `coplanar_circles` lays the centres'
/// `1 m` in the small one's plane, which shortens it by `16 ε`, and both
/// crossings are placed that far off the large circle and dropped.
#[test]
fn a_small_leaning_circles_two_crossings_are_said_in_either_order() {
    let band = Band::new(Z, 10.0 * Z).unwrap();
    let lean = 1.8e-4_f64;
    let large = circle(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 1.0);
    let axis = Vec3::new(lean.sin(), 0.0, lean.cos());
    let small = circle(Point3::new(1.0, 0.0, 0.0), axis, 5e-6);
    let (a, b) = (Span::new(&large, (0.0, TAU)), Span::new(&small, (0.0, TAU)));
    let got = read(&a, &b, band);
    // Read alike or refused, and never an answer with fewer than two.
    for met in &got {
        assert!(!matches!(met, Ok(n) if *n != 2), "{got:?}");
    }
}

/// **A reflection past a line's end and out of the zero is still owed**, at a
/// band of `K = 2.335`: the line leans, passes the arc `2.31 ε` off just short
/// of its own end, and ends `2.37 ε` off, past the band. That near miss is on
/// a stretch that no end reads, so the pair refuses. Red where a reflection
/// past an end is unowed without asking that it is in the zero, which answers
/// with the first meeting alone.
#[test]
fn a_near_miss_short_of_a_lines_end_is_not_passed_over() {
    let band = Band::new(Z, 2.335 * Z).unwrap();
    let (r, sag) = (0.5, 2.42 * Z);
    let turn = (2.0 * sag / r).sqrt();
    let chord = 2.0 * r * turn.sin();
    let c = circle(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), r);
    let long = chord - 6e-9;
    let l = line(
        Point3::new(r, 0.0, 0.38 * Z),
        Vec3::new(-turn.sin(), turn.cos(), 1.99 * Z / chord),
    );
    let (arc, own) = (Span::new(&c, (-0.5, 0.5)), Span::new(&l, (0.0, long)));
    for met in read(&arc, &own, band) {
        assert!(met.is_err(), "{met:?}");
    }
}

/// **A touch of two circles whose planes lean apart is a touch**: the touch
/// of `a_touch_beside_two_found_ends_leaves_nothing_owed`, one circle leaning
/// about the tangent, so they part by nothing at the touch and by `1.6 ε`
/// across the circle. `RED` on the PR's head, and answered with two on main:
/// the touch's question takes the slant's greatest over the whole circle for
/// the slant at the touch.
#[test]
fn a_leaning_circles_touch_beside_two_found_ends_leaves_nothing_owed() {
    let band = Band::new(Z, 10.0 * Z).unwrap();
    let (r, q) = (0.25, 1.5);
    let lean = 0.8 * Z / r;
    let c = circle(
        Point3::new(r - r * lean.cos(), 0.0, -r * lean.sin()),
        Vec3::new(-lean.sin(), 0.0, lean.cos()),
        r,
    );
    for (cx, mid, bend) in [
        (r + q, PI, 1.0 / r + 1.0 / q),
        (r - q, 0.0, 1.0 / r - 1.0 / q),
    ] {
        let other = circle(Point3::new(cx, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), q);
        let own = Span::new(&other, (mid - 0.1, mid + 0.1));
        let from = -(1.6 * Z / bend).sqrt() / r;
        let arc = Span::new(&c, (from, from + TAU - 30.0 * Z / r));
        assert_eq!(read(&arc, &own, band), [Ok(2), Ok(2)], "bend {bend}");
    }
}

/// **Nor is a reflection past the arc's end**, the mirror of
/// `a_reflection_past_a_lines_end_is_not_owed`: an arc `5 ε` long, from one
/// crossing of a line that runs on past it. Red where only the line's end is
/// asked whether the reflection is past it.
#[test]
fn a_reflection_past_an_arcs_end_is_not_owed() {
    let band = Band::new(Z, 10.0 * Z).unwrap();
    let r = 0.5;
    let c = circle(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), r);
    let arc = Span::new(&c, (0.0, 5.0 * Z / r));
    for sag in [2.0, 5.0, 9.0, 1e3] {
        let turn = (2.0 * sag * Z / r).sqrt();
        let dir = Vec3::new(-turn.sin(), turn.cos(), 0.0);
        let l = line(Point3::new(r, 0.0, 0.0), dir);
        let own = Span::new(&l, (-0.2, 0.2));
        assert_eq!(read(&arc, &own, band), [Ok(1), Ok(1)], "{sag} ε deep");
    }
}

/// **Three found ends, two at one root and the third at the other, leave none
/// owed.** Red where the first meeting is compared with the second alone: the
/// line's end stands `ε/sin` from its root, and the reflection lands beside it.
#[test]
fn three_ends_at_two_roots_leave_none_owed() {
    let band = Band::new(Z, 10.0 * Z).unwrap();
    let (r, turn) = (0.5, 3e-3_f64);
    let c = circle(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), r);
    let dir = Vec3::new(-turn.sin(), turn.cos(), 0.0);
    let l = line(Point3::new(r, 0.0, 0.0), dir);
    // The other root, along the line.
    let chord = 2.0 * r * turn.sin();
    let half = 15.0 * Z / r;
    // Off a root by `0.8 ε` across is this far along.
    let off = 0.8 * Z / turn;
    // The gap at the first root, the line's end beside the second.
    let gapped = Span::new(&c, (half, TAU - half));
    let ends = Span::new(&l, (-0.2, chord + off));
    assert_eq!(
        read(&gapped, &ends, band),
        [Ok(3), Ok(3)],
        "a gap and an end"
    );
}
