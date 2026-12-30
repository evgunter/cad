//! **The canonical implicit forms, each written once**: a plane,
//! cylinder, sphere, cone or torus in its own chart frame
//! ([`CanonicalSurface`]), composed with a carrier written in that frame.
//!
//! A form is a polynomial in the point `q`, and a carrier's coordinates
//! are functions of its parameter in whatever basis the reader holds them
//! ([`FormTerm`]): Bernstein rows, a patch's cells, powers of a parameter. A
//! reader brings its carrier's channels to [`CanonicalSurface::along`], or
//! the squares a form is made of to the form's own function ([`round`],
//! [`cone`], [`torus_by_centre`]). How those inputs are formed is the reader's,
//! since that is where its conditioning lies: an offset taken from a
//! near point, a square read without dependence.
//!
//! # Weights
//!
//! A rational carrier `q = (x, y, z)/w` is read by its homogeneous
//! channels. The form's numerator is then its polynomial with each term
//! raised to the form's degree by powers of `w`, and its denominator is
//! that power: `w` on the plane, `w²` on the quadrics, `w⁴` on the torus.
//! A carrier with no weight says so ([`Unweighted`]), and no power of it is
//! formed.
//!
//! # The torus has two associations
//!
//! With `W` the weight:
//!
//! - **by the centre** ([`torus_by_centre`]),
//!   `(|q|² + (R² − r²)W²)² − 4R²·(x² + y²)·W²`. Its terms are of size
//!   `R⁴` by the tube and small near the centre, so it is the narrow one
//!   near the axis of a horn or a fat ring.
//! - **by the tube** ([`torus_by_tube`]), `A² + 4R²·(z² − r²W²)·W²` with
//!   `A = |q|² − (R² + r²)W²`. By the tube its terms are of size `(2Rr)²`,
//!   the size the form itself has there, so it is narrower by about
//!   `(R/r)²`, and wider near the axis, where they are `R⁴`. `A` may be
//!   formed about a point of the tube's core ([`TorusPose::Core`]), which
//!   keeps `|q|²` itself from entering at the size of `R²`.
//!
//! They are one polynomial, so the choice decides nothing. It is the
//! reader's, by name, at its call.
//!
//! # A further kind
//!
//! It is a variant of [`CanonicalSurface`], a function beside the others
//! here, and an arm of [`CanonicalSurface::along`] and of
//! [`CanonicalSurface::gradient`]. It then reaches readers by two doors:
//!
//! - **a reader of `along`** has it with no change, and the compiler asks
//!   for its pose and its gradient;
//! - **a reader that calls a form's own function** ([`round`], [`cone`],
//!   [`torus_by_centre`]) needs an arm of its own, on the squares as it
//!   forms them. Where it chooses the function by a match on the kind, the
//!   compiler asks for that arm too. Where each kind has a function of its
//!   own there (a conic's forms, a line's quartic), nothing asks: to
//!   find those, look for the callers of the three.

use crate::interval::Interval;
use crate::linalg::Vec3;
use crate::real::Real;
use core::ops::{Add, Mul, Neg};

/// **A polynomial along a carrier, in some basis, with coefficients at the
/// scalar `S`.** An implementor's operations are those of the functions it
/// stands for: the sum's value at a parameter is the sum of the values,
/// and the product's their product, exactly in the reals and enclosed or
/// rounded as `S` does it. So a form written over them is the form's value
/// along the carrier.
///
/// The operands of a sum or a difference are of one degree in the weight
/// (module docs), so a basis whose rows are as long as their degree adds
/// rows of one length.
pub trait FormTerm<S>: Clone {
    /// `self + other`.
    #[must_use]
    fn plus(&self, other: &Self) -> Self;
    /// `self − other`.
    #[must_use]
    fn minus(&self, other: &Self) -> Self;
    /// `self · other`.
    #[must_use]
    fn times(&self, other: &Self) -> Self;
    /// `self²`, read as a square where the basis can.
    #[must_use]
    fn squared(&self) -> Self;
    /// `c · self`.
    #[must_use]
    fn scaled(&self, c: S) -> Self;
}

