//! **A ray's crossings of a torus**, each with the stretch of the ray that
//! holds it and no other.
//!
//! [`line_torus_crossings`] counts them by the ray's side of the tube at each
//! place where its distance off the tube turns. Between two neighbouring turns
//! the distance passes zero at most once, so the turns about a crossing are its
//! stretch, and their sides the way the ray passes the tube there, which is
//! what its order against another crossing is read by ([`super::along`]).

use geom_brep::curve_face::line_quadric::{TorusCrossing, line_torus_crossings};
use geom_brep::roots::RootRefusal;
use geom_core::{Band, Decide, Sign};

use super::along::{Crossing, Stretch};

/// A ray's line against a ring torus.
#[derive(Clone, Copy, Debug)]
pub(super) struct TorusRay<T: geom_core::Real> {
    pub(super) line: geom::Line<T>,
    pub(super) torus: geom::Line<T>,
    pub(super) major_radius: T,
    pub(super) minor_radius: T,
}

impl<T: Decide> TorusRay<T> {
    /// **The crossings, along the ray**; none is a definite miss.
    ///
    /// # Errors
    ///
    /// [`line_torus_crossings`]': a ray that passes the tube within the band.
    pub(super) fn crossings(&self, band: Band) -> Result<Vec<Crossing<T>>, RootRefusal> {
        let radii = (self.major_radius, self.minor_radius);
        let found = line_torus_crossings(self.line, self.torus, radii, band)?;
        Ok(found
            .into_iter()
            .map(|TorusCrossing { t, enters, between }| Crossing {
                t,
                climbs: if enters {
                    Sign::Negative
                } else {
                    Sign::Positive
                },
                stretch: Stretch {
                    from: between.0,
                    to: between.1,
                },
            })
            .collect())
    }
}

#[cfg(test)]
mod rows {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use core::cmp::Ordering;

    use geom_core::exact::Dyadic;
    use geom_core::{Point3, Tol, UnitVec3, Vec3};

    use super::*;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn d(x: f64) -> Dyadic {
        Dyadic::of(x).unwrap()
    }

    /// A ray against the torus about `+z` through the origin.
    fn ray(q: Point3<f64>, dir: UnitVec3<f64>, (major, minor): (f64, f64)) -> TorusRay<f64> {
        TorusRay {
            line: geom::Line { origin: q, dir },
            torus: geom::Line {
                origin: Point3::origin(),
                dir: UnitVec3::exact_z(),
            },
            major_radius: major,
            minor_radius: minor,
        }
    }

    /// **The side of the tube at advance `t`, exactly**: the sign of
    /// `(|p|² + R² − r²)² − 4R²·(x² + y²)` at `p = q + t·d`, every term a
    /// product of the stored numbers.
    fn side(ray: &TorusRay<f64>, t: f64) -> Ordering {
        let (q, dir) = (ray.line.origin, ray.line.dir.get());
        let at = |q: f64, dir: f64| d(q).plus(&d(t).times(&d(dir)));
        let square = |x: &Dyadic| x.times(x);
        let (x, y, z) = (at(q.x, dir.x), at(q.y, dir.y), at(q.z, dir.z));
        let across = square(&x).plus(&square(&y));
        let major = square(&d(ray.major_radius));
        let sum = across
            .plus(&square(&z))
            .plus(&major)
            .minus(&square(&d(ray.minor_radius)));
        square(&sum)
            .minus(&major.times(&across).times(&Dyadic::int(4)))
            .sign()
    }

    /// A ray through a point of the tube, `lean` radians off the surface
    /// there, started `back` metres before it.
    fn leaning(
        rng: &mut test_utils::fuzz::Rng,
        size: (f64, f64),
        lean: f64,
        back: f64,
    ) -> TorusRay<f64> {
        let (u, v) = (
            rng.range(0.0, core::f64::consts::TAU),
            rng.range(0.0, core::f64::consts::TAU),
        );
        let out = Vec3::new(u.cos(), u.sin(), 0.0);
        let normal = out * v.cos() + Vec3::unit_z() * v.sin();
        let p = Point3::origin() + out * size.0 + normal * size.1;
        let (a, b) = normal.orthonormal_basis();
        let turn = rng.range(0.0, core::f64::consts::TAU);
        let along = a * turn.cos() + b * turn.sin();
        let dir = UnitVec3::along(along * lean.cos() - normal * lean.sin());
        ray(p - dir.get() * back, dir, size)
    }

    /// **The crossings are every one there is, each alone between the turns
    /// about it, and the ray passes the tube there the way it is said to**,
    /// by the exact side of the tube, on rays down to a thousandth of a
    /// radian off the surface, from up to a kilometre away, at tubes from a
    /// centimetre to a hundred metres. *Breaks if* a pair of the four that a
    /// ray through both sides of the tube makes is left out.
    #[test]
    fn a_crossing_lies_between_the_turns_about_it() {
        let mut rng = test_utils::fuzz::Rng::from_seed(0x7035);
        let (mut found, mut refused, mut fours) = (0, 0, 0);
        for _ in 0..4_000 {
            let minor = rng.log_uniform(1e-2, 1e2);
            let size = (minor * rng.log_uniform(1.05, 10.0), minor);
            let lean = rng.log_uniform(1e-3, 1.5);
            let back = rng.log_uniform(1e-2, 1e3);
            let ray = leaning(&mut rng, size, lean, back);
            let Ok(crossings) = ray.crossings(band()) else {
                refused += 1;
                continue;
            };
            // The side changes at the crossings and nowhere else: read at 64
            // places over the ring's reach, none the one it was drawn to cross.
            let (reach, mut last) = (2.0 * (size.0 + size.1), (0, Ordering::Greater));
            for i in 0..64 {
                let t = back - reach + 2.0 * reach * (f64::from(i) + 0.5) / 64.0;
                let now = (crossings.iter().filter(|c| c.t < t).count(), side(&ray, t));
                assert_eq!(
                    now.1 == Ordering::Greater,
                    now.0 % 2 == 0,
                    "{ray:?}: {crossings:?} at {t}, after {last:?}"
                );
                last = now;
            }
            for (i, c) in crossings.iter().enumerate() {
                let (from, to) = if i % 2 == 0 {
                    (Ordering::Greater, Ordering::Less)
                } else {
                    (Ordering::Less, Ordering::Greater)
                };
                let end = |t: Option<f64>| t.map_or(Ordering::Greater, |t| side(&ray, t));
                let climbs = if i % 2 == 0 {
                    Sign::Negative
                } else {
                    Sign::Positive
                };
                assert_eq!(
                    (end(c.stretch.from), end(c.stretch.to), c.climbs),
                    (from, to, climbs),
                    "crossing {i} of {crossings:?} on {ray:?}"
                );
                found += 1;
            }
            fours += usize::from(crossings.len() == 4);
        }
        println!("{found} crossings, {fours} rays with four, {refused} refused");
        assert!(found > 4_000, "{found} found, {refused} refused");
        assert!(fours > 100, "{fours} rays with four");
    }
}
