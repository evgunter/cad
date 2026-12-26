//! **An ellipse's arc length, and the two integrals beside it**
//! ([`EllipseArc`]).
//!
//! On the ellipse `(a·cos u, b·sin u)` the speed is `w(u) = √(a²·sin²u +
//! b²·cos²u)`, and what a wall ruled over it measures is `∫w du`,
//! `∫w·cos u du` and `∫w·sin u du`. The last two are elementary; the
//! first is an elliptic integral and has no closed form.
//!
//! **Carlson's forms.** All three are read through the symmetric integrals
//! `R_F(x, y, z)` and `R_D(x, y, z)`, whose duplication replaces each
//! argument by `(x + λ)/4`, `λ = √x√y + √y√z + √z√x`, and brings the
//! three together by a factor of four a step. Each is a mean of its
//! arguments to a negative power, so it lies between that power of their
//! arithmetic mean and of their harmonic one, a bracket that closes as the
//! square of their spread. What the fixed number of steps leaves open is
//! in the reading at an enclosure ([`Real::between`]). Every quantity on
//! the way is a sum of terms of one sign, increasing in each argument, so
//! an enclosure's width does not grow with the steps.
//!
//! **No difference of the semi-axes is divided by**: a circle is read by
//! the same formulas as any other ellipse.

use geom_core::Real;

/// Duplication steps ([`carlson_f`], [`carlson_d`]). A step leaves at most
/// a quarter of the arguments' spread once they are within a factor of
/// each other, and before that takes the square root of their ratio, so
/// this closes the bracket past an `f64`'s digits for semi-axes in any
/// ratio a session box holds.
// work-bound: unspendable — every step is taken, and how wide the integral's bracket is turns on how many
const STEPS: usize = 24;

/// One duplication step's `λ` from the arguments' square roots.
fn lambda<T: Real>([x, y, z]: [T; 3]) -> T {
    x * y + y * z + z * x
}

/// `R_F(x², y², z²)` of the square roots of its arguments, at most one of
/// them zero. Taken by their roots so that an argument that is zero is
/// not differentiated as a root.
fn carlson_f<T: Real>(mut roots: [T; 3]) -> T {
    let quarter = T::from_f64(0.25);
    let mut args = roots.map(|r| r.powi(2));
    for _ in 0..STEPS {
        let l = lambda(roots);
        args = args.map(|x| (x + l) * quarter);
        roots = args.map(Real::sqrt);
    }
    let three = T::from_f64(3.0);
    let [x, y, z] = args;
    let arithmetic = (x + y + z) / three;
    let harmonic = three / (T::one() / x + T::one() / y + T::one() / z);
    let power = |mean: T| T::one() / mean.sqrt();
    T::between(power(arithmetic), power(harmonic))
}

/// `R_D(x², y², z²)` as [`carlson_f`] reads `R_F`, `z` the argument it is
/// not symmetric in, which is not zero.
fn carlson_d<T: Real>(mut roots: [T; 3]) -> T {
    let quarter = T::from_f64(0.25);
    let three = T::from_f64(3.0);
    let mut args = roots.map(|r| r.powi(2));
    let (mut sum, mut scale) = (T::zero(), T::one());
    for _ in 0..STEPS {
        let l = lambda(roots);
        sum = sum + scale / (roots[2] * (args[2] + l));
        scale = scale * quarter;
        args = args.map(|x| (x + l) * quarter);
        roots = args.map(Real::sqrt);
    }
    let five = T::from_f64(5.0);
    let [x, y, z] = args;
    let arithmetic = (x + y + three * z) / five;
    let harmonic = five / (T::one() / x + T::one() / y + three / z);
    let power = |mean: T| T::one() / (mean * mean.sqrt());
    three * sum + scale * T::between(power(arithmetic), power(harmonic))
}

/// **The integrals of an ellipse's speed over an arc of it** (the module
/// docs), for the semi-axes `a` (at `u = 0`) and `b`, both positive.
#[derive(Clone, Copy, Debug)]
pub struct EllipseArc<T> {
    a: T,
    b: T,
    /// The mean speed: the perimeter over a turn.
    mean: T,
}

/// [`EllipseArc::over`]'s three integrals.
#[derive(Clone, Copy, Debug)]
pub struct SpeedIntegrals<T> {
    /// `∫w du`, the arc's signed length.
    pub length: T,
    /// `∫w·cos u du`.
    pub cos: T,
    /// `∫w·sin u du`.
    pub sin: T,
}

