//! **The fit of a curve swept by a screw, and its certificate**
//! (`crates/sweep/README.md` `[sweep.screw]`; OFFSET-DESIGN O2, O3 and O5
//! in the crate README).
//!
//! A screw turns, so no spline is a wall of one. The kernel stores what
//! the wall is ([`crate::SweptByScrew`]: a curve, a screw and a rise) and a
//! fit beside it, as it does for an offset.
//!
//! # The fit is one curve turned
//!
//! In the screw's frame, with the plane square to the axis read as the
//! complex plane, the wall is
//!
//! ```text
//! S(u, h) = ( F(u)·e^{iωh},  h ),      ω = 2π/climb
//! ```
//!
//! with `F` the flat section ([`crate::surfaces::screw`]). The fit is the
//! same product of two splines: `F̂(u)`, which stands for the flat section,
//! and `Ê(v)`, which stands for the turn, with the height linear in `v`. So
//! its net is the products of their poles.
//!
//! - **The turn** is a spline on even knots, whose pole `j` is
//!   `λ·e^{iθg_j}` for `g_j` the mean of its knots and `θ` the turn over a
//!   span. Moving one span along multiplies every pole by `e^{iθ}`, so each
//!   span is the first one turned. `λ` is real and centres the error. The
//!   ends are clamped by inserting knots, which moves no point. The knots
//!   are whole multiples of a power of two, so *even* is exact.
//! - **The flat section** is on even knots too, and its poles are the
//!   same map read for any function: what takes `e^{st}` to
//!   `λ(s)·e^{sg}` at every rate `s` takes a function to a sum of its
//!   derivatives at `g` ([`MOMENTS`]). So it errs as little as the turn
//!   does. It reads the section a little past its ends, where the curve
//!   goes on, and its own two ends are then set to the section's.
//!
//! # The certificate
//!
//! With `q_i` the poles of `F̂`, and `Ê` written again from the knots,
//!
//! ```text
//! |fit − S| ≤ |F̂|·|Ê − e^{iωh}|  +  |F̂ − F|  +  max |P_ij − (q_i·ê_j, z_j)|
//! ```
//!
//! 1. *The turn* is proved on one span and holds on each, since `Ê`'s
//!    poles are read off the formula that makes every span the first.
//! 2. *The section* is proved on each span of `u`.
//! 3. *The net* is read pole by pole against the product. The B-spline
//!    weights sum to one, so the fit is within the largest difference of
//!    the product. Nothing about the stored net is assumed: one pole moved
//!    shows here, by the distance that it moved.
//!
//! The first two compare a polynomial with an analytic function over a
//! span, as the difference of their Taylor coefficients about its middle
//! and a Lagrange remainder read over the whole of it. Everything runs in
//! interval arithmetic, whatever the scalar.

mod bend;
mod contact;
mod measure;
mod span;
mod stand;

use core::num::NonZeroUsize;
use std::sync::OnceLock;

pub use contact::StrutCrossing;
pub use span::WallStretch;
pub use stand::{RadiusColumn, WallRadii};

use crate::NurbsSurface;
use crate::surfaces::approx::{ApproxWindow, ScrewCertificate, SurfaceDescription};
use crate::surfaces::screw::SweptByScrew;
use geom_core::bracket_mid;
use geom_core::interval::certified_hi;
use geom_core::scalar_map::Reads;
use geom_core::spline::{Knots, SplineError};
use geom_core::{
    CertifiedBounds, CertifiedEnclosure, Interval, KERNEL_DEFECT_ENDING, Lit, NOT_YET_ENDING, Real,
    Share, SpanLocate, Tol, lit,
};

/// The degree of both splines: the highest whose plane cap has its area
/// read exactly (`props`).
const DEGREE: usize = 5;

/// How many Taylor coefficients a span is compared through; one more
/// bounds the rest.
const TERMS: usize = 12;

/// The share of ε that a fit is made to. The rest is for what is built on
/// a wall and certified within ε of it: its rims and its struts.
const FIT_SHARE: f64 = 0.125;

/// The fewest spans for each turn, of the screw and of the flat section:
/// a control net that turns further in a span encloses its own normals
/// too loosely for the readers of a face.
const LEAST_PER_TURN: f64 = 24.0;

/// The most spans either way. Past it a sweep refuses.
const MOST_SPANS: usize = 1 << 14;

/// Why a screw's wall was not fitted, or its fit not certified.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScrewFitError {
    /// The curve is of a kind whose flat section has no series here.
    CurveKind {
        /// Its kind.
        kind: crate::CurveKind,
    },
    /// The description, or the net, holds a number that is not finite, or
    /// a climb, a span or a rise with no extent.
    NotFinite,
    /// The fit would need more spans than [`MOST_SPANS`] in one direction.
    TooManySpans {
        /// The bound asked, in metres.
        target: f64,
    },
    /// The certified distance between the fit and the screw is above ε.
    Strays {
        /// The certified bound, in metres.
        bound: f64,
        /// The bound it had to keep, in metres.
        tolerance: f64,
    },
    /// The net is no turned section on even knots: not a screw's fit.
    Shape,
    /// The window is not the whole of the fit's chart.
    Window,
    /// The description is not a screw's.
    NotAScrew,
    /// A net the fit built does not stand as a spline surface.
    Structure,
}

/// A curve's kind, in words.
fn kind_words(kind: crate::CurveKind) -> &'static str {
    use crate::CurveKind as K;
    match kind {
        K::Line => "a straight line",
        K::Circle => "a circle",
        K::Ellipse => "an ellipse",
        K::Spiric => "a spiric",
        K::Nurbs => "a spline",
        K::Periodic => "a closed spline",
    }
}

/// The refusal's payload alone: what to do about it is
/// [`ScrewFitError::recourse`]'s where a wall is built, and the reader's
/// own where a stored one is read.
impl core::fmt::Display for ScrewFitError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::CurveKind { kind } => write!(
                f,
                "a screw's wall is swept from a straight segment or an arc, and this section has a \
                 curve of another kind ({})",
                kind_words(*kind)
            ),
            Self::NotFinite => f.write_str(
                "a screw's wall holds a number that is not finite, or a climb with no extent",
            ),
            Self::TooManySpans { target } => write!(
                f,
                "a screw's wall cannot be fitted to {target:e} m within {MOST_SPANS} spans"
            ),
            Self::Strays { bound, tolerance } => write!(
                f,
                "a screw's wall is certified only to {bound:e} m of its screw, and the tolerance \
                 is {tolerance:e} m"
            ),
            Self::Shape => {
                f.write_str("a wall that claims to be a screw's is not one section turned")
            }
            Self::Window => f.write_str(
                "a screw's wall is certified over its whole chart, and this one claims a part",
            ),
            Self::NotAScrew => f.write_str("a surface read as a screw's wall describes no screw"),
            Self::Structure => f.write_str("a screw's wall did not stand as a spline surface"),
        }
    }
}

impl ScrewFitError {
    /// What to do about it where the wall is being built.
    #[must_use]
    pub const fn recourse(&self) -> &'static str {
        match self {
            Self::CurveKind { .. } => NOT_YET_ENDING,
            Self::NotFinite => {
                "Recourse: give the screw and its section finite numbers, and a climb"
            }
            Self::TooManySpans { .. } | Self::Strays { .. } => {
                "Recourse: fewer turns, a smaller section, or a coarser tolerance"
            }
            Self::Shape | Self::Window | Self::NotAScrew | Self::Structure => KERNEL_DEFECT_ENDING,
        }
    }
}

impl core::error::Error for ScrewFitError {}

// --------------------------------------------------------------- numbers

/// A number that a certificate's arithmetic takes as the `f64` it is: a
/// knot, a bound already rounded outward, a setting.
pub(crate) fn point(x: f64) -> Interval {
    // from_f64: concrete — the f64 is itself what is meant: a knot, a proved bound, a setting
    Interval::from_f64(x)
}

/// `f64`s taken as the numbers they are.
fn points(xs: &[f64]) -> Vec<Interval> {
    xs.iter().map(|x| point(*x)).collect()
}