/// A basis that holds the constants.
pub trait Constants<S>: FormTerm<S> {
    /// `self + c`.
    #[must_use]
    fn raised(&self, c: S) -> Self;
}

/// **The weight a carrier's channels are over**, or a power of it, as a
/// form reads it (module docs, "Weights"): [`Over`] a polynomial, or
/// [`Unweighted`], which is no factor at all. A product by a weight of one
/// is not that: at a scalar that charges each operation it is charged.
pub trait Weight<S, P>: Clone {
    /// `W²`.
    #[must_use]
    fn squared(&self) -> Self;
    /// `p·W`.
    #[must_use]
    fn on(&self, p: &P) -> P;
    /// `p + c·W`.
    #[must_use]
    fn more(&self, p: &P, c: S) -> P;
    /// `p − c·W`.
    #[must_use]
    fn less(&self, p: &P, c: S) -> P;
}

/// A rational carrier's weight, in the basis of its channels.
#[derive(Clone, Debug)]
pub struct Over<P>(pub P);

impl<S, P: FormTerm<S>> Weight<S, P> for Over<P> {
    fn squared(&self) -> Self {
        Self(self.0.squared())
    }

    fn on(&self, p: &P) -> P {
        p.times(&self.0)
    }

    fn more(&self, p: &P, c: S) -> P {
        p.plus(&self.0.scaled(c))
    }

    fn less(&self, p: &P, c: S) -> P {
        p.minus(&self.0.scaled(c))
    }
}

/// The weight of a carrier that has none: its channels are its
/// coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Unweighted;

impl<S: Neg<Output = S>, P: Constants<S>> Weight<S, P> for Unweighted {
    fn squared(&self) -> Self {
        Self
    }

    fn on(&self, p: &P) -> P {
        p.clone()
    }

    fn more(&self, p: &P, c: S) -> P {
        p.raised(c)
    }

    fn less(&self, p: &P, c: S) -> P {
        p.raised(-c)
    }
}

/// An analytic implicit surface in its own **canonical chart frame** —
/// origin at the chart's origin, held point or centre, the axis along the
/// third coordinate — with its scalars at `S`: as certification
/// enclosures, a chart whose radius or angle is itself a bracket composes
/// without being refused as a widened family
/// ([`ImplicitSurface`](crate::spline::compose::ImplicitSurface) takes
/// exact `f64` structure). The carrier composed with it is written in
/// that frame.
#[derive(Clone, Copy, Debug)]
pub enum CanonicalSurface<S = Interval> {
    /// `f = z` (metres): the plane `z = 0`.
    Plane,
    /// `f = x² + y² − R²` (metres²).
    Cylinder {
        /// The radius `R`.
        radius: S,
    },
    /// `f = x² + y² + z² − r²` (metres²).
    Sphere {
        /// The radius `r`.
        radius: S,
    },
    /// `f = x² + y² + (a/c)²·z² − a²` (metres²): the sphere of radius `a`,
    /// read with its heights scaled by `a/c`.
    Spheroid {
        /// The equatorial radius `a`.
        equatorial: S,
        /// The polar radius `c`.
        polar: S,
    },
    /// `f = cos²α·(x² + y²) − (z·sin α + r·cos α)²` (metres²): the double
    /// cone of half-angle `α` about the third axis, of radius `r` at the
    /// origin, which is its apex where `r` is zero.
    Cone {
        /// The radius `r` at `z = 0`.
        radius: S,
        /// `sin α`.
        sin: S,
        /// `cos α`.
        cos: S,
    },
    /// `f = (x² + y² + z² + R² − r²)² − 4R²·(x² + y²)` (metres⁴), which
    /// factors as `((ρ − R)² + z² − r²)·((ρ + R)² + z² − r²)`.
    Torus {
        /// The major radius `R`.
        major: S,
        /// The minor radius `r`.
        minor: S,
    },
}

