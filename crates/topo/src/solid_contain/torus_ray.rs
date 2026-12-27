//! **A ray's crossings of a torus**, each with how far along the ray it
//! may lie from where it is stated.
//!
//! The quartic's ladder ([`line_torus_roots`]) counts the roots and
//! proposes where they are. What it hands out is not placed: near a touch
//! the residual is shallow along the ray, and a root is out by the
//! quartic's rounding over that slope. So the surface places it, by one
//! residual ([`super::torus_elevation`]), the reading that says whether a
//! point is on the torus at all.
//!
//! - **The count is read again at the residual's turns**
//!   ([`line_torus_turns`]). Between two neighbouring turns it passes zero
//!   at most once, and beyond the outer ones it is off the tube, so its
//!   side at each turn is the whole of the count. A turn on the surface
//!   within the band is a touch, a pair of roots the ladder may have
//!   counted or missed; a turn definitely to a side leaves none unseen. A
//!   count unlike the ladder's is no answer.
//! - **A root's reach is a bracket on the surface**: a place each side of
//!   it that the band decides off the surface, on the two sides, no
//!   farther than the turns it lies between. How long that is is what the
//!   band leaves open along the ray, and it is long where the ray is
//!   shallow.

use geom_brep::curve_face::line_quadric::{line_torus_roots, line_torus_turns};
use geom_brep::roots::{RootRefusal, Roots, Unsettled};
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Sign};

use super::{SolidPointRead, torus_elevation};

/// A ray's line against a ring torus.
#[derive(Clone, Copy, Debug)]
pub(super) struct TorusRay<T: geom_core::Real> {
    pub(super) line: geom::Line<T>,
    pub(super) torus: geom::Line<T>,
    pub(super) major_radius: T,
    pub(super) minor_radius: T,
}

/// A crossing of the torus: the advance it is stated at, and how far from
/// it along the ray the surface's own may lie.
#[derive(Clone, Copy, Debug)]
pub(super) struct Crossing<T> {
    pub(super) t: T,
    pub(super) slack: T,
}

/// A place on the ray and the side of the torus it is on.
type Sided = (f64, Sign);

impl<T: Decide> TorusRay<T> {
    /// The elevation off the tube at advance `t`, a place the search chose.
    fn elevation(&self, t: f64) -> T {
        let p: Point3<T> = self.line.origin + self.line.dir.get() * T::from_f64(t);
        torus_elevation(self.torus, self.major_radius, self.minor_radius, p)
    }

    /// **The crossings, along the ray**; none is a definite miss.
    ///
    /// # Errors
    ///
    /// The ladder's refusal; a turn, or an end of a bracket, in band
    /// ([`RootRefusal::Escalated`]); a turn on the surface
    /// ([`Unsettled::Tangency`]); a count at the turns unlike the ladder's
    /// ([`Unsettled::CountDisagrees`]).
    pub(super) fn crossings(&self, band: Band) -> Result<Vec<Crossing<T>>, RootRefusal> {
        let (line, torus) = (self.line, self.torus);
        let (major, minor) = (self.major_radius, self.minor_radius);
        let mut roots = match line_torus_roots(line, torus, major, minor, band)? {
            Roots::Certified(found) => found.roots().to_vec(),
            Roots::Miss => Vec::new(),
        };
        let mut sides: Vec<Sided> = vec![(f64::NEG_INFINITY, Sign::Positive)];
        for t in line_torus_turns(line, torus, major, minor) {
            let at = Margin::of(self.elevation(t));
            match decide(SolidPointRead::RayTorusTurn, at, band).map_err(|e| e.erased())? {
                Sign::Zero => return Err(Unsettled::Tangency.into()),
                side => sides.push((t, side)),
            }
        }
        sides.push((f64::INFINITY, Sign::Positive));
        let changes: Vec<[Sided; 2]> = sides
            .windows(2)
            .filter_map(|w| (w[0].1 != w[1].1).then_some([w[0], w[1]]))
            .collect();
        if changes.len() != roots.len() {
            return Err(Unsettled::CountDisagrees {
                certified: roots.len(),
                constructed: changes.len(),
            }
            .into());
        }
        let place = |t: &T| t.middle().unwrap_or(f64::NAN);
        roots.sort_by(|a, b| place(a).total_cmp(&place(b)));
        roots
            .into_iter()
            .zip(changes)
            .map(|(t, [from, to])| {
                // A root stated past its own turns is looked for from the
                // nearer one.
                let near = place(&t).max(from.0).min(to.0);
                let lo = T::from_f64(self.beside(near, -1.0, from, band)?);
                let hi = T::from_f64(self.beside(near, 1.0, to, band)?);
                Ok(Crossing {
                    t,
                    slack: (t - lo).abs().max((hi - t).abs()),
                })
            })
            .collect()
    }