/// `a − b`, exactly.
fn less<T: Real>(a: usize, b: usize) -> T {
    #[allow(clippy::cast_possible_wrap)] // counts of spans and degrees, far below 2^53
    let by = a as i64 - b as i64;
    T::integer(by)
}

// ---------------------------------------------------------------- complex

/// A point of the plane square to the axis, read as a complex number.
type C<T> = (T, T);

fn mul<T: Real>(a: C<T>, b: C<T>) -> C<T> {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn add<T: Real>(a: C<T>, b: C<T>) -> C<T> {
    (a.0 + b.0, a.1 + b.1)
}

fn sub<T: Real>(a: C<T>, b: C<T>) -> C<T> {
    (a.0 - b.0, a.1 - b.1)
}

fn scale<T: Real>(a: C<T>, k: T) -> C<T> {
    (a.0 * k, a.1 * k)
}

fn cis<T: Real>(x: T) -> C<T> {
    let (s, c) = x.sin_cos();
    (c, s)
}

fn zero<T: Real>() -> C<T> {
    (T::zero(), T::zero())
}

/// An upper bound on `|z|`.
fn size(z: C<Interval>) -> f64 {
    certified_hi((z.0.powi(2) + z.1.powi(2)).sqrt())
}

/// An upper bound on every `|z|` of `row`.
fn max_size(row: &[C<Interval>]) -> f64 {
    row.iter()
        .map(|z| size(*z))
        .fold(0.0, geom_core::interval::max_bound)
}

fn int(n: usize) -> f64 {
    #[allow(clippy::cast_precision_loss)] // counts of spans and degrees, far below 2^53
    let x = n as f64;
    x
}

fn up(a: f64, b: f64) -> f64 {
    certified_hi(point(a) + point(b))
}

fn up_mul(a: f64, b: f64) -> f64 {
    certified_hi(point(a) * point(b))
}

// ------------------------------------------------------ the flat section

/// **The Taylor coefficients of the flat section**, `n` of them, about the
/// curve's parameter `t`: `F = w·e^{−iωz}` for `w` the curve in the plane
/// square to the axis and `z` its height.
fn flat_series<T: Real>(s: &SweptByScrew<T>, t: T, n: usize) -> Result<Vec<C<T>>, ScrewFitError> {
    let frame = &s.screw.frame;
    let (mut w, mut z) = (vec![zero(); n], vec![T::zero(); n]);
    let mut put = |k: usize, p: (T, T, T)| {
        if k < n {
            w[k] = (p.0, p.1);
            z[k] = p.2;
        }
    };
    let turned = |v: geom_core::Vec3<T>| {
        (
            v.dot(frame.u_ref()),
            v.dot(frame.v_ref()),
            v.dot(frame.axis()),
        )
    };
    match &s.curve {
        crate::Curve3::Line(line) => {
            put(0, frame.local(line.at(t)));
            put(1, turned(line.dir.get()));
        }
        crate::Curve3::Circle(circle) => {
            use crate::Conic as _;
            put(0, frame.local(circle.point_at(t)));
            // Its derivatives come round after four, each the negative of
            // the one two before it.
            let (first, second) = (circle.derivative_at(t), circle.second_derivative_at(t));
            let mut over = T::one();
            for k in 1..n {
                over = over / T::integer(k);
                let d = if k % 2 == 1 { first } else { second };
                let sign = if (k - 1) % 4 < 2 {
                    over
                } else {
                    T::zero() - over
                };
                put(k, turned(d * sign));
            }
        }
        crate::Curve3::Ellipse(_)
        | crate::Curve3::Spiric { .. }
        | crate::Curve3::Nurbs(_)
        | crate::Curve3::Periodic(_) => {
            return Err(ScrewFitError::CurveKind {
                kind: s.curve.kind(),
            });
        }
    }
    // `y = e^{g}` for `g = −iωz`: `k·y_k = Σ j·g_j·y_{k−j}`.
    let rate = T::zero() - s.screw.rate();
    let mut y: Vec<C<T>> = Vec::with_capacity(n);
    for k in 0..n {
        if k == 0 {
            y.push(cis(rate * z[0]));
            continue;
        }
        let mut sum = zero();
        for j in 1..=k {
            sum = add(sum, scale(y[k - j], z[j] * T::integer(j)));
        }
        let turned = scale((T::zero() - sum.1, sum.0), rate);
        y.push(scale(turned, T::one() / T::integer(k)));
    }
    Ok((0..n)
        .map(|k| (0..=k).fold(zero(), |a, j| add(a, mul(w[j], y[k - j]))))
        .collect())
}

// ------------------------------------------------------------- the turn

/// The polar form of the degree-`p` spline on `knots` with poles `row`, on
/// the span that starts at knot `span`, at `args`: `p` numbers, an
/// argument `None` standing for the unit vector, whose polar form is a
/// derivative.
fn blossom<T: Real>(knots: &[T], span: usize, row: &[C<T>], args: &[Option<T>]) -> C<T> {
    let p = row.len() - 1;
    let mut d = row.to_vec();
    for (r, arg) in args.iter().enumerate() {
        for j in (r + 1..=p).rev() {
            let (lo, hi) = (knots[j + span - p], knots[j + span - r]);
            let step = sub(d[j], d[j - 1]);
            let width = hi - lo;
            d[j] = match arg {
                Some(t) => add(d[j - 1], scale(step, (*t - lo) / width)),
                None => scale(step, T::one() / width),
            };
        }
    }
    d[p]
}

/// The Taylor coefficients about `mid` of a spline's piece on one span.
fn piece_series<T: Real>(knots: &[T], span: usize, row: &[C<T>], mid: T) -> Vec<C<T>> {
    let p = row.len() - 1;
    (0..=p)
        .map(|k| {
            // `C(p, k)`, each partial product a binomial itself.
            let choose = (1..=k).fold(1, |c, i| c * (p + 1 - i) / i);
            let args: Vec<Option<T>> = (0..p).map(|i| (i >= k).then_some(mid)).collect();
            scale(blossom(knots, span, row, &args), T::integer(choose))
        })
        .collect()
}

/// The knots about one span of an even spline, one apart: `−p ..= p`, the
/// span `DEGREE` of them starting at `0`.
fn unit_knots<T: Real>() -> Vec<T> {
    (0..=2 * DEGREE).map(|k| less(k, DEGREE)).collect()
}

/// `λ`, which centres the turn's error: the real spline that the phases
/// sum to is largest and least at a knot and at the middle of a span, by
/// symmetry, and `λ` is one over the mean of the two. It is the series of
/// [`MOMENTS`] at an imaginary rate, `λ(iθ) = Σ m_k·(iθ)^k/k!`, by Horner's
/// rule in `−θ²`; any `λ` near this one is as sound.
fn centring<T: Real>(theta: T) -> T {
    let square = theta.powi(2);
    (0..TERMS / 2).rev().fold(T::zero(), |sum, half| {
        let k = 2 * half;
        T::lit(MOMENTS[k]) - sum * square / T::integer((k + 1) * (k + 2))
    })
}

/// The mean of the knots of the turn's pole `j`, in spans: its knots are
/// `j + 1 − p ..= j`, for an odd `p`.
fn greville<T: Real>(j: usize) -> T {
    const { assert!(DEGREE % 2 == 1) };
    less(j, DEGREE / 2)
}

/// **The turn's spline** over `spans` even spans that each turn by
/// `theta`: its poles on the clamped knots `0, 1 … spans`, by the formula
/// in the module docs.
fn turn_poles<T: Real>(spans: usize, theta: T, centre: T) -> Vec<C<T>> {
    let even: Vec<C<T>> = (0..spans + DEGREE)
        .map(|j| scale(cis(theta * greville(j)), centre))
        .collect();
    clamped(&even)
}

/// The poles on the clamped knots `0, 1 … n` of the spline whose poles on
/// the even ones are `even`: knots inserted at its ends, which move no
/// point.
fn clamped<T: Real>(even: &[C<T>]) -> Vec<C<T>> {
    let p = DEGREE;
    let n = even.len() - p;
    let knots: Vec<T> = (0..=n + 2 * p).map(|k| less(k, p)).collect();
    // A clamped pole's own knots are an end's, repeated, where the even
    // ones pass it: only the first and the last few differ.
    let own = |j: usize| -> Vec<Option<T>> {
        (j + 1..=j + p)
            .map(|k| Some(T::integer(k.clamp(p, n + p) - p)))
            .collect()
    };
    (0..n + p)
        .map(|j| {
            if j + 1 >= p && j < n + 1 {
                return even[j];
            }
            // Read on the end span, whose polar form has them all, and as
            // weights: an enclosure's width then grows by their sum, and not
            // by each step of the triangle.
            let span = if j < p { p } else { p + n - 1 };
            (0..=p).fold(zero(), |sum, i| {
                let mut unit = [zero(); DEGREE + 1];
                unit[i] = (T::one(), T::zero());
                let weight = blossom(&knots, span, &unit, &own(j)).0;
                add(sum, scale(even[span - p + i], weight))
            })
        })
        .collect()
}

/// **The most that the turn's spline is off the turn**, for a unit radius,
/// over one span and so over each: a span's poles are any other's by one
/// rotation. `spans` bounds how far the phases go, and nothing else.
fn turn_strays(theta: Interval, centre: Interval) -> f64 {
    let knots = unit_knots();
    let row: Vec<C<Interval>> = (0..=DEGREE)
        .map(|j| scale(cis(theta * greville(j)), centre))
        .collect();
    let mid = point(0.5);
    let fit = piece_series(&knots, DEGREE, &row, mid);
    let series = |t: Interval, n: usize| {
        let mut out = vec![cis(theta * t)];
        for k in 1..n {
            let e: C<Interval> = out[k - 1];
            out.push(scale(
                (Interval::zero() - e.1, e.0),
                theta / Interval::integer(k),
            ));
        }
        out
    };
    strays(
        &fit,
        &series(mid, TERMS),
        series(Interval::from_bounds(0.0, 1.0), TERMS + 1)[TERMS],
        0.5,
    )
}

/// Into how many equal parts a span is cut to bound a difference on it.
const PARTS: usize = 8;

/// A bound on the difference of a polynomial, with the Taylor
/// coefficients `fit` about a span's middle, and a function with the
/// coefficients `of` there and `rest` over the whole span, `half` its half
/// width: the difference's own polynomial, written again about the middle
/// of each part, and the remainder.
fn strays(fit: &[C<Interval>], of: &[C<Interval>], rest: C<Interval>, half: f64) -> f64 {
    let half = point(half);
    let mut power = Interval::one();
    // In units of the half span.
    let mut left: Vec<C<Interval>> = Vec::with_capacity(of.len());
    for (k, a) in of.iter().enumerate() {
        let d = fit.get(k).map_or(*a, |f| sub(*f, *a));
        left.push(scale(d, power));
        power = power * half;
    }
    let reach = 1.0 / int(PARTS);
    let most = (0..PARTS)
        .map(|part| {
            let at = Interval::integer(2 * part + 1) / Interval::integer(PARTS) - Interval::one();
            let mut here = left.clone();
            for done in 0..here.len() {
                for k in (done..here.len() - 1).rev() {
                    here[k] = add(here[k], scale(here[k + 1], at));
                }
            }
            // Horner from the far end keeps each term's bound a product.
            here.iter()
                .rev()
                .fold(0.0, |sum, c| up(up_mul(sum, reach), size(*c)))
        })
        .fold(0.0, geom_core::interval::max_bound);
    up(most, up_mul(size(rest), certified_hi(power)))
}

// ------------------------------------------------------------- the fit

/// The clamped knots `0, 1 … spans`, each over `whole`.
fn even_shares(spans: usize, whole: usize) -> impl Iterator<Item = Share> {
    core::iter::repeat_n(0, DEGREE)
        .chain(0..=spans)
        .chain(core::iter::repeat_n(spans, DEGREE))
        .map(move |k| Share::of(k, whole))
}

/// The same as an `f64` vector.
fn even_knots(spans: usize, whole: usize) -> Vec<f64> {
    even_shares(spans, whole).map(Share::get).collect()
}

/// Whether `knots` are those, each a point.
fn stand_even<T: SpanLocate>(knots: &Knots<T>, spans: usize, whole: usize) -> bool {
    knots
        .values()
        .iter()
        .map(|k| k.point_value())
        .eq(even_shares(spans, whole).map(|k| Some(k.get())))
}

/// What the spans along the screw are counted against: the power of two
/// that puts the chart's end in `(1/2, 1]`, so that every knot is exact.
fn chart_whole(spans: usize) -> usize {
    spans.next_power_of_two()
}

/// **The weights of a function's Taylor coefficients in its pole**, on
/// knots one apart and about the pole's site: `λ(s) = Σ m_k·s^k/k!` for
/// `λ` the centring of `e^{st}` ([`centring`]), so `m_k = k!·[s^k]λ`. Through degree five they reproduce a polynomial, and
/// the next centres the error of what is left. A choice, as `λ` is.
/// The test `the_moments_are_the_centrings` works them out again.
const MOMENTS: [Lit; TERMS] = [
    lit!(1.0),
    lit!(0.0),
    lit!(-0.5),
    lit!(0.0),
    lit!(0.8),
    lit!(0.0),
    lit!(-2.2734375),
    lit!(0.0),
    lit!(9.625390625),
    lit!(0.0),
    lit!(-55.662109375),
    lit!(0.0),
];

/// The flat section's poles over `spans` even spans of the curve (module
/// docs), on [`even_shares`] of the spans.
fn section_poles<T: Real>(s: &SweptByScrew<T>, spans: usize) -> Result<Vec<C<T>>, ScrewFitError> {
    let (a, b) = s.span;
    let along = (b - a) / T::integer(spans);
    let even = (0..spans + DEGREE)
        .map(|j| {
            let series = flat_series(s, a + along * greville(j), TERMS)?;
            let mut power = T::one();
            Ok(series.into_iter().zip(MOMENTS).fold(zero(), |sum, (c, m)| {
                let term = scale(c, power * T::lit(m));
                power = power * along;
                add(sum, term)
            }))
        })
        .collect::<Result<Vec<_>, ScrewFitError>>()?;
    let mut poles = clamped(&even);
    // The fit starts and ends on the flat section and along it, so two
    // walls whose curves run smoothly on meet smoothly: a fit's own error
    // would lean them apart by more than the band.
    let last = poles.len() - 1;
    let step = along / T::integer(DEGREE);
    let ends = [flat_series(s, a, 2)?, flat_series(s, b, 2)?];
    poles[0] = ends[0][0];
    poles[1] = add(ends[0][0], scale(ends[0][1], step));
    poles[last] = ends[1][0];
    poles[last - 1] = sub(ends[1][0], scale(ends[1][1], step));
    Ok(poles)
}

/// A description read as enclosures, each certified and bounded.
fn enclosed<T: CertifiedEnclosure>(
    s: &SweptByScrew<T>,
) -> Result<SweptByScrew<Interval>, ScrewFitError> {
    bounded(s.read_brackets_whole())
}

/// A description's enclosures, each finite.
fn bounded(s: Option<SweptByScrew<Interval>>) -> Result<SweptByScrew<Interval>, ScrewFitError> {
    s.filter(|s| {
        let o = s.screw.frame.origin();
        let (a, b) = s.span;
        let bounded = [s.screw.climb, s.screw.rate(), s.rise, a, b, o.x, o.y, o.z];
        bounded
            .into_iter()
            .all(|x| x.is_certified() && x.is_bounded())
    })
    .ok_or(ScrewFitError::NotFinite)
}

/// The most that the poles `row` on even knots are off the flat section over
/// the whole curve.
fn section_strays(s: &SweptByScrew<Interval>, row: &[C<Interval>]) -> Result<f64, ScrewFitError> {
    let p = DEGREE;
    let spans = row.len() - p;
    let knots = even_knots(spans, spans);
    let held = points(&knots);
    let (a, b) = s.span;
    let along = b - a;
    let mut most: f64 = 0.0;
    for k in p..knots.len() - p - 1 {
        let (lo, hi) = (knots[k], knots[k + 1]);
        let mid = bracket_mid((lo, hi));
        let half = certified_hi((point(hi) - point(mid)).max(point(mid) - point(lo)));
        let at = |x: Interval| a + along * x;
        // The section's series runs in the curve's parameter; the fit's in
        // the share of it.
        let shares = |c: Vec<C<Interval>>| {
            let mut power = Interval::one();
            c.into_iter()
                .map(|c| {
                    let out = scale(c, power);
                    power = power * along;
                    out
                })
                .collect::<Vec<_>>()
        };
        let of = shares(flat_series(s, at(point(mid)), TERMS)?);
        let rest = shares(flat_series(
            s,
            at(Interval::from_bounds(lo, hi)),
            TERMS + 1,
        )?)[TERMS];
        let fit = piece_series(&held, k, &row[k - p..=k], point(mid));
        most = geom_core::interval::max_bound(most, strays(&fit, &of, rest, half));
    }
    Ok(most)
}

/// The least number of spans from `least` on, growing by a third, whose
/// bound `strays` answers is within `target`, or past which more spans do
/// not help: what is left then is the width of the numbers themselves,
/// which the certificate answers for.
fn spans_within(
    least: f64,
    target: f64,
    mut strays: impl FnMut(usize) -> Result<f64, ScrewFitError>,
) -> Result<usize, ScrewFitError> {
    if !least.is_finite() || least > int(MOST_SPANS) {
        return Err(ScrewFitError::TooManySpans { target });
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // read finite, at most MOST_SPANS
    let mut spans = (least.ceil() as usize).max(1);
    let mut before = f64::INFINITY;
    loop {
        let now = strays(spans)?;
        if now <= target || now > before / 2.0 {
            return Ok(spans);
        }
        before = now;
        spans += spans.div_ceil(3);
        if spans > MOST_SPANS {
            return Err(ScrewFitError::TooManySpans { target });
        }
    }
}

/// A full turn, in radians.
fn full_turn() -> f64 {
    geom_core::period::Period::angle().length()
}

/// **The spans of the turn for walls that reach `far` from the axis**: the
/// fewest whose turn strays by half of the fit's share of ε at `far`. The
/// walls of one sweep take one count, so that two of them hold their
/// shared strut as one column.
///
/// # Errors
///
/// [`ScrewFitError::NotFinite`], [`ScrewFitError::TooManySpans`].
pub fn turn_spans<T: SpanLocate>(
    screw: &crate::Screw<T>,
    rise: T,
    far: f64,
    tol: Tol,
) -> Result<usize, ScrewFitError> {
    let mid = |x: T| x.middle();
    let turned = mid(rise * screw.rate()).ok_or(ScrewFitError::NotFinite)?;
    let target = tol.eps() * FIT_SHARE / 2.0;
    let least = ((turned / full_turn()).abs() * LEAST_PER_TURN).max(int(DEGREE));
    spans_within(least, target, |n| {
        let theta = turned / int(n);
        Ok(up_mul(
            turn_strays(point(theta), point(centring(theta))),
            far,
        ))
    })
}

/// One wall's flat section, fitted: its poles on even knots, in the plane
/// square to the axis at the frame's height.
#[derive(Clone, Debug)]
pub struct FlatFit<T: Real> {
    poles: Vec<C<T>>,
}

impl<T: Real> FlatFit<T> {
    /// The section's two ends, in the frame's coordinates.
    pub fn ends(&self) -> [(T, T); 2] {
        [self.poles[0], self.poles[self.poles.len() - 1]]
    }

    /// The same fit with its ends at `ends`, the points that the walls
    /// beside it hold, each with the pole that it leaves towards.
    #[must_use]
    pub fn between(mut self, ends: [(T, T); 2]) -> Self {
        let last = self.poles.len() - 1;
        for (at, beside, end) in [(0, 1, ends[0]), (last, last - 1, ends[1])] {
            let by = sub(end, self.poles[at]);
            self.poles[at] = end;
            self.poles[beside] = add(self.poles[beside], by);
        }
        self
    }
}

impl<T: SpanLocate> FlatFit<T> {
    /// How far from the axis the section reaches at most: its poles' hull
    /// holds it.
    pub fn reach(&self) -> f64 {
        let hi = |x: T| {
            x.structure_ends()
                .map_or(f64::NAN, |e| e.lo().abs().max(e.hi().abs()))
        };
        self.poles
            .iter()
            .map(|p| size((point(hi(p.0)), point(hi(p.1)))))
            .fold(0.0, f64::max)
    }
}

/// **The flat section of `s`, fitted** to half of the fit's share of ε,
/// on spans chosen by the bound that the certificate proves.
///
/// # Errors
///
/// [`ScrewFitError`]: the curve's kind, a number that is not finite, or no
/// fit within the most spans.
pub fn fit_section<T: CertifiedEnclosure>(
    s: &SweptByScrew<T>,
    tol: Tol,
) -> Result<FlatFit<T>, ScrewFitError> {
    let target = tol.eps() * FIT_SHARE / 2.0;
    let read = enclosed(s)?;
    // The turn of the flat section's tangent: the curve's own, and the
    // screw's over the curve's heights.
    let ends = [read.span.0, read.span.1];
    let own = match &read.curve {
        crate::Curve3::Circle(_) => certified_hi((ends[1] - ends[0]).abs()),
        _ => 0.0,
    };
    let along = (read.span.1 - read.span.0) / Interval::integer(8);
    let heights: f64 = (0..8)
        .map(|k| {
            let z = |k: usize| {
                let p = read.curve.eval(read.span.0 + along * Interval::integer(k));
                read.screw.frame.height(p)
            };
            certified_hi(((z(k + 1) - z(k)) * read.screw.rate()).abs())
        })
        .sum();
    let least = ((own + heights) / full_turn() * LEAST_PER_TURN).max(int(DEGREE));
    let spans = spans_within(least, target, |n| {
        let mut row = section_poles(&read, n)?;
        // The net's poles are points, or near them.
        for p in &mut row {
            let mid = |x: Interval| point(x.middle().unwrap_or(f64::NAN));
            *p = (mid(p.0), mid(p.1));
        }
        section_strays(&read, &row)
    })?;
    Ok(FlatFit {
        poles: section_poles(s, spans)?,
    })
}

/// **The wall**: `section` turned over `spans` even spans of the screw's
/// rise (module docs).
///
/// # Errors
///
/// [`ScrewFitError::Structure`] where the net does not stand as a spline
/// surface, which a non-finite number in it makes.
pub fn wall<T: SpanLocate>(
    s: &SweptByScrew<T>,
    section: &FlatFit<T>,
    spans: usize,
) -> Result<crate::SurfaceSpec<T>, ScrewFitError> {
    let theta = s.rise * s.screw.rate() / T::integer(spans);
    let turn = turn_poles(spans, theta, centring(theta));
    let mut net = Vec::with_capacity(section.poles.len() * turn.len());
    let heights: Vec<T> = (0..turn.len())
        .map(|j| s.rise * T::share(risen(spans, j)))
        .collect();
    for q in &section.poles {
        for (e, z) in turn.iter().zip(&heights) {
            let w = mul(*q, *e);
            net.push(s.screw.frame.at_local((w.0, w.1, *z)));
        }
    }
    let of = |_: SplineError| ScrewFitError::Structure;
    let held = |spans: usize, whole: usize| {
        let one = NonZeroUsize::MIN;
        let end = one.saturating_add(DEGREE);
        let runs = (0..=spans).map(|k| {
            let run = if k == 0 || k == spans { end } else { one };
            (T::share(Share::of(k, whole)), run)
        });
        Knots::new(runs.collect(), DEGREE)
    };
    let along = section.poles.len() - DEGREE;
    let ones = vec![T::one(); net.len()];
    let fit = NurbsSurface::new(
        held(along, along).map_err(of)?,
        held(spans, chart_whole(spans)).map_err(of)?,
        net,
        ones,
    )
    .map_err(of)?;
    Ok(crate::SurfaceSpec {
        description: SurfaceDescription::Screw(s.clone()),
        window: ApproxWindow::of(&fit),
        fit,
    })
}

/// The share of the rise at which pole `j` stands: the mean of its knots
/// over the last, and exactly the ends at the ends.
fn risen(spans: usize, j: usize) -> Share {
    let sum: usize = (j + 1..=j + DEGREE)
        .map(|k| k.saturating_sub(DEGREE).min(spans))
        .sum();
    Share::of(sum, DEGREE * spans)
}

// ------------------------------------------------------ the net, read

/// **A stored net read as one curve turned**: the product that its poles
/// are, and how far they are off it. The certificate is proved on this
/// reading, and what is measured of a wall ([`measure`]) is read off it, so
/// that neither walks the turns.
#[derive(Clone, Debug)]
pub struct ScrewNet {
    /// The description, as enclosures.
    of: SweptByScrew<Interval>,
    /// The poles of the flat section, on even knots.
    section: Vec<C<Interval>>,
    /// The spans along the screw.
    spans: usize,
    /// The turn over one of them.
    theta: Interval,
    /// `λ`.
    centre: Interval,
    /// The most that a stored pole is off the product.
    net_sup: f64,
    /// [`Self::stretch`]'s answer.
    stretch: OnceLock<Option<WallStretch>>,
    /// [`Self::radii`]'s answer.
    radii: OnceLock<Option<WallRadii>>,
    /// [`Self::bend`]'s answer.
    bend: OnceLock<Option<f64>>,
}

impl ScrewNet {
    /// `fit` read against the screw that `stated` is.
    ///
    /// # Errors
    ///
    /// [`ScrewFitError::Shape`] where the net has not the knots, the degrees
    /// or the constant weight of a turned section, and
    /// [`ScrewFitError::NotFinite`].
    pub fn read<T: SpanLocate>(
        stated: &SweptByScrew<T>,
        fit: &NurbsSurface<T>,
    ) -> Result<Self, ScrewFitError> {
        let s = bounded(stated.structure_brackets())?;
        let (ku, kv) = (fit.knot_values_u(), fit.knot_values_v());
        let spans = kv.structure().control_count().saturating_sub(DEGREE);
        let along = ku.structure().control_count().saturating_sub(DEGREE);
        if ku.degree() != DEGREE
            || kv.degree() != DEGREE
            || spans == 0
            || along == 0
            || !stand_even(kv, spans, chart_whole(spans))
            || !stand_even(ku, along, along)
            || fit.constant_weight().is_none()
        {
            return Err(ScrewFitError::Shape);
        }
        let theta = s.rise * s.screw.rate() / Interval::integer(spans);
        let centre = centring(theta);
        let turn = turn_poles(spans, theta, centre);
        let (nu, nv) = fit.control_counts();
        let local = |i: usize, j: usize| {
            let p = fit.control()[i * nv + j];
            // An end that is missing leaves `net_sup` with none below.
            let ends = |x: T| x.structure_ends().map(Interval::from);
            s.screw
                .frame
                .local(p.map(|x| ends(x).unwrap_or_else(|| point(f64::NAN))))
        };
        // The section's poles are the first row's, turned back by the
        // turn's first pole.
        let first = turn[0];
        let norm = first.0.powi(2) + first.1.powi(2);
        let back = (first.0 / norm, Interval::zero() - first.1 / norm);
        let section: Vec<C<Interval>> = (0..nu)
            .map(|i| {
                let (x, y, _) = local(i, 0);
                mul((x, y), back)
            })
            .collect();
        let mut net_sup: f64 = 0.0;
        for (j, e) in turn.iter().enumerate() {
            let z = s.rise * Interval::share(risen(spans, j));
            for (i, q) in section.iter().enumerate() {
                let (x, y, h) = local(i, j);
                let w = mul(*q, *e);
                let d = (x - w.0).powi(2) + (y - w.1).powi(2) + (h - z).powi(2);
                net_sup = geom_core::interval::max_bound(net_sup, certified_hi(d));
            }
        }
        let net_sup = certified_hi(point(net_sup).sqrt());
        if !net_sup.is_finite() {
            return Err(ScrewFitError::NotFinite);
        }
        Ok(Self {
            stretch: OnceLock::new(),
            radii: OnceLock::new(),
            bend: OnceLock::new(),
            of: s,
            section,
            spans,
            theta,
            centre,
            net_sup,
        })
    }
}

// ----------------------------------------------------- the certificate

/// The certificate of `fit` against the screw that `description` states,
/// over the whole chart, at the run's ε (module docs).
///
/// # Errors
///
/// [`ScrewFitError::Strays`] where the bound is above ε, and the shape,
/// window and finiteness refusals.
pub fn certify_screw<T: CertifiedBounds>(
    description: &SurfaceDescription<T>,
    fit: &NurbsSurface<T>,
    window: ApproxWindow,
    tol: Tol,
) -> Result<ScrewCertificate, ScrewFitError> {
    let SurfaceDescription::Screw(stated) = description else {
        return Err(ScrewFitError::NotAScrew);
    };
    if window != ApproxWindow::of(fit) {
        return Err(ScrewFitError::Window);
    }
    let net = ScrewNet::read(stated, fit)?;
    let reach = max_size(&net.section);
    let turn_sup = up_mul(turn_strays(net.theta, net.centre), reach);
    let section_sup = section_strays(&net.of, &net.section)?;
    let net_sup = net.net_sup;
    let hull_sup = up(up(section_sup, turn_sup), net_sup);
    if !hull_sup.is_finite() {
        return Err(ScrewFitError::NotFinite);
    }
    if hull_sup > tol.eps() {
        return Err(ScrewFitError::Strays {
            bound: hull_sup,
            tolerance: tol.eps(),
        });
    }
    Ok(ScrewCertificate {
        spans: u32::try_from(net.spans).map_err(|_| ScrewFitError::Shape)?,
        section_sup,
        turn_sup,
        net_sup,
        hull_sup,
    })
}

// ------------------------------------------------------------ the lane

/// The body of [`ScrewLane::certify`].
type Certify<T> = fn(
    &SurfaceDescription<T>,
    &NurbsSurface<T>,
    ApproxWindow,
    Tol,
) -> Result<ScrewCertificate, ScrewFitError>;

/// The body of [`ScrewLane::section`].
type Section<T> = fn(&SweptByScrew<T>, Tol) -> Result<FlatFit<T>, ScrewFitError>;

/// **The door that fits and certifies a screw's wall**, as a pass that runs at
/// every scalar holds it. Its one constructor asks for certification
/// arithmetic, so a value of it says that the scalar certifies; at a dual
/// the type has no value.
///
/// ```compile_fail,E0277
/// let _ = geom::surfaces::screw_fit::ScrewLane::<geom_core::Dual64>::certified();
/// ```
#[derive(Clone, Copy, Debug)]
pub struct ScrewLane<T: Real> {
    certify: Certify<T>,
    section: Section<T>,
}

impl<T: CertifiedBounds> ScrewLane<T> {
    /// The certifying body.
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            certify: certify_screw::<T>,
            section: fit_section::<T>,
        }
    }
}