/// **How a carrier is posed against the canonical torus** (module docs):
/// which association its form is read in, and about which point. Every
/// pose is the same polynomial, so it decides nothing; it picks the
/// association whose terms are the smaller on the carrier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TorusPose {
    /// By the centre ([`torus_by_centre`]).
    Centre,
    /// By the tube ([`torus_by_tube`]), about the torus's centre.
    Tube,
    /// By the tube, about an exact point `k = (k_x, k_y, 0)`: with
    /// `q = k + p`, `A = C + 2k·p + |p|²`, `C = |k|² − R² − r²`. With `k`
    /// on the tube's core near the carrier no term of the form is larger
    /// than `R²·r²`, and only `C` carries `k`'s distance from the core.
    Core([f64; 2]),
}

impl TorusPose {
    /// **The pose of one span**, of the centre's and the core's, read
    /// from its own `f64` control data:
    /// `g` its weighted coordinate rows in the torus's frame and `w` its
    /// weight row. At the span's middle control ratio `q`, `k` is `q`
    /// pushed to radius `R` in its meridian plane, and the span is posed
    /// about `k` where the terms there are the smaller, each read as the
    /// sum of its terms' magnitudes: about the core
    /// `(|C| + 2|k·p| + |p|²)² + 4R²(p_z² + r²)`, about the centre
    /// `(|q|² + |R² − r²|)² + 4R²ρ²`. On a thin tube far from the axis the
    /// core's are of size `R²r²` and the centre's `R⁴`; near the axis (a
    /// horn's or a spindle's apex, a fat ring's inner equator) the
    /// centre's are the smaller. Off the meridian planes (`q` on the
    /// axis) and on data that is not finite, the centre. A schedule's
    /// reading: any pose is the same form.
    #[must_use]
    pub fn of(g: [&[f64]; 3], w: &[f64], (major, minor): (f64, f64)) -> Self {
        let m = w.len() / 2;
        let (Some(&wm), Some(&x), Some(&y), Some(&z)) =
            (w.get(m), g[0].get(m), g[1].get(m), g[2].get(m))
        else {
            return Self::Centre;
        };
        let q = [x / wm, y / wm, z / wm];
        let rho2 = q[0].powi(2) + q[1].powi(2);
        let rho = rho2.sqrt();
        if !(rho > 0.0 && rho.is_finite() && q[2].is_finite() && major.is_finite()) {
            return Self::Centre;
        }
        let k = [major * q[0] / rho, major * q[1] / rho];
        let p = [q[0] - k[0], q[1] - k[1], q[2]];
        let (r2, big2) = (minor.powi(2), major.powi(2));
        let p2 = p[0].powi(2) + p[1].powi(2) + p[2].powi(2);
        let c = k[0].powi(2) + k[1].powi(2) - big2 - r2;
        let dot = 2.0 * (k[0] * p[0] + k[1] * p[1]);
        let core = (c.abs() + dot.abs() + p2).powi(2) + 4.0 * big2 * (p[2].powi(2) + r2);
        let centre = (rho2 + q[2].powi(2) + (big2 - r2).abs()).powi(2) + 4.0 * big2 * rho2;
        if core < centre {
            Self::Core(k)
        } else {
            Self::Centre
        }
    }
}

/// **The wall's and the sphere's form**: `square − r²·W²`, `square` the
/// squared distance from the axis or from the centre, and `r2 = r²`.
#[must_use]
pub fn round<S, P: FormTerm<S>, W: Weight<S, P>>(r2: S, square: &P, w2: &W) -> P {
    w2.less(square, r2)
}

/// **A cone by the numbers its form reads**: its radius where it is held
/// (`z = 0` in its frame), and its half-angle's sine and cosine.
#[derive(Clone, Copy, Debug)]
pub struct ConeShape<S> {
    /// The radius at `z = 0`.
    pub radius: S,
    /// The half-angle's sine.
    pub sin: S,
    /// The half-angle's cosine.
    pub cos: S,
}

