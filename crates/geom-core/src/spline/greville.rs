//! **The Greville abscissae, and the linear-precision hull they give.**
//!
//! `ξᵢ`, the mean of the `p` knots `k[i+1..=i+p]`, is where a B-spline
//! basis places its control point `i`: `Σ Nᵢ(t)·M(ξᵢ) = M(t)` for every
//! affine `M` and every `t` of the domain (linear precision). So a
//! polynomial spline `C = Σ Nᵢ·cᵢ` stands within
//! `maxᵢ |cᵢ − M(ξᵢ)|` of `M` over its whole domain, the `Nᵢ` being
//! nonnegative and summing to 1.
//!
//! # Rounding
//!
//! Both are computed in the scalar's own arithmetic. At an enclosure
//! scalar each operation rounds outward, so an abscissa encloses the
//! mean and the hull's upper end is a proved bound, for every member of
//! the family that the inputs stand for. At a point scalar each rounds
//! to nearest, so an abscissa may lie a few ulps off the mean (outside
//! the hull of its own knots, even), and the hull a few ulps of the
//! coordinates below the supremum: a caller that has to prove a bound
//! asks at [`crate::Interval`].
//!
//! One case has no rounding at any scalar: an abscissa whose `p` knots
//! are one run (each end of the domain, and an interior knot of
//! multiplicity `p`) IS that knot. The rounded mean of `p` equal doubles
//! need not be that double.

use super::knot_values::Knots;
use super::knots::{KnotStructure, KnotVector};
use super::locate::SpanLocate;
use super::weights::Weights;
use crate::linalg::{Point3, Vec3};
use crate::real::Real;

impl KnotStructure {
    /// [`KnotVector::greville_abscissae`] of `values` standing on these
    /// runs: the knots themselves, or a reading of them (their brackets'
    /// middles, say).
    ///
    /// # Panics
    ///
    /// Where `values` is not one value per knot.
    pub fn greville_abscissae<'a, T: Real>(
        &'a self,
        values: &'a [T],
    ) -> impl ExactSizeIterator<Item = T> + 'a {
        assert_eq!(values.len(), self.len(), "one value per knot");
        let p = self.degree();
        (0..self.control_count()).map(move |i| {
            // Nonempty: a clamped structure's degree is at least 1.
            let first = values[i + 1];
            if self.same_run(i + 1, i + p) {
                return first;
            }
            let sum = values[i + 2..=i + p].iter().fold(first, |sum, k| sum + *k);
            sum / T::integer(p)
        })
    }
}

impl KnotVector {
    /// **The Greville abscissae** (module docs, [`super::greville`]):
    /// one per control point, ascending up to rounding, the first and the
    /// last the domain's ends exactly.
    pub fn greville_abscissae(&self) -> impl ExactSizeIterator<Item = f64> + '_ {
        self.structure().greville_abscissae(self.knots())
    }
}

impl<T: Real> Knots<T> {
    /// [`KnotVector::greville_abscissae`] of the knots as held.
    pub fn greville_abscissae(&self) -> impl ExactSizeIterator<Item = T> + '_ {
        self.structure().greville_abscissae(self.values())
    }
}

/// **An affine map of a parameter into space**,
/// `M(t) = origin + step·((t − start) / per)`: at `start` it is `origin`,
/// and `per` further on it has gone `step`.
///
/// A `per` of zero, or at an enclosure scalar one with zero among its
/// members, is no map: [`linear_precision_hull`] against it is infinite or
/// poison wherever `step` is not zero, so no bound is read off it.
#[derive(Clone, Copy, Debug)]
pub struct AffineMap<T: Real> {
    /// Where the map stands at `start`.
    pub origin: Point3<T>,
    /// How far it goes while the parameter goes `per`.
    pub step: Vec3<T>,
    /// The parameter `origin` is taken at.
    pub start: T,
    /// The parameter length of one `step`.
    pub per: T,
}

impl<T: Real> AffineMap<T> {
    /// `M(t)`.
    pub fn at(&self, t: T) -> Point3<T> {
        self.origin + self.step * ((t - self.start) / self.per)
    }
}