impl<T: Real> EllipseArc<T> {
    /// The ellipse of semi-axes `a` and `b`.
    #[must_use]
    pub fn new(a: T, b: T) -> Self {
        let quarter = length_from_vertex(a, b, (T::one(), T::zero()));
        Self {
            a,
            b,
            mean: quarter / (T::pi() / T::from_f64(2.0)),
        }
    }

    /// The ellipse's whole length.
    #[must_use]
    pub fn perimeter(&self) -> T {
        self.mean * T::tau()
    }

    /// **The integrals over the arc that turns `du` from the point whose
    /// eccentric anomaly has the cosine and sine `from` to the one at
    /// `to`**. `du` is signed and may pass any number of turns; it is the
    /// one thing that says how many, so the three must agree.
    ///
    /// The length is the mean speed's share of `du` and the difference of
    /// the periodic rest at the two ends ([`Self::rest`]), so it reads the
    /// ends' places on the ellipse and no branch of their angle. A short
    /// arc's length keeps the digits of the ellipse's size and not of its
    /// own.
    #[must_use]
    pub fn over(&self, from: (T, T), to: (T, T), du: T) -> SpeedIntegrals<T> {
        let half = T::from_f64(0.5);
        let (a, b) = (self.a, self.b);
        // The antiderivatives of `w·cos u` and `w·sin u`:
        // `½(s·w + b²·∫ds/w)` and `−½(c·w + a²·∫dc/w)`, each integral
        // `s·R_F(w², b², b²)`, which holds at `a = b` as anywhere.
        let elementary = |(c, s): (T, T)| {
            let w = ((a * s).powi(2) + (b * c).powi(2)).sqrt();
            (
                s * (w + b.powi(2) * carlson_f([w, b, b])) * half,
                -(c * (w + a.powi(2) * carlson_f([w, a, a])) * half),
            )
        };
        let ((c0, s0), (c1, s1)) = (elementary(from), elementary(to));
        SpeedIntegrals {
            length: self.mean * du + (self.rest(to) - self.rest(from)),
            cos: c1 - c0,
            sin: s1 - s0,
        }
    }

    /// The length from a vertex less the mean speed's share of the angle:
    /// a function of the place on the ellipse, zero at each vertex. Read
    /// from the nearer of the two pairs of vertices, so within an eighth of
    /// a turn of one; the two readings agree everywhere they are both
    /// defined, so where the nearer is open both are right.
    fn rest(&self, (c, s): (T, T)) -> T {
        let from = |a: T, b: T, tangent: T| {
            let cos = T::one() / (T::one() + tangent.powi(2)).sqrt();
            length_from_vertex(a, b, (tangent * cos, cos)) - self.mean * tangent.atan()
        };
        let nearer = s.abs() - c.abs();
        nearer.select_le_zero(from(self.a, self.b, s / c), from(self.b, self.a, -(c / s)))
    }
}

