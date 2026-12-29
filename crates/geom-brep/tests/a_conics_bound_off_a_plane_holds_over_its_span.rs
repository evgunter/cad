//! **`conic_off_plane` bounds a conic's distance from a plane over its whole
//! span**, and not at its middle or its samples alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, Frame, Surface};
use geom_brep::conic_off_plane;
use geom_core::interval::certified_lo;
use geom_core::{Interval, Point3, Real, Size, Vec3};

fn v3(x: f64, y: f64, z: f64) -> Vec3<Interval> {
    Vec3::new(x, y, z).map(Interval::from_f64)
}

/// Circles of radius 2 and ellipses of semi-axes 2 and 0.5 about a point `lift`
/// over the plane `z = 0`, their axis leaning `lean` from its normal, over a
/// short arc, a half turn, all but a turn and a turn, from three starts: the
/// bound is no less than the conic's distance at any of 257 parameters, and no
/// more than four times the greatest; the plane's origin is off
/// the conic's centre. Red
/// if the conic is read at one place of its span, or a term of its height is
/// left out.
#[test]
fn a_conics_bound_holds_at_every_sample_of_its_span() {
    let iv = Interval::from_f64;
    let floor = Surface::Plane {
        frame: Frame::new(
            Point3::new(iv(0.3), iv(-0.2), iv(0.0)),
            v3(0.0, 0.0, 1.0),
            v3(1.0, 0.0, 0.0),
        ),
    };
    for lean in [0.0, 1e-9, 1e-3, 0.7] {
        for lift in [0.0, 1e-9, -0.4] {
            for semi in [2.0, 0.5] {
                let (sin, cos) = f64::sin_cos(lean);
                let centre = Point3::new(iv(1.0), iv(2.0), iv(lift));
                let (axis, u) = (v3(sin, 0.0, cos), v3(cos, 0.0, -sin));
                let conic = Curve3::ellipse(
                    centre,
                    axis,
                    Size::fixture(iv(2.0)),
                    Size::fixture(iv(semi)),
                    u,
                )
                .expect("a conic");
                for start in [0.0, 1.0, 2.5] {
                    for sweep in [0.2, PI, 6.0, TAU] {
                        let at = |k: u32| start + sweep * f64::from(k) / 256.0;
                        let far = (0..=256)
                            .map(|k| certified_lo(conic.eval(iv(at(k))).z.abs()))
                            .fold(0.0, f64::max);
                        let bound = conic_off_plane(&conic, (iv(start), iv(start + sweep)), &floor)
                            .expect("a finite bound");
                        assert!(
                            far <= bound && bound <= 4.0 * far + 64.0 * f64::EPSILON,
                            "lean {lean}, lift {lift}, semi {semi}, {start} + {sweep}: \
                             {bound:e} for {far:e}"
                        );
                    }
                }
            }
        }
    }
}

/// **A line has no bound here**: the check that reads its ends reads it
/// whole.
#[test]
fn a_line_has_no_bound() {
    let iv = Interval::from_f64;
    let floor = Surface::Plane {
        frame: Frame::new(
            Point3::new(iv(0.0), iv(0.0), iv(0.0)),
            v3(0.0, 0.0, 1.0),
            v3(1.0, 0.0, 0.0),
        ),
    };
    let line = Curve3::line(
        Point3::new(iv(0.0), iv(0.0), iv(0.0)),
        geom_core::UnitVec3::exact_x(),
    );
    assert_eq!(conic_off_plane(&line, (iv(0.0), iv(1.0)), &floor), None);
}