/// **A cone's axial part at the height `z`**, `z·sin α + r·cos α`, for one
/// of radius `r` at `z = 0`: how far the point of the axis there stands
/// from the generator line, positive on the nappe that opens along the
/// axis and negative on its mirror. It is `sin α` times the height above
/// the apex, formed with no quotient by the slope, so it is good to a
/// rounding of the radius beside a wall whose apex is kilometres off.
/// [`CanonicalSurface::along`] forms the same part of a carrier's channel,
/// and so does the error-bounded form of a section's residual (`value_at`
/// of geom-brep's `ImplicitForm`).
#[must_use]
pub fn cone_axial<S: Copy + Add<Output = S> + Mul<Output = S>>(
    ConeShape { radius, sin, cos }: ConeShape<S>,
    z: S,
) -> S {
    z * sin + radius * cos
}

/// **The cone's form**: `cos²α·radial − axial2`, `radial = x² + y²` and
/// `axial2` the square of the axial part ([`cone_axial`]) along the
/// carrier, `sin²α·z²` where `z` is the height above the apex.
#[must_use]
pub fn cone<S, P: FormTerm<S>>(cos2: S, radial: &P, axial2: &P) -> P {
    radial.scaled(cos2).minus(axial2)
}

/// **The torus's form by its centre** (module docs):
/// `(norm2 + (R² − r²)·W²)² − 4R²·radial·W²`, of `norm2 = |q|²`,
/// `radial = x² + y²` and the weight's square, with `(R² − r², 4R²)` as
/// [`centre_radii`] makes them.
#[must_use]
pub fn torus_by_centre<S, P: FormTerm<S>, W: Weight<S, P>>(
    (apart, four_major2): (S, S),
    norm2: &P,
    radial: &P,
    w2: &W,
) -> P {
    let shifted = w2.more(norm2, apart);
    shifted.squared().minus(&w2.on(radial).scaled(four_major2))
}

/// **The torus's form by its tube** (module docs):
/// `A² + 4R²·(z² − r²·W²)·W²`, of `excess = A = |q|² − (R² + r²)·W²`,
/// `z2 = z²` and the weight's square.
fn torus_by_tube<S: Real, P: FormTerm<S>, W: Weight<S, P>>(
    (major, minor): (S, S),
    excess: &P,
    z2: &P,
    w2: &W,
) -> P {
    let axial = w2.less(z2, minor.powi(2));
    excess
        .squared()
        .plus(&w2.on(&axial).scaled(four_major2(major)))
}

/// `(R² − r², 4R²)`, what [`torus_by_centre`] takes of the radii.
#[must_use]
pub fn centre_radii<S: Real>(major: S, minor: S) -> (S, S) {
    (major.powi(2) - minor.powi(2), four_major2(major))
}

fn four_major2<S: Real>(major: S) -> S {
    S::from_f64(4.0) * major.powi(2)
}

impl<S: Real> CanonicalSurface<S> {
    /// **The pose [`Self::along`] reads a carrier in**, from the carrier's
    /// own `f64` data (`g`, `w` as [`TorusPose::of`] takes them) and
    /// `value`, the `f64` a radius of this form is read at:
    /// [`TorusPose::of`] on the torus, and [`TorusPose::Centre`], which no
    /// other form reads, elsewhere.
    #[must_use]
    pub fn pose(&self, g: [&[f64]; 3], w: &[f64], value: impl Fn(S) -> f64) -> TorusPose {
        match *self {
            Self::Torus { major, minor } => TorusPose::of(g, w, (value(major), value(minor))),
            Self::Plane
            | Self::Cylinder { .. }
            | Self::Sphere { .. }
            | Self::Spheroid { .. }
            | Self::Cone { .. } => TorusPose::Centre,
        }
    }