impl<T: Real> ScrewLane<T> {
    /// [`fit_section`].
    ///
    /// # Errors
    ///
    /// The fit's own.
    pub fn section(self, s: &SweptByScrew<T>, tol: Tol) -> Result<FlatFit<T>, ScrewFitError> {
        (self.section)(s, tol)
    }

    /// [`certify_screw`].
    ///
    /// # Errors
    ///
    /// The certificate's own.
    pub fn certify(
        self,
        description: &SurfaceDescription<T>,
        fit: &NurbsSurface<T>,
        window: ApproxWindow,
        tol: Tol,
    ) -> Result<ScrewCertificate, ScrewFitError> {
        (self.certify)(description, fit, window, tol)
    }

    /// The same, held as the scalar holds a record.
    ///
    /// # Errors
    ///
    /// The certificate's own.
    pub fn held(
        self,
        description: &SurfaceDescription<T>,
        fit: &NurbsSurface<T>,
        window: ApproxWindow,
        tol: Tol,
    ) -> Result<T::Carries<ScrewCertificate>, ScrewFitError> {
        let derived = self.certify(description, fit, window, tol);
        let held = T::certified(Derived(derived))?;
        Ok(held)
    }
}

/// A certificate that was derived, handed to the scalar to hold.
struct Derived(Result<ScrewCertificate, ScrewFitError>);

