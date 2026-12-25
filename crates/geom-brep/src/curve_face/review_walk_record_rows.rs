//! **Review row, red at the head it was written against** (PR 11011): what a
//! departure owes where it steps over a window that stands at its own end.
#![allow(clippy::unwrap_used)]

use geom::{Curve3, Surface};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Interval, Point3, Size, Tol, Vec3};

use super::carrier_distance::{Leaves, departure};
use crate::curve_pair::{Span, SpanEnd};

/// The side a circle leaves the wall of radius 1 about `z` to, from its
/// parameter 0. Its radius is 0.5, its centre `(1, 0, 0)`, and its plane is
/// `x = 1` turned by `tilt` about its diameter along `z`: its end `(1, 0, 0.5)`
/// is on the wall at every tilt, and it touches the wall there at none.
fn leaves<T: crate::ScalarLanes>(tilt: T) -> (Option<Leaves>, Recorded) {
    let (k, z) = (T::from_f64, T::zero());
    let (s, c) = tilt.sin_cos();
    let arc = Curve3::circle(
        Point3::new(k(1.0), z, z),
        Vec3::new(-c, s, z),
        Size::fixture(k(0.5)),
        Vec3::new(z, z, k(1.0)),
    );
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(z, z, k(1.0)),
            Vec3::new(k(1.0), z, z),
        ),
        radius: geom::Radius::fixture(k(1.0), Tol::witness()),
    };
    let band = Band::linear(Tol::witness()).unwrap();
    let log = Bracket::open();
    let span = Span::new(&arc, (z, k(1.0)));
    let got = departure(super::CrossRead::Apart, &span, SpanEnd::Start, &wall, band);
    (got.ok(), log.finish())
}

/// **A box holds members that leave to either side, so it is left open.** Tilted
/// one way the arc runs inside the wall and out again, and its member reads the
/// first stretch; the box cannot tell that crossing from the end's own and
/// starts past the window that holds both.
#[test]
fn a_departure_that_steps_over_its_ends_window_rests_on_it() {
    let h = 1e-2;
    let (inward, _) = leaves(-h);
    let (outward, _) = leaves(h);
    assert!(matches!(inward, Some(Leaves::Below)), "{inward:?}");
    assert!(matches!(outward, Some(Leaves::Above)), "{outward:?}");
    let (boxed, log) = leaves(Interval::from_bounds(-h, h));
    assert!(
        boxed.is_none() || !log.escalations.is_empty(),
        "the box answers {boxed:?} and leaves nothing open"
    );
}