    /// **The form's gradient at a point `q` of the chart frame**, in that
    /// frame: at an interval scalar an enclosure over the box `q`. Each
    /// component reads one factor times its coordinate: a torus's
    /// `4s·x − 8R²·x` as two terms spreads three times as wide over a box,
    /// both of size `8R³`.
    #[must_use]
    pub fn gradient(&self, q: Vec3<S>) -> Vec3<S> {
        let two = S::from_f64(2.0);
        match *self {
            Self::Plane => Vec3::new(S::zero(), S::zero(), S::one()),
            Self::Cylinder { .. } => Vec3::new(two * q.x, two * q.y, S::zero()),
            Self::Sphere { .. } => Vec3::new(two * q.x, two * q.y, two * q.z),
            Self::Spheroid { equatorial, polar } => Vec3::new(
                two * q.x,
                two * q.y,
                two * (equatorial / polar).powi(2) * q.z,
            ),
            Self::Cone { radius, sin, cos } => {
                let across = two * cos.powi(2);
                let axial = cone_axial(ConeShape { radius, sin, cos }, q.z);
                Vec3::new(across * q.x, across * q.y, -(two * sin * axial))
            }
            Self::Torus { major, minor } => {
                let shifted =
                    q.x.powi(2) + q.y.powi(2) + q.z.powi(2) + major.powi(2) - minor.powi(2);
                let four = S::from_f64(4.0) * shifted;
                let radial = four - S::from_f64(8.0) * major.powi(2);
                Vec3::new(radial * q.x, radial * q.y, four * q.z)
            }
        }
    }

    /// **The form along a carrier**, as its numerator and its denominator
    /// (module docs): `[x, y, z]` the carrier's homogeneous channels in
    /// the chart frame and `w` its weight, all of one degree. Only a torus
    /// reads `pose`.
    #[must_use]
    pub fn along<P: FormTerm<S>, W: Weight<S, P>>(
        &self,
        [x, y, z]: [&P; 3],
        w: &W,
        pose: TorusPose,
    ) -> (P, W) {
        let radial = || x.squared().plus(&y.squared());
        let w2 = w.squared();
        let num = match *self {
            Self::Plane => return (z.clone(), w.clone()),
            Self::Cylinder { radius } => round(radius.powi(2), &radial(), &w2),
            Self::Sphere { radius } => round(radius.powi(2), &radial().plus(&z.squared()), &w2),
            Self::Spheroid { equatorial, polar } => round(
                equatorial.powi(2),
                &radial().plus(&z.squared().scaled((equatorial / polar).powi(2))),
                &w2,
            ),
            Self::Cone { radius, sin, cos } => {
                // [`cone_axial`], of a channel.
                let axial = w.more(&z.scaled(sin), radius * cos);
                cone(cos.powi(2), &radial(), &axial.squared())
            }
            Self::Torus { major, minor } => {
                let radii = (major, minor);
                let z2 = z.squared();
                let num = match pose {
                    TorusPose::Centre => {
                        let radial = radial();
                        torus_by_centre(centre_radii(major, minor), &radial.plus(&z2), &radial, &w2)
                    }
                    TorusPose::Tube => {
                        let sum = major.powi(2) + minor.powi(2);
                        let excess = w2.less(&radial().plus(&z2), sum);
                        torus_by_tube(radii, &excess, &z2, &w2)
                    }
                    TorusPose::Core(k) => {
                        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
                        //   selection: the torus pose's core anchor (TorusPose::Core), an exact
                        //   point every caller reads from f64 data (TorusPose::of) and never
                        //   from S; the form is the same polynomial about any point, at every
                        //   valuation, so the anchor owes S no tangent and no symbol
                        let [kx, ky] = [S::from_f64(k[0]), S::from_f64(k[1])];
                        let (px, py) = (w.less(x, kx), w.less(y, ky));
                        let two = S::from_f64(2.0);
                        let dot = px.scaled(two * kx).plus(&py.scaled(two * ky));
                        let c = kx.powi(2) + ky.powi(2) - major.powi(2) - minor.powi(2);
                        let p2 = px.squared().plus(&py.squared()).plus(&z2);
                        let excess = w2.more(&w.on(&dot), c).plus(&p2);
                        torus_by_tube(radii, &excess, &z2, &w2)
                    }
                };
                return (num, w2.squared());
            }
        };
        (num, w2)
    }
}