/// The length of the ellipse of semi-axes `a` and `b` from the end of `a`
/// to the angle of the sine and cosine `(sin, cos)`, within a quarter turn:
/// `s·b²·R_F(b²c², w², b²) + s³·(a² − b²)·b²/3·R_D(b²c², w², b²)`.
fn length_from_vertex<T: Real>(a: T, b: T, (sin, cos): (T, T)) -> T {
    let w = ((a * sin).powi(2) + (b * cos).powi(2)).sqrt();
    let roots = [b * cos, w, b];
    let spread = (a - b) * (a + b);
    sin * b.powi(2)
        * (carlson_f(roots) + sin.powi(2) * spread / T::from_f64(3.0) * carlson_d(roots))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Bounds, Dual, Interval, Sym};

    const SECTIONS: [(f64, f64); 6] = [
        (2.0, 1.0),
        (1.0, 2.0),
        (1.0, 1.0),
        (1.0, 1.0 + 1e-13),
        (50.0, 0.5),
        (0.3, 7.0),
    ];
    const SPANS: [(f64, f64); 7] = [
        (0.0, core::f64::consts::TAU),
        (0.2, 0.9),
        (0.5, 3.6),
        (-0.4, 0.4),
        (3.0, -2.0),
        (core::f64::consts::FRAC_PI_4, core::f64::consts::PI),
        (1.0, 1.0 + 1e-3),
    ];

    /// The three integrals by the midpoint of many short Gauss panels: no
    /// part of the forms under test.
    fn oracle(a: f64, b: f64, (u0, u1): (f64, f64)) -> [f64; 3] {
        const X: [f64; 3] = [-0.774_596_669_241_483_4, 0.0, 0.774_596_669_241_483_4];
        const W: [f64; 3] = [5.0 / 9.0, 8.0 / 9.0, 5.0 / 9.0];
        let n = 4_000;
        let h = (u1 - u0) / f64::from(n);
        let mut sums = [0.0; 3];
        for i in 0..n {
            for (x, weight) in X.iter().zip(W) {
                let u = u0 + h * (f64::from(i) + 0.5 + 0.5 * x);
                let w = (a * u.sin()).hypot(b * u.cos()) * weight * h * 0.5;
                for (sum, by) in sums.iter_mut().zip([1.0, u.cos(), u.sin()]) {
                    *sum += w * by;
                }
            }
        }
        sums
    }

    fn read<T: Real>(a: T, b: T, (u0, u1): (T, T)) -> [T; 3] {
        let end = |u: T| {
            let (s, c) = u.sin_cos();
            (c, s)
        };
        let i = EllipseArc::new(a, b).over(end(u0), end(u1), u1 - u0);
        [i.length, i.cos, i.sin]
    }

    #[test]
    fn the_integrals_are_the_quadratures() {
        for (a, b) in SECTIONS {
            for span in SPANS {
                let (got, want) = (read(a, b, span), oracle(a, b, span));
                for (g, w) in got.iter().zip(want) {
                    assert!(
                        (g - w).abs() < 1e-11 * a.max(b),
                        "{a} {b} {span:?}: {g} {w}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_enclosure_holds_the_integrals_and_is_narrow() {
        let at = Interval::from_f64;
        for (a, b) in SECTIONS {
            for (u0, u1) in SPANS {
                let got = read(at(a), at(b), (at(u0), at(u1)));
                let want = oracle(a, b, (u0, u1));
                for (g, w) in got.iter().zip(want) {
                    let ends = g.ends().expect("a real reading");
                    let room = 1e-11 * a.max(b);
                    assert!(ends.lo() - room <= w && w <= ends.hi() + room);
                    assert!(ends.hi() - ends.lo() < room, "{a} {b} {u0} {u1}: {g:?}");
                }
            }
        }
        // The one value known to every digit: a circle's.
        let turn = EllipseArc::new(at(1.0), at(1.0)).perimeter();
        let ends = turn.ends().unwrap();
        assert!(ends.lo() <= core::f64::consts::TAU && core::f64::consts::TAU <= ends.hi());
    }

    /// A section flattened past what a quadrature resolves: its length is
    /// twice its long axis's to second order in the ratio, at an enclosure
    /// too.
    #[test]
    fn a_flat_ellipse_is_twice_its_long_axis() {
        for (a, b) in [(1.0, 1e-9), (1e-9, 1.0)] {
            let turn = EllipseArc::new(Interval::from_f64(a), Interval::from_f64(b)).perimeter();
            let ends = turn.ends().unwrap();
            assert!(
                ends.lo() > 4.0 - 1e-11 && ends.hi() < 4.0 + 1e-11,
                "{turn:?}"
            );
        }
    }

    /// The derivative along each semi-axis against a central difference, at
    /// a round section too, and at an end on a vertex.
    #[test]
    fn a_tangent_is_the_difference_quotient() {
        for (a, b) in [(2.0, 1.0), (1.0, 1.0), (0.5, 3.0)] {
            for span in [(0.0, 2.0), (0.3, core::f64::consts::PI)] {
                let h = 1e-6;
                for along_a in [true, false] {
                    let (da, db) = if along_a { (1.0, 0.0) } else { (0.0, 1.0) };
                    let dual = read(
                        Dual::new(a, da),
                        Dual::new(b, db),
                        (Dual::constant(span.0), Dual::constant(span.1)),
                    );
                    let up = read(a + h * da, b + h * db, span);
                    let down = read(a - h * da, b - h * db, span);
                    for i in 0..3 {
                        let want = (up[i] - down[i]) / (2.0 * h);
                        assert!(
                            (dual[i].deriv - want).abs() < 1e-7,
                            "{a} {b} {span:?} {i}: {} {want}",
                            dual[i].deriv
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_symbolic_reading_has_the_plain_value() {
        let at = Sym::<f64>::from_f64;
        let got = read(at(2.0), at(1.0), (at(0.2), at(3.0)));
        for (g, w) in got.iter().zip(read(2.0, 1.0, (0.2, 3.0))) {
            assert_eq!(g.ends().unwrap().lo().to_bits(), w.to_bits());
        }
    }
}
