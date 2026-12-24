//! NEVER MERGE AS IT STANDS: rows of the second read of PR 10287, at
//! `c81d43778`, for the implementer to take in: green there, and red for a
//! mutant of `pose.rs` that all of `curve_pair`'s rows leave green. The rows of
//! the first read are in `found_meeting_rows` now.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::{Circle, Curve3, Frame};
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};

use super::{Span, meet};

const Z: f64 = 1e-9;

fn v([x, y, z]: [f64; 3]) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// The circle of radius `r` about the origin in `z = 0`, its angle from `+x`.
fn circle(r: f64) -> Curve3<f64> {
    let frame = Frame::new(
        Point3::new(0.0, 0.0, 0.0),
        v([0.0, 0.0, 1.0]),
        v([1.0, 0.0, 0.0]),
    );
    Curve3::Circle(Circle::new(frame, Size::fixture(r)))
}

fn line(origin: Point3<f64>, dir: [f64; 3]) -> Curve3<f64> {
    Curve3::line(origin, UnitVec3::squared(v(dir)))
}

/// How many meetings each order lists, `None` where it refuses.
fn counts(a: &Span<'_, f64>, b: &Span<'_, f64>, band: Band) -> [Option<usize>; 2] {
    [meet(a, b, band), meet(b, a, band)].map(|m| m.ok().map(|m| m.points.len()))
}

/// **A line's touch counts how far it lies over the conic's plane.** A line
/// cuts a sliver `0.6 ε` deep off a circle and lies `up` over its plane; the
/// circle's arc comes round to a gap at one crossing, so both its ends are
/// found. `0.9 ε` over, the two are `1.08 ε` apart between the crossings: in
/// the band's gap, and one meeting or two is undecided. In the plane they are
/// one stretch. Red where the line's touch is read in the plane alone, which
/// answers the first with the arc's ends.
#[test]
fn a_lines_touch_counts_its_height_over_the_plane() {
    let band = Band::new(Z, 10.0 * Z).unwrap();
    let r = 0.5;
    let c = circle(r);
    let at = ((r - 0.6 * Z) / r).acos();
    let half = 15.0 * Z / r;
    let arc = Span::new(&c, (at + half, at + TAU - half));
    let over = |up: f64| {
        let l = line(Point3::new(r - 0.6 * Z, 0.0, up), [0.0, 1.0, 0.0]);
        counts(&arc, &Span::new(&l, (-0.2, 0.2)), band)
    };
    assert_eq!(over(0.9 * Z), [None; 2], "over the plane");
    let flat = over(0.0);
    assert!(flat.iter().all(Option::is_some), "in it: {flat:?}");
}