    /// **The nearest place found from `near`, the way `toward`, that the
    /// band decides on `limit`'s side**, at `limit` itself where none is
    /// nearer: a turn, whose side is decided.
    ///
    /// # Errors
    ///
    /// The place's side in band, or not the one it was picked for.
    fn beside(
        &self,
        near: f64,
        toward: f64,
        (limit, side): Sided,
        band: Band,
    ) -> Result<f64, RootRefusal> {
        let row = SolidPointRead::RayTorusSide;
        let mut step = band.escalate();
        loop {
            let t = near + toward * step;
            if (limit - t) * toward <= 0.0 {
                return Ok(limit);
            }
            let at = self.elevation(t);
            // A pick, and no verdict: the place is decided below.
            let clear = match (at.middle(), side) {
                (Some(m), Sign::Negative) => -m,
                (Some(m), _) => m,
                (None, _) => f64::INFINITY,
            };
            if clear > 1.25 * band.escalate() {
                return match decide(row, Margin::of(at), band).map_err(|e| e.erased())? {
                    s if s == side => Ok(t),
                    _ => Err(Unsettled::Meter {
                        row: geom_core::decision::Names::predicate(row),
                    }
                    .into()),
                };
            }
            step *= 1.5;
        }
    }
}

#[cfg(test)]
mod rows {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use core::cmp::Ordering;