impl<T: Real> geom_core::CertifyHalf<T> for Derived {
    type Record = ScrewCertificate;
    type Finding = ScrewFitError;

    fn run(self) -> Result<ScrewCertificate, ScrewFitError> {
        self.0
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Point3;

    /// [`MOMENTS`], from the splines that they centre.
    fn moments() -> [f64; TERMS] {
        let knots = unit_knots();
        // `Σ_j B_j(t)·(g_j − t)^k/k!` at a knot and at the middle of a span.
        let mean = |k: usize| -> f64 {
            [0.0, 0.5]
                .into_iter()
                .map(|t| {
                    let row: Vec<C<f64>> = (0..=DEGREE)
                        .map(|j| {
                            let power =
                                (1..=k).fold(1.0, |a, i| a * (greville::<f64>(j) - t) / int(i));
                            (power, 0.0)
                        })
                        .collect();
                    blossom(&knots, DEGREE, &row, &[Some(t); DEGREE]).0 / 2.0
                })
                .sum()
        };
        // The reciprocal series.
        let of: [f64; TERMS] = core::array::from_fn(mean);
        let mut out = [0.0; TERMS];
        out[0] = 1.0 / of[0];
        for k in 1..TERMS {
            out[k] = (1..=k).map(|j| -of[j] * out[k - j]).sum::<f64>() / of[0];
        }
        core::array::from_fn(|k| (1..=k).fold(out[k], |a, i| a * int(i)))
    }

    #[test]
    fn the_moments_are_the_centrings() {
        for (k, (held, m)) in MOMENTS.iter().zip(moments()).enumerate() {
            let held: f64 = Real::lit(*held);
            assert!(
                (held - m).abs() <= 1e-9 * m.abs().max(1.0),
                "{k}: {held} for {m}"
            );
        }
        // One over the mean, at a knot and at the middle of a span, of the
        // spline that the phases sum to, turned back.
        for theta in [0.02, 0.15, 0.26] {
            let row: Vec<C<f64>> = (0..=DEGREE)
                .map(|j| cis(theta * greville::<f64>(j)))
                .collect();
            let at = |t: f64| {
                let e = blossom(&unit_knots(), DEGREE, &row, &[Some(t); DEGREE]);
                mul(e, cis(-theta * t)).0
            };
            let mean = (at(0.0) + at(0.5)) / 2.0;
            let off = centring(theta) * mean - 1.0;
            assert!(off.abs() <= 1e-12, "{theta}: {off:e}");
        }
    }
    use crate::{Curve3, Frame, Screw};
    use geom_core::{Bounds, UnitVec3, Vec3};
    use std::sync::Arc;

    fn tol() -> Tol {
        Tol::witness()
    }

    fn long(v: Vec3<f64>) -> f64 {
        v.norm_squared().sqrt()
    }

    /// The four pieces of an M6 x 1 outline over one climb, in the plane
    /// that holds the axis, as a screw of either hand moves them; and the
    /// arc of a round wire that stands square to the axis.
    pub(super) fn cases() -> Vec<(&'static str, SweptByScrew<f64>)> {
        let axis = Vec3::new(1.0, 2.0, 2.0) / 3.0;
        let out = Vec3::new(2.0, 1.0, -2.0) / 3.0;
        let frame = Frame::new(Point3::new(0.3, -0.2, 0.1), axis, out);
        let at = |r: f64, z: f64| frame.at_local((r, 0.0, z));
        let line = |a: Point3<f64>, b: Point3<f64>| {
            let d = b - a;
            (Curve3::line(a, UnitVec3::squared(d)), (0.0, long(d)))
        };
        let mut out_cases = Vec::new();
        for climb in [1.0e-3, -1.0e-3] {
            let r = 3.0e-3;
            let depth = 0.541_265_877e-3;
            let screw = Screw { frame, climb };
            for (name, a, b) in [
                ("crest", at(r, 0.0), at(r, 0.125e-3)),
                ("flank", at(r, 0.125e-3), at(r - depth, 0.4375e-3)),
                ("root", at(r - depth, 0.4375e-3), at(r - depth, 0.6875e-3)),
            ] {
                let (curve, span) = line(a, b);
                out_cases.push((
                    name,
                    SweptByScrew {
                        screw,
                        curve,
                        span,
                        rise: 1.0e-3,
                    },
                ));
            }
            // An arc that crosses the axis' plane, and one square to it.
            let tilted = Frame::new(at(8.0e-3, 0.0), frame.v_ref(), frame.u_ref());
            let square = Frame::new(at(8.0e-3, 0.0), frame.axis(), frame.u_ref());
            for (name, place) in [("coil", tilted), ("disc", square)] {
                out_cases.push((
                    name,
                    SweptByScrew {
                        screw: Screw {
                            frame,
                            climb: climb * 5.0,
                        },
                        curve: Curve3::circle(
                            place.origin(),
                            place.axis(),
                            geom_core::Size::fixture(1.0e-3),
                            place.u_ref(),
                        ),
                        span: (0.4, 4.7),
                        rise: 5.0e-3,
                    },
                ));
            }
        }
        out_cases
    }

    fn built(s: &SweptByScrew<f64>, tol: Tol) -> crate::SurfaceSpec<f64> {
        let section = fit_section(s, tol).expect("fits");
        let spans = turn_spans(&s.screw, s.rise, section.reach(), tol).expect("turns");
        wall(s, &section, spans).expect("stands")
    }

    #[test]
    fn a_fit_keeps_to_its_screw_and_the_certificate_says_by_how_much() {
        for (name, one) in cases() {
            for turns in [1.0, 20.0] {
                let s = SweptByScrew {
                    rise: one.rise * turns,
                    ..one.clone()
                };
                let spec = built(&s, tol());
                let cert = certify_screw(&spec.description, &spec.fit, spec.window, tol())
                    .unwrap_or_else(|e| panic!("{name} at {turns}: {e}"));
                assert!(cert.hull_sup <= tol().eps() / 4.0, "{name}: {cert:?}");
                let (_, end) = spec.window.v;
                let mut most: f64 = 0.0;
                for i in 0..=37 {
                    for j in 0..=101 {
                        let (u, v) = (f64::from(i) / 37.0, f64::from(j) / 101.0);
                        let p = spec.fit.eval(u, v * end);
                        most = most.max(long(p - s.at(u, v * s.rise)));
                    }
                }
                assert!(
                    most <= cert.hull_sup && most > cert.hull_sup / 500.0,
                    "{name} at {turns}: {most:e} sampled, {cert:?}"
                );
            }
        }
    }

    /// One pole moved by more than ε is refused, wherever it stands, and
    /// one moved by less shows in the certificate; a screw of the other
    /// hand, or of another climb, is not this net's.
    #[test]
    fn a_wall_that_strays_from_its_screw_is_refused() {
        let (_, s) = cases().remove(1);
        let spec = built(&s, tol());
        let ask = |d: &SurfaceDescription<f64>, fit: &NurbsSurface<f64>| {
            certify_screw(d, fit, spec.window, tol())
        };
        let eps = tol().eps();
        let honest = ask(&spec.description, &spec.fit).expect("certifies");
        let (nu, nv) = spec.fit.control_counts();
        for at in [0, nv - 1, (nu / 2) * nv + nv / 2, nu * nv - 1] {
            let moved = |by: f64| {
                spec.fit.map_points_indexed(|k, p| {
                    if k == at {
                        p + Vec3::new(by, 0.0, 0.0)
                    } else {
                        p
                    }
                })
            };
            assert!(matches!(
                ask(&spec.description, &moved(100.0 * eps)),
                Err(ScrewFitError::Strays { .. })
            ));
            let small = ask(&spec.description, &moved(0.5 * eps)).expect("within the tolerance");
            assert!(small.hull_sup > honest.hull_sup + 0.3 * eps);
        }
        for screw in [
            Screw {
                climb: -s.screw.climb,
                ..s.screw
            },
            Screw {
                climb: s.screw.climb * 1.1,
                ..s.screw
            },
        ] {
            let other = SurfaceDescription::Screw(SweptByScrew { screw, ..s.clone() });
            assert!(matches!(
                ask(&other, &spec.fit),
                Err(ScrewFitError::Strays { .. })
            ));
        }
        // An uneven knot, or a chart cut short.
        let split = spec.fit.insert_knot_v(0.3, 1).expect("a knot");
        assert_eq!(ask(&spec.description, &split), Err(ScrewFitError::Shape));
        let offset = SurfaceDescription::Offset {
            base: Arc::new(spec.fit.clone()),
            d: 1.0,
        };
        assert_eq!(ask(&offset, &spec.fit), Err(ScrewFitError::NotAScrew));
    }

    /// Each case over 2.3 climbs, as its wall and the reading of its net.
    fn read_walls() -> Vec<(&'static str, NurbsSurface<f64>, ScrewNet)> {
        cases()
            .into_iter()
            .map(|(name, mut s)| {
                s.rise = s.screw.climb.abs() * 2.3;
                let spec = built(&s, tol());
                let net = ScrewNet::read(&s, &spec.fit).expect("a screw's net");
                (name, spec.fit, net)
            })
            .collect()
    }

    fn holds(x: Interval, v: f64, by: f64) -> bool {
        x.ends()
            .is_some_and(|e| e.lo() - by <= v && v <= e.hi() + by)
    }

    /// **The measures are the net's own**: the flux about a centre off the
    /// axis and the area, over the whole chart and over a part whose edges
    /// are no knots, against Gauss' rule on the stored net's partials; and
    /// each is held close.
    #[test]
    fn a_wall_measures_what_its_net_does() {
        // Four points on each part integrate the flux and the area to
        // rounding, the parts being a span or less.
        let (a, b) = (0.861_136_311_594_052_6, 0.339_981_043_584_856_3);
        let (wa, wb) = (0.347_854_845_137_453_85, 0.652_145_154_862_546_2);
        let rule = [(-a, wa), (-b, wb), (b, wb), (a, wa)];
        let centre = Point3::new(0.301, -0.2005, 0.1002);
        for (name, fit, net) in read_walls() {
            let end = fit.knot_values_v().domain().1;
            for (u, v) in [
                ((0.0, 1.0), (0.0, end)),
                ((0.13, 0.71), (0.3 * end, 0.45 * end)),
            ] {
                let cuts = |knots: &Knots<f64>, (lo, hi): (f64, f64)| {
                    let mut at = vec![lo];
                    at.extend(
                        knots
                            .values()
                            .iter()
                            .copied()
                            .filter(|k| lo < *k && *k < hi),
                    );
                    at.push(hi);
                    at.dedup();
                    at
                };
                let (cu, cv) = (cuts(fit.knot_values_u(), u), cuts(fit.knot_values_v(), v));
                let (mut flux, mut area) = (0.0, 0.0);
                for x in cu.windows(2) {
                    for y in cv.windows(2) {
                        for (s, ws) in rule {
                            for (t, wt) in rule {
                                let at =
                                    |c: &[f64], s: f64| 0.5 * (c[0] + c[1] + s * (c[1] - c[0]));
                                let jet = fit.ders(at(x, s), at(y, t));
                                let n = jet.du.cross(jet.dv);
                                let w = ws * wt * 0.25 * (x[1] - x[0]) * (y[1] - y[0]);
                                flux += w * (jet.point - centre).dot(n);
                                area += w * long(n);
                            }
                        }
                    }
                }
                let own = net
                    .measure(u, v, Some(centre.map(Interval::from_f64)))
                    .expect("measured");
                for (what, held, sum) in [("flux", own.flux, flux), ("area", own.area, area)] {
                    let by = 1e-9 * sum.abs().max(1e-3 * area);
                    assert!(holds(held, sum, by), "{name}, {what}: {held:?} for {sum:e}");
                    let e = held.ends().expect("held");
                    assert!(
                        e.hi() - e.lo() <= 1e-4 * area.max(sum.abs()),
                        "{name}, {what}: {held:?}"
                    );
                }
            }
            assert!(net.measure((0.0, 1.0), (0.0, 2.0 * end), None).is_none());
        }
    }

    /// **No wall bends more than its bound**, which is within ten times
    /// the most that is found: how fast the normal turns, between points a
    /// little apart in every direction of the chart.
    #[test]
    fn a_wall_bends_no_more_than_its_bound() {
        for (name, fit, net) in read_walls() {
            let bend = net.bend().expect("read");
            let end = fit.knot_values_v().domain().1;
            let at = |u: f64, v: f64| {
                let jet = fit.ders(u, v * end);
                (jet.point, jet.du.cross(jet.dv).normalize())
            };
            let mut most: f64 = 0.0;
            for i in 1..60 {
                for j in 1..40 {
                    let (u, v) = (f64::from(i) / 60.0, f64::from(j) / 40.0);
                    let (p, n) = at(u, v);
                    for k in 0..24 {
                        let (s, c) = (f64::from(k) * core::f64::consts::PI / 12.0).sin_cos();
                        let (q, m) = at(u + 1e-3 * c, v + 1e-3 * s / 2.3);
                        most = most.max(long(m - n) / long(q - p));
                    }
                }
            }
            assert!(most <= bend * (1.0 + 1e-3), "{name}: {most} over {bend}");
            assert!(bend <= 10.0 * most, "{name}: {bend} for {most}");
        }
    }

    /// **A column stands where the wall passes the radius**, once for each
    /// time that it does, and what it is off any radius is held; a section
    /// that runs along the radius has none to name.
    #[test]
    fn a_column_stands_where_the_wall_passes_the_radius() {
        for (name, fit, net) in read_walls() {
            let frame = cases()[0].1.screw.frame;
            let end = fit.knot_values_v().domain().1;
            let from_axis = |u: f64, v: f64| {
                let d = fit.eval(u, v) - frame.origin();
                long(d - frame.axis() * d.dot(frame.axis()))
            };
            let row: Vec<f64> = (0..=4000)
                .map(|i| from_axis(f64::from(i) / 4000.0, 0.4 * end))
                .collect();
            let (low, high) =
                (row.iter()).fold((f64::INFINITY, 0.0_f64), |(l, h), r| (l.min(*r), h.max(*r)));
            if high - low < 1e-6 {
                assert!(net.columns_at(high, 1e-9).is_none(), "{name} runs along it");
                continue;
            }
            for share in [0.07, 0.31, 0.5, 0.83] {
                let radius = low + share * (high - low);
                let passes = (row.windows(2))
                    .filter(|w| (w[0] < radius) != (w[1] < radius))
                    .count();
                let columns = net.columns_at(radius, 1e-9).expect("read");
                assert_eq!(columns.len(), passes, "{name} at {share}: {columns:?}");
                for column in columns {
                    let (least, most) = net.off_radius(column.u, radius);
                    assert!(least == 0.0 && most < tol().eps() / 2.0, "{name}: {most:e}");
                    for v in [0.0, 0.21, 1.0] {
                        let off = (from_axis(column.u, v * end) - radius).abs();
                        assert!(off <= most, "{name}: {off:e} past {most:e}");
                        let off = (from_axis(column.u, v * end) - 1.1 * radius).abs();
                        let (least, most) = net.off_radius(column.u, 1.1 * radius);
                        assert!(least <= off && off <= most, "{name}: {off:e}");
                    }
                }
            }
            // Past either of them the wall stops short, and says so.
            for radius in [low - 1e-6, high + 1e-6] {
                let columns = net.columns_at(radius, 1e-9).expect("read");
                let short = |c: &RadiusColumn| c.end.is_some_and(|(_, past)| past < -0.9e-6);
                assert!(columns.iter().all(short), "{name}: {columns:?}");
            }
        }
    }

    /// **A wall lies between its two radii, and reaches both**: the
    /// distance from the axis of points over the whole of it.
    #[test]
    fn a_wall_lies_between_its_radii() {
        let walls = read_walls();
        assert_eq!(walls.len(), cases().len());
        for ((name, fit, net), (_, s)) in walls.into_iter().zip(cases()) {
            let radii = net.radii().expect("bounded");
            let (frame, end) = (s.screw.frame, net.chart_end());
            let (mut near, mut far) = (f64::INFINITY, 0.0_f64);
            for i in 0..=200 {
                for j in 0..=23 {
                    let p = fit.eval(f64::from(i) / 200.0, f64::from(j) / 23.0 * end);
                    let r = long((p - frame.origin()).cross(frame.axis()));
                    (near, far) = (near.min(r), far.max(r));
                }
            }
            assert!(
                radii.near <= near && far <= radii.far,
                "{name}: {near:e}, {far:e} in {radii:?}"
            );
            assert!(
                near - radii.near <= 0.01 * far && radii.far - far <= 0.01 * far,
                "{name}: {radii:?} is loose of {near:e}, {far:e}"
            );
        }
    }

    /// **What one span bounds holds on every span, and closely**: the
    /// partials' lengths and the area element at points of the whole wall,
    /// and the distance between two points of one span, wherever it is.
    #[test]
    fn one_span_bounds_every_span() {
        for (name, fit, net) in read_walls() {
            let stretch = net.stretch().expect("bounded");
            let one = net.span().expect("a span");
            let (spans, width) = net.spans();
            let mut sup: (f64, f64) = (0.0, 0.0);
            let mut inf = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
            for i in 0..=60 {
                for j in 0..=97 {
                    let u = f64::from(i) / 60.0;
                    let jet = fit.ders(u, f64::from(j) / 97.0 * int(spans) * width);
                    let (a, b, n) = (long(jet.du), long(jet.dv), long(jet.du.cross(jet.dv)));
                    sup = (sup.0.max(a), sup.1.max(b));
                    inf = (inf.0.min(a), inf.1.min(b), inf.2.min(n));
                }
            }
            let slip = 1.0 + 1e-12;
            assert!(
                sup.0 <= stretch.sup.0 * slip
                    && sup.1 <= stretch.sup.1 * slip
                    && inf.0 * slip >= stretch.inf.0
                    && inf.1 * slip >= stretch.inf.1
                    && inf.2 * slip >= stretch.area_inf,
                "{name}: {sup:?} {inf:?} in {stretch:?}"
            );
            assert!(
                stretch.sup.0 <= 1.05 * sup.0
                    && stretch.sup.1 <= 1.05 * sup.1
                    && stretch.area_inf >= 0.75 * inf.2,
                "{name}: {stretch:?} is loose of {sup:?} {inf:?}"
            );
            let (p, q) = ((0.21, 0.13), (0.83, 0.92));
            let of = |x: f64| Interval::from_f64(x * width);
            let far = |k: usize| {
                let at = |(u, t): (f64, f64)| fit.eval(u, (int(k) + t) * width);
                long(at(p) - at(q))
            };
            let at = |(u, t): (f64, f64)| one.eval(Interval::from_f64(u), of(t));
            let held = (at(p) - at(q)).norm();
            for k in [0, 1, spans / 2, spans - 1] {
                assert!(holds(held, far(k), 1e-15), "{name}, span {k}: {held:?}");
            }
        }
    }

    /// **The crossings have the sign that the net's own normals give**, at
    /// a shared strut and along a row against a plane square to the axis,
    /// and none is proved against a plane that the axis lies in.
    #[test]
    fn a_crossing_is_the_one_the_net_shows() {
        let walls = read_walls();
        let find = |name: &str, nth: usize| {
            let (_, fit, net) = walls
                .iter()
                .filter(|w| w.0 == name)
                .nth(nth)
                .expect("a case");
            (fit, net)
        };
        let normal = |fit: &NurbsSurface<f64>, u: f64, v: f64| {
            let jet = fit.ders(u, v);
            (jet.du.cross(jet.dv), jet)
        };
        for nth in [0, 1] {
            let ((crest, a), (flank, b)) = (find("crest", nth), find("flank", nth));
            let end = crest.knot_values_v().domain().1;
            // Fitted apart, the two take their own counts of spans.
            if a.spans().0 == b.spans().0 {
                let held = a.along_strut(b, (1.0, 0.0)).expect("one screw").turned;
                for v in [0.0, 0.37 * end, end] {
                    let ((m, jet), (n, _)) = (normal(crest, 1.0, v), normal(flank, 0.0, v));
                    let width = a.spans().1;
                    let turned = m.cross(n).dot(jet.dv) * width.powi(3);
                    assert!(
                        holds(held, turned, 1e-9 * turned.abs()),
                        "{held:?} {turned:e}"
                    );
                }
                assert!(held.ends().is_some_and(|e| e.lo() > 0.0 || e.hi() < 0.0));
            }
            assert!(a.along_strut(b, (0.5, 0.0)).is_none());
            assert!(
                a.along_strut(find("crest", 1 - nth).1, (1.0, 0.0))
                    .is_none()
            );
        }
        let axis = Vec3::new(1.0, 2.0, 2.0) / 3.0;
        for (name, fit, net) in &walls {
            let held = net
                .along_row(axis.map(Interval::from_f64))
                .expect("a plane square to the axis");
            for i in 0..=20 {
                for v in [0.0, 0.41] {
                    let (n, jet) = normal(fit, f64::from(i) / 20.0, v);
                    let turned = n.cross(axis).dot(jet.du) * net.spans().1;
                    assert!(
                        holds(held, turned, 1e-9 * turned.abs()),
                        "{name}: {held:?} {turned:e}"
                    );
                }
            }
            assert!(
                held.ends().is_some_and(|e| e.lo() > 0.0 || e.hi() < 0.0),
                "{name}: {held:?}"
            );
            let beside = net.along_row(
                Vec3::new(2.0, 1.0, -2.0).map(Interval::from_f64) / Interval::from_f64(3.0),
            );
            assert!(beside.is_none_or(|x| x.ends().is_none_or(|e| e.lo() < 0.0 && e.hi() > 0.0)));
        }
    }

    /// **Two walls whose curves run smoothly on touch along their strut**,
    /// to rounding and not to the fits' error, and two that lean by a
    /// thousandth do not.
    #[test]
    fn walls_whose_sections_run_on_touch() {
        for (name, s) in cases() {
            let ((a, b), mid) = (s.span, 0.5 * (s.span.0 + s.span.1));
            let s = SweptByScrew {
                rise: s.screw.climb.abs() * 0.6,
                ..s
            };
            let half = |span| SweptByScrew { span, ..s.clone() };
            let read = |s: &SweptByScrew<f64>, far: f64| {
                let section = fit_section(s, tol()).expect("fits");
                let spans = turn_spans(&s.screw, s.rise, far, tol()).expect("turns");
                let fit = wall(s, &section, spans).expect("stands").fit;
                ScrewNet::read(s, &fit).expect("a screw's net")
            };
            let far = fit_section(&s, tol()).expect("fits").reach();
            let (one, two) = (read(&half((a, mid)), far), read(&half((mid, b)), far));
            let strut = one.along_strut(&two, (1.0, 0.0)).expect("one screw");
            assert!(strut.sine_sup < 1e-9, "{name}: {strut:?}");
            if let Curve3::Line(line) = &s.curve {
                let d = line.dir.get();
                let out = d.cross(s.screw.frame.axis().cross(d));
                let corner = line.origin + d * mid;
                let leant = d + out * (1.0e-3 / long(out));
                let leant = SweptByScrew {
                    curve: Curve3::line(corner, UnitVec3::squared(leant)),
                    span: (0.0, b - mid),
                    ..s.clone()
                };
                let strut = one
                    .along_strut(&read(&leant, far), (1.0, 0.0))
                    .expect("one screw");
                assert!(strut.sine_sup > 1e-4, "{name}: {strut:?}");
            }
        }
    }
}