/// **A polynomial in the powers of a parameter `s`**, `Σ_j c_j·s^j`, its
/// coefficients from the constant up. Along it a form's coefficients are
/// the form's Taylor coefficients at `s = 0`. A sum pads the shorter
/// operand with zeros.
#[derive(Clone, Debug)]
pub struct Powers<T>(pub Vec<T>);

impl<T: Real> Powers<T> {
    /// The coefficient of `s^j`: zero past the last one held.
    #[must_use]
    pub fn at(&self, j: usize) -> T {
        self.0.get(j).copied().unwrap_or_else(T::zero)
    }

    fn zip(&self, other: &Self, op: impl Fn(T, T) -> T) -> Self {
        let n = self.0.len().max(other.0.len());
        Self((0..n).map(|j| op(self.at(j), other.at(j))).collect())
    }
}

impl<T: Real> Constants<T> for Powers<T> {
    fn raised(&self, c: T) -> Self {
        let mut out = self.0.clone();
        match out.first_mut() {
            Some(c0) => *c0 = *c0 + c,
            None => out.push(c),
        }
        Self(out)
    }
}

/// Each coefficient is the scalar's own: a real at `f64`, an enclosure of
/// the Taylor coefficient at an interval scalar.
impl<T: Real> FormTerm<T> for Powers<T> {
    fn plus(&self, other: &Self) -> Self {
        self.zip(other, |a, b| a + b)
    }

    fn minus(&self, other: &Self) -> Self {
        self.zip(other, |a, b| a - b)
    }

    fn times(&self, other: &Self) -> Self {
        let mut out = vec![T::zero(); (self.0.len() + other.0.len()).saturating_sub(1)];
        for (i, &a) in self.0.iter().enumerate() {
            for (j, &b) in other.0.iter().enumerate() {
                out[i + j] = out[i + j] + a * b;
            }
        }
        Self(out)
    }

    /// Each square `c_i²` is read as one, and each cross term once and
    /// doubled.
    fn squared(&self) -> Self {
        let n = self.0.len();
        Self(
            (0..(2 * n).saturating_sub(1))
                .map(|k| {
                    let cross = (k.saturating_sub(n - 1)..k.div_ceil(2))
                        .map(|i| self.0[i] * self.0[k - i])
                        .reduce(|sum, term| sum + term)
                        .map(|sum| sum + sum);
                    let square = k.is_multiple_of(2).then(|| self.0[k / 2].powi(2));
                    match (cross, square) {
                        (Some(cross), Some(square)) => cross + square,
                        (Some(one), None) | (None, Some(one)) => one,
                        (None, None) => T::zero(),
                    }
                })
                .collect(),
        )
    }

