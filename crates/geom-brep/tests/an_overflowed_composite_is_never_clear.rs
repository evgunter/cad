//! **An overflowed numerator is never read as a side of the band.** At
//! `f64` the binomials of a torus's composite are finite through carrier
//! degree 257, and their products with a coefficient are not: a numerator
//! coefficient past the range is `+∞`, which reads as definitely past any
//! band, so a piece that holds crossings reads clear and the table answers
//! "no meeting". A straight segment's numerators do not overflow there,
//! so a row of segments does not see it.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_brep::curve_face::cross;
use geom_brep::curve_pair::Span;
use geom_core::spline::KnotVector;
use geom_core::spline::derivative::row_product;
use geom_core::{Band, Point3, Tol, Vec3};

/// A conic that crosses a ring of 100 m by 0.1 m twice, its degree raised
/// by a positive factor, which moves no point: at degree 2 the table finds
/// both crossings, and past the range it refuses.
#[test]
fn a_conic_whose_composite_overflows_is_refused() {
    let ring = Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.1, 0.2, 0.3), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(100.0, 0.1, Tol::witness()),
    };
    let ends = [
        [100.1834327455853, 1.9119768339418488, 0.489044191521354],
        [99.51631808513943, 10.07520608938815, 0.2597624066264294],
        [91.79354547158258, 40.54217184898401, 0.38253019540809385],
    ];
    let shoulder = 0.996832090695176;
    let meetings = |d: usize| {
        let factor: Vec<f64> = (0..=d - 2).map(|i| [1.0, 1.25, 0.875][i % 3]).collect();
        let raised = |c: usize| {
            let at = |p: [f64; 3]| if c == 3 { 1.0 } else { p[c] };
            let row = [at(ends[0]), at(ends[1]) * shoulder, at(ends[2])];
            row_product(&row, &factor).unwrap()
        };
        let [x, y, z, w] = [raised(0), raised(1), raised(2), raised(3)];
        let control = (0..=d)
            .map(|i| Point3::new(x[i] / w[i], y[i] / w[i], z[i] / w[i]))
            .collect();
        let knots = KnotVector::bezier(d, (0.0, 1.0)).unwrap();
        let carrier = Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, control, w).unwrap()));
        cross(
            &Span::new(&carrier, (0.0, 1.0)),
            &ring,
            Band::new(1e-9, 1e-8).unwrap(),
        )
        .ok()
        .map(|found| found.meetings.len())
    };
    assert_eq!(meetings(2), Some(2));
    for degree in [254, 257] {
        assert_eq!(meetings(degree), None, "degree {degree}");
    }
}
