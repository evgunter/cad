//! **A window the curve × face table refuses is never dropped for the
//! sign of the carrier's speed floor.** The floor
//! (`NurbsCurve3::speed_lower_bound`) is signed: where a carrier's
//! velocity turns by more than a right angle inside one of its pieces it
//! is below zero, though the curve's speed is not. `on_span` reads
//! whether a window meets the span as `gap · floor`, so a floor below
//! zero turns the reading over, every refused window misses the span and
//! the table answers "no meeting" where it had refused.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_brep::curve_face::cross;
use geom_brep::curve_pair::Span;
use geom_core::spline::KnotVector;
use geom_core::spline::derivative::row_product;
use geom_core::{Band, Point3, Vec3};

/// The cubic `x(t)` of controls `0, 1 + q, −q, 1`, `z = (2t − 1)²`, its
/// degree raised to `d` by a positive factor, which moves no point: it
/// touches the plane `z = 0` once, at `t = ½`, turning back on itself
/// there.
fn turning_back(q: f64, d: usize) -> NurbsCurve3<f64> {
    let factor: Vec<f64> = (0..=d - 3).map(|i| [1.0, 1.25, 0.875][i % 3]).collect();
    let raised = |row: [f64; 4]| row_product(&row, &factor).unwrap();
    let third = -1.0 / 3.0;
    let (x, z, w) = (
        raised([0.0, 1.0 + q, -q, 1.0]),
        raised([1.0, third, third, 1.0]),
        raised([1.0; 4]),
    );
    let control = (0..=d)
        .map(|i| Point3::new(x[i] / w[i], 0.0, z[i] / w[i]))
        .collect();
    NurbsCurve3::new(KnotVector::bezier(d, (0.0, 1.0)).unwrap(), control, w).unwrap()
}

/// The touch is a meeting or a refusal, at every degree and on both
/// sides of the floor's zero. Red at `q = 1e-3` from degree 3 (and on the
/// merge base through degree 28; it refused past it, where the floor was
/// NaN).
#[test]
fn a_touch_is_never_answered_as_no_meeting() {
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    let band = Band::new(1e-9, 1e-8).unwrap();
    let mut lost = Vec::new();
    for q in [-1e-3, 1e-3] {
        for d in [3, 20, 28, 29, 40] {
            let net = turning_back(q, d);
            let floor = net.speed_lower_bound().get();
            let carrier = Curve3::Nurbs(Arc::new(net));
            if let Ok(found) = cross(&Span::new(&carrier, (0.0, 1.0)), &plane, band)
                && found.meetings.is_empty()
            {
                lost.push((q, d, floor));
            }
        }
    }
    assert!(
        lost.is_empty(),
        "no meeting at (q, degree, floor): {lost:?}"
    );
}