/// **The linear-precision hull**: `maxᵢ |cᵢ − M(ξᵢ)|`, a bound on
/// `|C(t) − M(t)|` over the whole domain of the spline `C` of `knots`,
/// `weights` and `control` (module docs, which say what it promises of
/// rounding at each scalar). It says nothing past the domain's ends.
///
/// `None` where the weights are not one constant
/// ([`Weights::constant`]): linear precision is a fact of the polynomial
/// basis, and a rational one does not have it. A poisoned input poisons
/// the hull, and is never dropped from the maximum.
///
/// # Panics
///
/// Where `control` is not one point per control point of `knots`.
pub fn linear_precision_hull<T: SpanLocate>(
    knots: &Knots<T>,
    weights: &Weights<T>,
    control: &[Point3<T>],
    map: &AffineMap<T>,
) -> Option<T> {
    let abscissae = knots.greville_abscissae();
    assert_eq!(control.len(), abscissae.len(), "one point per control");
    weights.constant()?;
    Some(
        control
            .iter()
            .zip(abscissae)
            .fold(T::zero(), |hull, (c, xi)| {
                hull.max((*c - map.at(xi)).norm())
            }),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::dual::Dual64;
    use crate::interval::Interval;
    use crate::interval::certification::Certification as _;
    use crate::scalar_map::Included;
    use crate::spline::basis;
    use crate::spline::compose::exact_q::Q;
    use crate::test_support::RawEnds as _;

    /// A cubic with an interior knot of multiplicity 1, 2 and 3. Three of
    /// `0.7` sum to a double whose third is not `0.7`.
    fn knots() -> KnotVector {
        let k = [
            0.1, 0.1, 0.1, 0.1, 0.3, 0.45, 0.45, 0.7, 0.7, 0.7, 1.1, 1.1, 1.1, 1.1,
        ];
        KnotVector::clamped(k.to_vec(), 3).unwrap()
    }

    /// **An abscissa whose knots are one run is that knot to the bit**, at
    /// `f64` and at `Interval` (a point, no width gained).
    #[test]
    fn a_run_of_full_multiplicity_is_its_own_abscissa() {
        assert_ne!(
            ((0.7_f64 + 0.7 + 0.7) / 3.0).to_bits(),
            0.7_f64.to_bits(),
            "the fixture's mean is not its knot"
        );
        let knots = knots();
        let at: Vec<f64> = knots.greville_abscissae().collect();
        assert_eq!(at.len(), knots.control_count());
        for (i, k) in [(0, 0.1_f64), (6, 0.7), (9, 1.1)] {
            assert_eq!(at[i].to_bits(), k.to_bits(), "abscissa {i}");
        }
        assert!(at.windows(2).all(|w| w[0] < w[1]), "ascending: {at:?}");
        let held = Knots::from(knots).included::<Interval>();
        let at: Vec<Interval> = held.greville_abscissae().collect();
        for (i, k) in [(0, 0.1), (6, 0.7), (9, 1.1)] {
            assert_eq!((at[i].lo(), at[i].hi()), (k, k), "abscissa {i}");
        }
    }

    /// The abscissae move with the knots: the mean of the tangents.
    #[test]
    fn the_abscissae_carry_the_knots_tangents() {
        let run = |x: f64, d: f64, m: usize| {
            (Dual64::new(x, d), core::num::NonZeroUsize::new(m).unwrap())
        };
        let knots = Knots::new(
            vec![run(0.0, 0.0, 3), run(0.5, 1.0, 1), run(1.0, 4.0, 3)],
            2,
        )
        .unwrap();
        let at: Vec<_> = knots
            .greville_abscissae()
            .map(|x| (x.value, x.deriv))
            .collect();
        assert_eq!(at, [(0.0, 0.0), (0.25, 0.5), (0.75, 2.5), (1.0, 4.0)]);
    }

    fn map() -> AffineMap<f64> {
        AffineMap {
            origin: Point3::new(0.3, -1.7, 4.1),
            step: Vec3::new(1.3, 0.7, -2.9),
            start: 0.1,
            per: 0.9,
        }
    }

    fn at_interval(
        knots: &KnotVector,
        control: &[Point3<f64>],
        weights: &[f64],
        map: &AffineMap<f64>,
    ) -> Option<Interval> {
        let p = Interval::point;
        linear_precision_hull(
            &Knots::from(knots.clone()).included(),
            &Weights::new(weights.to_vec()).unwrap().included(),
            &control.iter().map(|c| c.map(p)).collect::<Vec<_>>(),
            &AffineMap {
                origin: map.origin.map(p),
                step: map.step.map(p),
                start: p(map.start),
                per: p(map.per),
            },
        )
    }

    /// A cubic on uneven knots whose sums are multiples of 3, and its
    /// abscissae written out.
    fn uneven() -> (KnotVector, [f64; 10]) {
        let k = [
            0.0, 0.0, 0.0, 0.0, 3.0, 6.0, 6.0, 15.0, 15.0, 15.0, 24.0, 24.0, 24.0, 24.0,
        ];
        (
            KnotVector::clamped(k.to_vec(), 3).unwrap(),
            [0.0, 1.0, 3.0, 5.0, 9.0, 12.0, 15.0, 18.0, 21.0, 24.0],
        )
    }

    /// The mean of each control point's `p` own knots, at uneven knots.
    #[test]
    fn the_abscissae_are_the_means_of_each_control_points_knots() {
        let (knots, at) = uneven();
        assert_eq!(knots.greville_abscissae().collect::<Vec<_>>(), at);
        let held = Knots::from(knots);
        assert_eq!(held.greville_abscissae().collect::<Vec<_>>(), at);
    }

    /// **The hull bounds the spline's distance from the map everywhere**,
    /// read at `Interval` against the spline itself evaluated there, and
    /// sees one control point moved by exactly its move. The control
    /// points on the map, placed by written abscissae, give a hull of
    /// rounding alone.
    #[test]
    fn the_hull_bounds_the_distance_from_the_map() {
        let (knots, at) = uneven();
        let map = AffineMap {
            start: 0.0,
            per: 24.0,
            ..map()
        };
        let on = at.map(|x| map.at(x));
        let ones = vec![1.0; on.len()];
        let none = at_interval(&knots, &on, &ones, &map).unwrap();
        assert!(none.hi() < 1e-14, "on the map: {none:?}");
        for moved in 0..on.len() {
            let mut control = on;
            control[moved] = control[moved] + Vec3::new(0.0, 0.25, 0.0);
            let hull = at_interval(&knots, &control, &ones, &map).unwrap();
            assert!((hull.hi() - 0.25).abs() < 1e-14, "{moved}: {hull:?}");
            let mut far = 0.0_f64;
            for step in 0..=200 {
                let t = 0.12 * f64::from(step);
                let span = knots.span_at(t.min(24.0)).unwrap();
                let n = basis::basis_funs(span, t);
                let c = span
                    .window()
                    .zip(&n)
                    .fold(Vec3::new(0.0, 0.0, 0.0), |sum, (i, n)| {
                        sum + (control[i] - Point3::origin()) * *n
                    });
                far = far.max((c - (map.at(t) - Point3::origin())).norm());
            }
            assert!(far > 0.05 && far <= hull.hi() + 1e-14, "{moved}: {far}");
        }
    }

    /// **The outward rounding is what proves the bound.** A degree-1
    /// spline stands at its control point at a knot, so the control's
    /// distance from the map there, in exact rationals, is one the spline
    /// reaches. Over these knots the hull at `f64` falls below it at some,
    /// and the hull at `Interval` at none.
    #[test]
    fn the_hull_at_an_enclosure_is_never_below_a_distance_the_spline_reaches() {
        let q = Q::from_f64;
        let map = AffineMap {
            origin: Point3::new(0.0, 0.3, 0.0),
            step: Vec3::new(0.0, 1.3, 0.0),
            start: 0.1,
            per: 0.9,
        };
        let exact = |c: f64, t: f64| {
            let along = q(t).sub(&q(map.start)).div(&q(map.per));
            q(c).sub(&q(map.origin.y).add(&q(map.step.y).mul(&along)))
        };
        let mut below = 0;
        for i in 1..40_i32 {
            let t = 0.1 + f64::from(i) / 40.0;
            let knots = KnotVector::clamped(vec![0.1, 0.1, t, 1.1, 1.1], 1).unwrap();
            // The middle control stands well off the map and the ends on it
            // to rounding, so the middle one is the hull.
            let c = map.at(t).y + 0.7;
            let control = [map.at(0.1).y, c, map.at(1.1).y].map(|y| Point3::new(0.0, y, 0.0));
            let reached = exact(c, t);
            let short = |hull: f64| reached.cmp_f64(hull).is_gt();
            let point = linear_precision_hull(
                &Knots::from(knots.clone()),
                &Weights::new(vec![1.0; 3]).unwrap(),
                &control,
                &map,
            );
            below += u32::from(short(point.unwrap()));
            let proved = at_interval(&knots, &control, &[1.0; 3], &map).unwrap();
            assert!(!short(proved.hi()), "knot {t}: {proved:?}");
        }
        assert!(below > 0, "no knot shows the rounding this row is about");
    }

    /// **A map of no length bounds nothing**: the hull against it is no
    /// finite number, at a point or at an enclosure that reaches zero.
    #[test]
    fn a_map_of_no_length_has_no_finite_hull() {
        let (knots, control) = (knots(), vec![map().origin; 10]);
        for start in [0.1, 0.0] {
            let still = AffineMap {
                per: 0.0,
                start,
                ..map()
            };
            let hull = linear_precision_hull(
                &Knots::from(knots.clone()),
                &Weights::new(vec![1.0; 10]).unwrap(),
                &control,
                &still,
            );
            assert!(!hull.unwrap().is_finite(), "from {start}: {hull:?}");
            let hull = at_interval(&knots, &control, &[1.0; 10], &still).unwrap();
            assert!(!hull.hi().is_finite(), "from {start}: {hull:?}");
            let p = Interval::point;
            let around = AffineMap {
                origin: still.origin.map(p),
                step: still.step.map(p),
                start: p(start),
                per: Interval::from_bounds(-1e-3, 1e-3),
            };
            let hull = linear_precision_hull(
                &Knots::from(knots.clone()).included(),
                &Weights::new(vec![1.0; 10]).unwrap().included(),
                &control.iter().map(|c| c.map(p)).collect::<Vec<_>>(),
                &around,
            );
            assert!(!hull.unwrap().hi().is_finite(), "around zero: {hull:?}");
        }
    }

    /// One constant weight is the polynomial, to the bit; two weights an
    /// ulp apart have no hull.
    #[test]
    fn only_a_constant_weight_has_a_hull() {
        let map = map();
        let control: Vec<_> = (0..10_u8)
            .map(|i| Point3::new(f64::from(i), 0.0, 0.0))
            .collect();
        let read = |w: &[f64]| at_interval(&knots(), &control, w, &map).map(|h| (h.lo(), h.hi()));
        assert!(read(&[1.0; 10]).is_some());
        assert_eq!(read(&[3.0; 10]), read(&[1.0; 10]));
        let mut weights = [1.0_f64; 10];
        weights[4] = weights[4].next_up();
        assert_eq!(read(&weights), None);
    }

    /// A control point that is no number leaves no number behind it,
    /// whichever it is.
    #[test]
    fn a_poisoned_control_point_poisons_the_hull() {
        let map = map();
        for bad in 0..10 {
            let mut control = vec![map.origin; 10];
            control[bad].y = f64::NAN;
            let hull = linear_precision_hull(
                &Knots::from(knots()),
                &Weights::new(vec![1.0; 10]).unwrap(),
                &control,
                &map,
            );
            assert!(hull.unwrap().is_nan(), "control {bad}");
        }
    }
}