    use geom_core::exact::Dyadic;
    use geom_core::{Interval, Point3, Tol, UnitVec3, Vec3};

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
        let (u, v) = (rng.range(0.0, 6.28), rng.range(0.0, 6.28));
        let out = Vec3::new(u.cos(), u.sin(), 0.0);
        let normal = out * v.cos() + Vec3::unit_z() * v.sin();
        let p = Point3::origin() + out * size.0 + normal * size.1;
        let (a, b) = normal.orthonormal_basis();
        let turn = rng.range(0.0, 6.28);
        let along = a * turn.cos() + b * turn.sin();
        let dir = UnitVec3::along(along * lean.cos() - normal * lean.sin());
        ray(p - dir.get() * back, dir, size)
    }

    /// **Every crossing's bracket holds the surface's own crossing**: the
    /// exact side of the tube differs between its two ends, on rays down
    /// to a thousandth of a radian off the surface, from up to a kilometre
    /// away, at tubes from a centimetre to a hundred metres; and as many
    /// are found as there are changes of side. *Breaks if* the slack is
    /// the advance's rounding, which is short of a shallow root's error.
    #[test]
    fn a_crossings_bracket_holds_the_exact_crossing() {
        let mut rng = test_utils::fuzz::Rng::from_seed(0x7035);
        let (mut found, mut refused, mut past) = (0, 0, 0);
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
            assert!(crossings.len() % 2 == 0, "{ray:?}: {crossings:?}");
            for (i, c) in crossings.iter().enumerate() {
                let (from, to) = if i % 2 == 0 {
                    (Ordering::Greater, Ordering::Less)
                } else {
                    (Ordering::Less, Ordering::Greater)
                };
                // The two ends, a rounding of the advance out.
                let (lo, hi) = ((c.t - c.slack).next_down(), (c.t + c.slack).next_up());
                assert_eq!(
                    (side(&ray, lo), side(&ray, hi)),
                    (from, to),
                    "crossing {i} of {crossings:?} on {ray:?}"
                );
                let hand = geom_core::rounding_charge(c.t.abs());
                past += usize::from(side(&ray, c.t - hand) == side(&ray, c.t + hand));
                found += 1;
            }
        }
        println!("{found} crossings, {refused} rays refused, {past} past their advance's rounding");
        assert!(found > 4_000, "{found} found, {refused} refused");
        assert!(
            past > 0,
            "no root is out by more than its advance's rounding"
        );
    }

    /// **A ray that passes the tube within the band is no answer, on
    /// either side of it**, and one past the band is counted: tangent rays
    /// moved off the surface or into it by `depth`. *Breaks if* the ladder's
    /// count stands unread: it certifies a miss on rays that pass the tube
    /// at less than the band.
    #[test]
    fn a_touch_is_a_refusal_and_never_a_count() {
        let mut rng = test_utils::fuzz::Rng::from_seed(0x70c4);
        let (mut touched, mut answered, mut ladder) = (0, 0, 0);
        for _ in 0..4_000 {
            let minor = rng.log_uniform(1e-1, 1e2);
            let size = (minor * rng.log_uniform(1.05, 10.0), minor);
            let mut tangent = leaning(&mut rng, size, 0.0, 0.0);
            let p = tangent.line.origin;
            let out = Vec3::new(p.x, p.y, 0.0).normalize();
            let normal = (p - (Point3::origin() + out * size.0)).normalize();
            let depth = band().escalate() * rng.log_uniform(1e-2, 1e2);
            let depth = if rng.range(0.0, 1.0) < 0.5 {
                depth
            } else {
                -depth
            };
            let back = rng.range(0.0, 10.0 * minor);
            tangent.line.origin = p + normal * depth - tangent.line.dir.get() * back;
            // The ray's distance off the tube along itself has its extreme at
            // the touch only where the surface bends one way there.
            let (nearest, least) = (-200..=200)
                .map(|i| back + f64::from(i) * 1e-3 * minor)
                .map(|t| (t, tangent.elevation(t).abs()))
                .fold((0.0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
            if (nearest - back).abs() > 1e-6 * minor || least < 0.5 * depth.abs() {
                continue;
            }
            if least > 0.98 * band().escalate() {
                continue;
            }
            touched += 1;
            let read = tangent.crossings(band());
            answered += usize::from(read.is_ok());
            let alone = line_torus_roots(tangent.line, tangent.torus, size.0, size.1, band());
            ladder += usize::from(alone.is_ok());
        }
        println!("{touched} touches: {answered} answered, {ladder} by the ladder alone");
        assert_eq!(answered, 0, "of {touched} touches");
        assert!(ladder > 0, "the ladder alone answers no touch: {touched}");
    }

    /// **The turns are the exact quartic's**: along a ray the exact side
    /// changes at most once between two neighbours, read at 400 places a
    /// ray.
    #[test]
    fn the_exact_side_changes_at_most_once_between_turns() {
        let mut rng = test_utils::fuzz::Rng::from_seed(0x7012);
        for _ in 0..300 {
            let minor = rng.log_uniform(1e-1, 1e1);
            let size = (minor * rng.log_uniform(1.05, 5.0), minor);
            let (lean, back) = (rng.log_uniform(1e-2, 1.5), rng.range(0.0, 3.0 * size.0));
            let ray = leaning(&mut rng, size, lean, back);
            let turns = line_torus_turns(ray.line, ray.torus, size.0, size.1);
            let reach = 2.0 * (size.0 + size.1);
            let mut last = (0, Ordering::Greater, 0);
            for i in 0..400 {
                let t = back - reach + 2.0 * reach * f64::from(i) / 400.0;
                let piece = turns.iter().filter(|&&turn| turn < t).count();
                let now = side(&ray, t);
                let changes = match (piece == last.0, now == last.1) {
                    (true, true) => last.2,
                    (true, false) => last.2 + 1,
                    (false, _) => 0,
                };
                assert!(changes <= 1, "{ray:?}: {changes} between turns at {t}");
                last = (piece, now, changes);
            }
        }
    }

    /// **The bracket is read at `Interval` too**, and holds the exact
    /// crossing there.
    #[test]
    fn an_enclosures_bracket_holds_the_exact_crossing() {
        let mut rng = test_utils::fuzz::Rng::from_seed(0x70e1);
        let mut found = 0;
        for _ in 0..400 {
            let minor = rng.log_uniform(1e-1, 1e1);
            let size = (minor * rng.log_uniform(1.05, 5.0), minor);
            let ray = leaning(&mut rng, size, 0.3, minor);
            let i = <Interval as geom_core::Real>::from_f64;
            let lift = |l: geom::Line<f64>| geom::Line {
                origin: l.origin.map(i),
                dir: l.dir.fixture_at(i),
            };
            let boxed = TorusRay {
                line: lift(ray.line),
                torus: lift(ray.torus),
                major_radius: i(size.0),
                minor_radius: i(size.1),
            };
            let Ok(crossings) = boxed.crossings(band()) else {
                continue;
            };
            for c in crossings {
                use geom_core::test_support::RawEnds as _;
                let (lo, hi) = ((c.t - c.slack).lo(), (c.t + c.slack).hi());
                assert_ne!(side(&ray, lo), side(&ray, hi), "{ray:?}: [{lo}, {hi}]");
                found += 1;
            }
        }
        assert!(found > 200, "{found}");
    }
}
