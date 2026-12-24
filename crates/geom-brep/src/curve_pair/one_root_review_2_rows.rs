//! Second review rows of PR 10287, at `c81d43778d`, on a branch that never
//! merges.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::{Circle, Curve3, Ellipse, Frame};
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};

use super::{Span, meet};

const Z: f64 = 1e-9;

fn flat(x: f64, y: f64, z: f64) -> Frame<f64> {
    let (up, out) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    Frame::new(Point3::new(x, y, z), up, out)
}

fn circle(x: f64, y: f64, z: f64, r: f64) -> Curve3<f64> {
    Curve3::Circle(Circle::new(flat(x, y, z), Size::fixture(r)))
}

fn line(o: Point3<f64>, dir: [f64; 3]) -> Curve3<f64> {
    Curve3::line(o, UnitVec3::squared(Vec3::new(dir[0], dir[1], dir[2])))
}

fn read(a: &Span<'_, f64>, b: &Span<'_, f64>, k: f64) -> [Result<usize, String>; 2] {
    let band = Band::new(Z, k * Z).unwrap();
    [(a, b), (b, a)].map(|(a, b)| {
        meet(a, b, band)
            .map(|m| m.points.len())
            .map_err(|e| format!("{:?}", e.fault))
    })
}

/// **A line in a thin ellipse's own plane, from its tip, stops short of the
/// ellipse's side: one meeting.** `RED` at the head and answered at the first
/// reviewed one. The ellipse is `0.5 mm` by `3 µm`, its tip `8 ε` round, so
/// `κ(e + g) ≤ 1` is not proved and the root past the line's end is read
/// through its window. In the plane `H` does not turn, so the walk's bound
/// holds with no premise. Green with the premise left out.
#[test]
fn a_line_from_a_thin_ellipses_tip_in_its_plane_is_one_meeting() {
    let (a, b) = (2.645e-4, 1.4674e-6);
    let c = Curve3::Ellipse(Ellipse::new(
        flat(0.0, 0.0, 0.0),
        Size::fixture(a),
        Size::fixture(b),
    ));
    let arc = Span::new(&c, (-0.0455, 0.047));
    let turn = 0.233_f64;
    let l = line(Point3::new(a, 0.0, 0.0), [-turn.cos(), turn.sin(), 0.0]);
    for long in [35e-9, 37.5e-9, 40e-9] {
        let own = Span::new(&l, (0.0, long));
        assert_eq!(read(&arc, &own, 10.0), [Ok(1), Ok(1)], "{long:e} long");
    }
}

/// **A near miss short of an ARC's end is not passed over**, the mirror of
/// `a_near_miss_short_of_a_lines_end_is_not_passed_over`: the line runs on and
/// the arc stops `2.37 ε` off. Red where only the first span's ends are asked,
/// which no row of the PR tells.
#[test]
fn a_near_miss_short_of_an_arcs_end_is_not_passed_over() {
    let (r, sag) = (0.5, 2.42 * Z);
    let turn = (2.0 * sag / r).sqrt();
    let chord = 2.0 * r * turn.sin();
    let c = circle(0.0, 0.0, 0.0, r);
    let lean = 1.99 * Z / chord;
    let o = Point3::new(r, 0.0, 0.38 * Z);
    let l = line(o, [-turn.sin(), turn.cos(), lean]);
    let arc = Span::new(&c, (0.0, 2.0 * turn - 6e-9 / r));
    let own = Span::new(&l, (-3e-5, chord + 3e-5));
    for met in read(&arc, &own, 2.335) {
        assert!(met.is_err(), "{met:?}");
    }
}

/// **Two circles one over the other cross twice within the zero, and are not
/// read apart** (`RED`; on main too, by the code): one lies `0.9 ε` over the
/// other's plane, a sliver `0.9 ε` deep between their crossings. With nothing
/// found, the sliver's extreme reads zero in the plane alone and one touch is
/// offered there, `1.27 ε` off, past a band of `K = 1.2`.
#[test]
fn two_stacked_circles_crossings_are_not_lost_to_a_touch() {
    let (r, q) = (0.5, 1.5);
    let c = circle(0.0, 0.0, 0.0, r);
    let other = circle(-(q - r + 0.9 * Z), 0.0, 0.9 * Z, q);
    let (a, b) = (Span::new(&c, (0.0, TAU)), Span::new(&other, (-0.5, 0.5)));
    let got = read(&a, &b, 1.2);
    assert!(got.iter().all(|met| *met != Ok(0)), "{got:?}");
}

/// **A crossing is not lost to the end that a meeting is reported at** (`RED`
/// in one order; on main too, by the code). An arc closes to `0.8 ε`. Its stop
/// is `0.6 ε` off another circle and its start `1.4 ε`. The stop's meeting is
/// reported at the start, and the start's angle is reflected: the other
/// crossing is read `1.4 ε` off, past a band of `K = 1.3`.
#[test]
fn a_nearly_closed_arcs_stop_is_not_reflected_as_its_start() {
    let r = 0.5;
    let c = circle(0.0, 0.0, 0.0, r);
    // Two equal circles that cross square, at `(0, ±r)` turned by 45 degrees.
    let other = circle(r * 2.0_f64.sqrt(), 0.0, 0.0, r);
    let at = core::f64::consts::FRAC_PI_4;
    for way in [1.0, -1.0] {
        // One end `0.6 ε` along past the crossing, the other `1.4 ε`.
        let (near, far) = (at + way * 0.6 * Z / r, at + way * 1.4 * Z / r);
        let span = if way > 0.0 {
            (far, near + TAU)
        } else {
            (near, far + TAU)
        };
        let (arc, own) = (Span::new(&c, span), Span::new(&other, (0.0, TAU)));
        let got = read(&arc, &own, 1.3);
        assert!(got.iter().all(|met| *met != Ok(1)), "{way}: {got:?}");
    }
}
