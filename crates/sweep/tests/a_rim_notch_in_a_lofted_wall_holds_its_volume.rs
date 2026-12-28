//! **A notch through a loft's rim holds its closed form at the coarsest
//! resolution and at the finest.** What the notch leaves of each wall's top
//! rim is a trim chord along which `v` stands still, which the trimmed
//! quadrature reads along itself, once, and not in a round's pieces.
//!
//! A profile between an upper and a lower arc over the chord `x ∈ [−1, 1]`,
//! lofted straight up to `z = 2`, less the slab `|x| ≤ a`, `z ≥ 2 − d`. So
//! `V = 2·A − d·A_a`, with `A` the profile's area and `A_a` its part over
//! `|x| ≤ a`: two circles' areas under a chord, by hand.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use geom_core::{Arc2, Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment};
use sweep::test_support::{brick, finished, stacked_at};
use topo::BooleanResult;

/// Half the notch's width, off every knot of the walls.
const A: f64 = 0.37;
/// The notch's depth.
const D: f64 = 0.43;

/// `∫_{−a}^{a} y dx` under the arc of bulge `b` that rises over `[−1, 1]`:
/// the circle of radius `(1 + b²)/(2b)` about `(0, b − radius)`.
fn under(b: f64, a: f64) -> f64 {
    let r = (1.0 + b * b) / (2.0 * b);
    2.0 * a * (b - r) + a * (r * r - a * a).sqrt() + r * r * (a / r).asin()
}

/// The area between that arc and its chord.
fn segment(b: f64) -> f64 {
    let r = (1.0 + b * b) / (2.0 * b);
    let angle = 4.0 * b.atan();
    0.5 * r * r * (angle - angle.sin())
}

/// The loft of `outline` to `z = 2` less the notch, at `resolution`: the
/// volume, its pad, and `want` beside them.
fn holds(what: &str, outline: impl Fn() -> ProfileLoop<f64>, area: f64, strip: f64) {
    let t = Tol::witness();
    let sections = [vec![outline()], vec![outline()]];
    let loft = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        1,
        t,
    )
    .unwrap_or_else(|e| panic!("{what} lofts: {e:?}"));
    let loft = finished(what, loft.body.into_body(), t);
    let slab = brick::<f64>((-A, A), (-4.0, 4.0), (2.0 - D, 3.0), t);
    let slab = finished("the notch", slab, t);
    let cut = match topo::subtract(&loft, &slab, t) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what} takes the notch: {other:?}"),
    };
    let want = 2.0 * area - D * strip;
    let finest = 1024.0 * t.eps();
    let mut pads = Vec::new();
    for resolution in [1e-2, 1e-5, finest] {
        let m = topo::mass_properties(&cut, t, topo::test_support::resolution(resolution))
            .unwrap_or_else(|e| panic!("{what} measures at {resolution:e}: {e}"));
        let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
        println!(
            "{what} at {resolution:e}: V = {v} ± {pad:e}, want {want}, {:?}",
            m.stop
        );
        assert!(
            (v - want).abs() <= pad + 1e-12 * want,
            "{what} at {resolution:e}: V = {v} ± {pad:e} excludes {want} ({:?})",
            m.stop
        );
        pads.push(pad);
    }
    assert!(
        pads[0] <= 0.05 * want,
        "{what}: the coarsest answer says something"
    );
    assert!(
        pads[2] <= pads[0],
        "{what}: the finest is no wider than the coarsest"
    );
}

/// A profile of two arcs over `[−1, 1]`, walked counterclockwise.
fn lens(upper: f64, lower: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(1.0, 0.0), upper),
        (Point2::new(-1.0, 0.0), lower),
    ])
}

#[test]
fn a_notch_in_a_loft_of_two_half_circles_holds_its_volume() {
    holds(
        "two half circles",
        || lens(1.0, 1.0),
        PI,
        2.0 * under(1.0, A),
    );
}

/// One arc a full turn long, its seam at angle 1, clear of the notch.
#[test]
fn a_notch_in_a_loft_of_one_full_circle_holds_its_volume() {
    let outline = || {
        let at = Point2::new(1f64.cos(), 1f64.sin());
        let arc = Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: TAU,
        };
        RawLoop::new([(at, Segment::Arc(arc))])
    };
    holds("one full circle", outline, PI, 2.0 * under(1.0, A));
}

/// A flat arc beside one of two hundred degrees, whose walls' weights lie
/// far from each other's.
#[test]
fn a_notch_in_a_loft_of_a_flat_arc_and_a_long_one_holds_its_volume() {
    let (upper, lower) = (1.2, 0.05);
    holds(
        "a flat arc and a long one",
        || lens(upper, lower),
        segment(upper) + segment(lower),
        under(upper, A) + under(lower, A),
    );
}
