//! **A circle's distance from an analytic surface, bounded in closed
//! form** ([`upper`]): one number, read off the circle's own centre, axis
//! and radius, that no point of the circle passes.
//!
//! It is a distance, and not a residual. The implicit forms agree with
//! the distance to first order alone ([`crate::implicit_residual`]), and
//! inside a wall `(ρ² − r²)/2r` is less than `r − ρ`; so a wall's distance
//! is read as `|ρ − r|`, and a tube's or a ball's as a norm less a radius
//! ([`geom_core::radius_gap`]).

use geom::{Circle, Curve3, Surface};
use geom_core::{Point3, Real, UnitVec3, Vec2, Vec3};

/// **A circle's placement against an axis**: the tilt of its own axis
/// times its radius (the amplitude of its height along the axis), its
/// centre's height along it, and its centre's offset across it.
pub(crate) struct Axes<T: Real> {
    pub(crate) tilt: T,
    pub(crate) h0: T,
    pub(crate) w_perp: Vec3<T>,
    pub(crate) offset: T,
}

/// [`Axes`] of `circle` against the axis through `origin` along `dir`.
#[expect(
    clippy::disallowed_methods,
    reason = "a decision on the circle's stored centre, owed a reading through the position (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
pub(crate) fn axes<T: Real>(
    circle: &Circle<T>,
    (origin, dir): (Point3<T>, UnitVec3<T>),
) -> Axes<T> {
    let tilt = circle.radius() * circle.axis().cross(dir.get()).norm();
    let (h0, w_perp) = geom::Line { origin, dir }.param_and_offset(circle.frame().origin());
    Axes {
        tilt,
        h0,
        offset: w_perp.norm(),
        w_perp,
    }
}

impl<T: Real> Axes<T> {
    /// **How far a point of the circle stands from the coaxial circle of its
    /// radius at its centre's height**, at most: `offset + √2·tilt`. That is
    /// a translation by the offset, then a turn of at most a right angle,
    /// whose chord `2ρ·sin(α/2)` is at most `√2·ρ·sin α`.
    pub(crate) fn off_coaxial(&self) -> T {
        self.offset + T::from_f64(core::f64::consts::SQRT_2) * self.tilt
    }
}

/// **An upper bound on the distance from `surface` of every point of
/// `carrier`**, in metres, where `carrier` is a circle and `surface` a
/// plane, a sphere, a cylinder, a cone or a torus. `None` for any other pair, which says
/// nothing of it. It is of the whole circle, so of every span of it.
///
/// Against a plane it is the centre's height and the circle's tilt. Against
/// a surface of revolution the circle is compared with a coaxial one
/// ([`Axes::off_coaxial`]), which has one distance from the surface; a
/// distance is 1-Lipschitz, so the bound is that distance and how far the
/// two circles part. A sphere has every axis, so it is read about the
/// circle's own and nothing turns.
///
/// It holds however the circle is posed, and **is of use only where the
/// circle is coaxial or nearly so**: against a torus it says nothing worth
/// having of the tube's own circle, which stands across the axis
/// ([`crate::curve_face::circle_torus::meridian_deviation`] bounds that
/// pose). Nothing is decided on the way, and over a box each term encloses
/// its value at every member.
pub(crate) fn upper<T: Real>(carrier: &Curve3<T>, surface: &Surface<T>) -> Option<T> {
    let Curve3::Circle(circle) = carrier else {
        return None;
    };
    let rho = circle.radius();
    let about = |frame: geom::Frame<T>| axes(circle, (frame.origin(), frame.axis_unit()));
    Some(match *surface {
        Surface::Plane { frame } => {
            let at = about(frame);
            at.h0.abs() + at.tilt
        }
        Surface::Sphere { frame, radius } => {
            let at = axes(circle, (frame.origin(), circle.axis_unit()));
            Vec2::new(rho, at.h0).radius_gap(radius.get()).abs() + at.offset
        }
        Surface::Cylinder { frame, radius } => {
            (rho - radius.get()).abs() + about(frame).off_coaxial()
        }
        Surface::Cone(cone) => {
            let at = about(cone.held_frame());
            let off = cone.slope().signed_distance(rho, cone.radius_at(at.h0));
            off.abs() + at.off_coaxial()
        }
        Surface::Torus { frame, ring } => {
            let at = about(frame);
            let from_core = Vec2::new(rho - ring.major_radius(), at.h0);
            from_core.radius_gap(ring.minor_radius()).abs() + at.off_coaxial()
        }
        // A spindle is one sheet of its revolved circle, and the nearest point
        // of the whole circle may be on the other. The distance from an ellipse
        // has no closed form, whether it is turned or swept along.
        Surface::Spindle { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => return None,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Size, Tol};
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
            Surface::Cone(cone) => {
                let ((h, rho), k) = (placed(&cone.held_frame()), cone.slope().get());
                let (h, a) = (h + cone.radius() / k, k.atan());
                // From the ruling of the meridian half-plane, or behind
                // the apex from the apex.
                let along = h * a.cos() + rho * a.sin();
                (rho * a.cos() - h * a.sin()).hypot(along.min(0.0))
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
    /// coaxial circle stands exactly there**, against every kind, a cone
    /// held at its apex and at a circle, the circle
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
            let surface = match case % 6 {
                0 => Surface::Plane { frame },
                1 => Surface::Sphere {
                    frame,
                    radius: geom::Radius::fixture(size, tol),
                },
                2 => Surface::Cylinder {
                    frame,
                    radius: geom::Radius::fixture(size, tol),
                },
                3 => Surface::Cone(geom::Cone::at_apex(
                    frame,
                    geom::ConeSlope::fixture_half_angle(r.range(0.1, 1.4)),
                )),
                4 => Surface::Cone(geom::Cone::at_circle(
                    frame,
                    geom::Radius::fixture(size, tol),
                    geom::ConeSlope::fixture_half_angle(r.range(0.1, 1.4)),
                )),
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
