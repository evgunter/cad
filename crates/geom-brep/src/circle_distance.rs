//! **A circle's distance from an analytic surface, bounded in closed
//! form** ([`upper`]): one number, read off the circle's own centre, axis
//! and radius, that no point of the circle passes.
//!
//! It is a distance, and not a residual. The implicit forms agree with
//! the distance to first order alone ([`crate::implicit_residual`]), and
//! inside a wall `(ρ² − r²)/2r` is less than `r − ρ`; so a wall's distance
//! is read as `|ρ − r|`, and a tube's as the residual's numerator over the
//! sum of the two lengths whose squares it parts.

use geom::{Circle, Curve3, Surface};
use geom_core::Real;

/// **An upper bound on the distance from `surface` of every point of
/// `carrier`**, in metres, where `carrier` is a circle and `surface` a
/// plane, a sphere, a cylinder, a cone or a torus. `None` for any other pair, which says
/// nothing of it. It is of the whole circle, so of every span of it.
///
/// Against a plane it is the centre's height and the circle's swing,
/// `ρ|n̂ × â|`. Against a surface of revolution about `â` the circle is
/// compared with the coaxial circle of its radius at its centre's height.
/// Every point of the one stands within `δ` of the other: the centre's
/// offset from the axis, and `√2·ρ|n̂ × â|` for the turn (a turn of at most
/// a right angle, whose chord `2ρ·sin(α/2)` is at most `√2·ρ·sin α`). The
/// coaxial circle has one distance from the surface, and a distance is
/// 1-Lipschitz, so the bound is that distance and `δ`. A sphere has every
/// axis, so it is read about the circle's own and nothing turns.
///
/// It holds however the circle is posed: nothing is decided on the way.
/// Over a box each term encloses its value at every member.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle is placed by the centre it stores: a circle's datum (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
pub(crate) fn upper<T: Real>(carrier: &Curve3<T>, surface: &Surface<T>) -> Option<T> {
    let Curve3::Circle(circle) = carrier else {
        return None;
    };
    let (centre, rho) = (circle.frame().origin(), circle.radius());
    // The centre's height along `axis` and its offset across it.
    let placed = |axis: geom::Line<T>| {
        let (h, across) = axis.param_and_offset(centre);
        (h, across.norm())
    };
    Some(match *surface {
        Surface::Plane { frame } => {
            geom::plane_offset(frame.origin(), frame.axis(), centre).abs()
                + swing(circle, frame.axis())
        }
        Surface::Sphere { frame, radius } => {
            let (h, off) = placed(geom::Line {
                origin: frame.origin(),
                dir: circle.frame().axis_unit(),
            });
            from_radius(rho, h, radius.get()) + off
        }
        Surface::Cylinder { frame, radius } => {
            let (_, off) = placed(frame.axis_line());
            (rho - radius.get()).abs() + strays(circle, frame.axis(), off)
        }
        Surface::Cone { frame, slope } => {
            let (h, off) = placed(frame.axis_line());
            crate::implicit::cone_offset(rho, h.abs(), slope).abs()
                + strays(circle, frame.axis(), off)
        }
        Surface::Torus { frame, ring } => {
            let (major, minor) = (ring.major_radius(), ring.minor_radius());
            let (h, off) = placed(frame.axis_line());
            from_radius(rho - major, h, minor) + strays(circle, frame.axis(), off)
        }
        // A spindle is one sheet of its revolved circle, and the nearest point
        // of the whole circle may be on the other.
        Surface::Spindle { .. }
        | Surface::Spheroid { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => return None,
    })
}

/// `ρ|n̂ × â|`: how far the circle's height along `axis` swings either side
/// of its centre's.
fn swing<T: Real>(circle: &Circle<T>, axis: geom_core::Vec3<T>) -> T {
    circle.radius() * circle.axis().cross(axis).norm()
}

/// [`upper`]'s `δ`: how far a point of `circle` stands from the coaxial
/// circle it is compared with, its centre `off` the axis.
fn strays<T: Real>(circle: &Circle<T>, axis: geom_core::Vec3<T>, off: T) -> T {
    off + T::from_f64(core::f64::consts::SQRT_2) * swing(circle, axis)
}

/// `|√(x² + y²) − r|`, `r` a positive length, as `|x² + y² − r²|` over the
/// sum of the two: a zero of the numerator is then seen as one where the
/// root is a root.
fn from_radius<T: Real>(x: T, y: T, r: T) -> T {
    let squared = x.powi(2) + y.powi(2);
    (squared - r.powi(2)).abs() / (squared.sqrt() + r)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Point3, Size, Tol, UnitVec3, Vec3};
    use test_utils::fuzz::{self, Rng};

    use super::*;

    /// How far `p` stands from `surface`, by its definition.
    fn distance(surface: &Surface<f64>, p: Point3<f64>) -> f64 {
        let placed = |frame: &geom::Frame<f64>| {
            let w = p - frame.origin();
            let h = w.dot(frame.axis());
            (h, (w - frame.axis() * h).norm())
        };
        match surface {
            Surface::Plane { frame } => placed(frame).0.abs(),
            Surface::Sphere { frame, radius } => ((p - frame.origin()).norm() - radius.get()).abs(),
            Surface::Cylinder { frame, radius } => (placed(frame).1 - radius.get()).abs(),
            Surface::Cone { frame, slope } => {
                let ((h, rho), a) = (placed(frame), slope.get().atan());
                // From the nearer ruling of the meridian plane's two.
                let to = |a: f64| (rho * a.cos() - h * a.sin()).abs();
                to(a).min(to(-a))
            }
            Surface::Torus { frame, ring } => {
                let (h, rho) = placed(frame);
                ((rho - ring.major_radius()).hypot(h) - ring.minor_radius()).abs()
            }
            other => panic!("no {:?} is drawn", other.kind()),
        }
    }

    fn unit(r: &mut Rng) -> Vec3<f64> {
        loop {
            let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
            if (0.1..1.0).contains(&v.norm()) {
                return v.normalize();
            }
        }
    }

    /// A frame about `axis`, its reference direction any one across it.
    fn about(r: &mut Rng, origin: Point3<f64>, axis: Vec3<f64>) -> geom::Frame<f64> {
        let across = loop {
            let v = unit(r).cross(axis);
            if v.norm() > 0.1 {
                break v.normalize();
            }
        };
        geom::Frame::new(origin, axis, across)
    }

    /// **No point of a circle stands farther off than its bound, and a
    /// coaxial circle stands exactly there**, against every kind, the circle
    /// leaning and off the axis by nothing, a little, or anyhow. Red where
    /// the lean or the offset is left out, and where a wall's distance is
    /// read as its residual.
    #[test]
    fn no_point_of_a_circle_stands_past_its_bound() {
        let mut r = fuzz::start("circle_distance::upper");
        for case in 0..fuzz::scaled(4000) {
            let tol = Tol::witness();
            let origin = Point3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
            let axis = unit(&mut r);
            let frame = about(&mut r, origin, axis);
            let size = r.range(0.2, 2.0);
            let surface = match case % 5 {
                0 => Surface::Plane { frame },
                1 => Surface::Sphere {
                    frame,
                    radius: geom::Radius::fixture(size, tol),
                },
                2 => Surface::Cylinder {
                    frame,
                    radius: geom::Radius::fixture(size, tol),
                },
                3 => Surface::Cone {
                    frame,
                    slope: geom::ConeSlope::fixture_half_angle(r.range(0.1, 1.4)),
                },
                _ => Surface::Torus {
                    frame,
                    ring: geom::RingTorus::fixture(size, size * r.range(0.05, 0.9), tol),
                },
            };
            let stray = [0.0, 1e-3, 1.0][r.below(3)];
            let leaning = (axis + unit(&mut r) * (0.9 * stray)).normalize();
            let centre = origin + axis * r.range(-1.5, 1.5) + unit(&mut r) * stray;
            let circle = Curve3::Circle(Circle::new(
                about(&mut r, centre, leaning),
                Size::fixture(r.range(0.05, 2.5)),
            ));
            let bound = upper(&circle, &surface).expect("a circle against a drawn kind");
            let most = (0..64)
                .map(|i| distance(&surface, circle.eval(f64::from(i) * 0.1)))
                .fold(0.0, f64::max);
            let at = || format!("{circle:?} {surface:?} ({})", fuzz::replay());
            assert!(most <= bound + 1e-12, "{most:e} past {bound:e}: {}", at());
            if stray == 0.0 {
                assert!(bound <= most + 1e-9, "{bound:e} over {most:e}: {}", at());
            }
        }
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: UnitVec3::exact_x(),
        });
        let flat = Surface::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        assert!(upper(&line, &flat).is_none(), "a line has no bound here");
    }
}