    fn scaled(&self, c: T) -> Self {
        Self(self.0.iter().map(|&a| c * a).collect())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{CanonicalSurface, Powers, TorusPose, Unweighted};
    use crate::test_support::RawEnds as _;
    use crate::{Dual, Interval, ParamSymbol, Real, Sym, SymBudget};

    /// A line `q + s·d` by the tube of a ring, and the ring, its eight
    /// numbers (`q`, `d`, `R`, `r`) through `lift`; and the pose its start
    /// takes, about the core.
    fn posed<T: Real>(
        (big, r): (f64, f64),
        lift: impl Fn(usize, f64) -> T,
    ) -> ([Powers<T>; 3], CanonicalSurface<T>, TorusPose) {
        let at = [(big + 0.6 * r) * 0.8, (big + 0.6 * r) * 0.6, 0.8 * r];
        let to = [0.3, 0.5, -0.4];
        let channels = [0, 1, 2].map(|i| Powers(vec![lift(i, at[i]), lift(3 + i, to[i])]));
        let ring = CanonicalSurface::Torus {
            major: lift(6, big),
            minor: lift(7, r),
        };
        let pose = TorusPose::of([&at[..1], &at[1..2], &at[2..]], &[1.0], (big, r));
        assert!(matches!(pose, TorusPose::Core(_)), "{pose:?}");
        (channels, ring, pose)
    }

    const RINGS: [(f64, f64); 4] = [(1.3, 0.4), (24.0, 6.0), (100.0, 0.1), (200.0, 1.0)];

    /// **A core pose drops no derivative.** Its anchor is an exact point,
    /// read off the carrier, with no tangent of its own; the form is the
    /// same polynomial about every point, so with the carrier and the radii
    /// all moving its tangents enclose the ones by the centre, which has no
    /// anchor.
    #[test]
    fn a_core_pose_carries_the_centres_tangents() {
        let moves = [0.3, -0.7, 0.2, 0.9, -0.4, 0.6, 0.8, -0.5];
        for ring in RINGS {
            let (q, form, pose) = posed(ring, |i, v| {
                Dual::new(Interval::from_f64(v), Interval::from_f64(moves[i]))
            });
            let along = |pose| form.along([&q[0], &q[1], &q[2]], &Unweighted, pose).0;
            let (core, centre) = (along(pose), along(TorusPose::Centre));
            for j in 0..=4 {
                let (a, b) = (core.at(j).deriv, centre.at(j).deriv);
                assert!(
                    a.lo() <= b.hi() && b.lo() <= a.hi(),
                    "{ring:?} s^{j}: {a:?} {b:?}"
                );
            }
        }
    }

    /// **The gradient is the form's slope along each axis**, component by
    /// component and in sign: the coefficient of `s` along `q + s·e_i`.
    #[test]
    fn a_gradients_components_are_the_forms_slopes() {
        use crate::Vec3;
        let q = [0.7, -0.4, 1.1];
        let forms = [
            CanonicalSurface::Plane,
            CanonicalSurface::Cylinder { radius: 0.6 },
            CanonicalSurface::Sphere { radius: 0.9 },
            CanonicalSurface::Spheroid {
                equatorial: 0.9,
                polar: 1.7,
            },
            CanonicalSurface::Cone {
                radius: 0.7,
                sin: 0.5,
                cos: 0.75_f64.sqrt(),
            },
            CanonicalSurface::Torus {
                major: 1.3,
                minor: 0.4,
            },
        ];
        for form in forms {
            let gradient = form.gradient(Vec3::new(q[0], q[1], q[2])).to_array();
            for (i, got) in gradient.into_iter().enumerate() {
                let [x, y, z] =
                    [0, 1, 2].map(|k| Powers(vec![q[k], if k == i { 1.0 } else { 0.0 }]));
                let along = form.along([&x, &y, &z], &Unweighted, TorusPose::Centre).0;
                let slope: f64 = along.at(1);
                assert!(
                    (got - slope).abs() < 1e-13,
                    "{form:?}, axis {i}: {got} against {slope}"
                );
            }
        }
    }

    /// **And no identity**: with every one of those numbers a symbol, each
    /// coefficient about the core less the one by the centre is the zero
    /// form.
    #[test]
    fn a_core_pose_is_the_centres_polynomial_at_sym() {
        use crate::{Band, Decide as _, Sign, Tol};
        let budget = SymBudget {
            max_terms: 512,
            max_degree: 16,
        };
        for ring in RINGS {
            crate::sym::with_session(budget, || {
                let (q, form, pose) = posed(ring, |i, v| {
                    let (lo, hi) = (v - 1e-3, v + 1e-3);
                    let symbol = ParamSymbol::new(0xca0 + i as u64);
                    Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi)
                });
                let along = |pose| form.along([&q[0], &q[1], &q[2]], &Unweighted, pose).0;
                let (core, centre) = (along(pose), along(TorusPose::Centre));
                let band = Band::linear(Tol::witness()).unwrap();
                for j in 0..=4 {
                    let sign = (core.at(j) - centre.at(j))
                        .sign_within(band)
                        .map(|d| d.sign);
                    assert!(matches!(sign, Ok(Sign::Zero)), "{ring:?} s^{j}: {sign:?}");
                }
            });
        }
    }
}
