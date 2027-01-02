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
//! The three are read in the frame's coordinates, and what the frame's
//! vectors are off square is charged beside them.
//!
//! The first two compare a polynomial with an analytic function over a
//! span, as the difference of their Taylor coefficients about its middle
//! and a Lagrange remainder read over the whole of it. Everything runs in
//! interval arithmetic, whatever the scalar.

mod bend;
mod contact;
mod line;
mod measure;
mod span;
mod spiral;
mod stand;
mod straight;

use core::num::NonZeroUsize;
use std::sync::OnceLock;

pub use contact::StrutCrossing;
pub use span::WallStretch;
pub use spiral::{
    CoaxialCone, ConeCrossing, SectionTravel, Spiral, SpiralCertificate, SpiralUnfit, fit_spiral,
};
pub use stand::{ColumnsUnshown, RadiusColumn, WallHelix, WallRadii};
pub use straight::StraightWall;

use crate::NurbsSurface;
use crate::surfaces::approx::{ApproxWindow, ScrewCertificate, SurfaceDescription};
use crate::surfaces::screw::SweptByScrew;
use geom_core::bracket_mid;
use geom_core::interval::certified_hi;
use geom_core::scalar_map::Reads;
use geom_core::spline::{Knots, SplineError};
use geom_core::{
    Bounds as _, CertifiedBounds, CertifiedEnclosure, Interval, KERNEL_DEFECT_ENDING, Lit,
    NOT_YET_ENDING, Real, Share, SpanLocate, Tol, lit,
};

/// The degree of both splines: the highest whose plane cap has its area
/// read exactly (`props`).
// work-bound: unspendable — no loop: a degree
const DEGREE: usize = 5;

/// How many Taylor coefficients a span is compared through; one more
/// bounds the rest.
// work-bound: unspendable — every term is always read, and the certificate bounds the rest
const TERMS: usize = 12;

/// The share of ε that a fit is made to. The rest is for what is built on
/// a wall and certified within ε of it: its rims and its struts.
const FIT_SHARE: f64 = 0.125;

/// The fewest spans for each turn, of the screw and of the flat section:
/// a control net that turns further in a span encloses its own normals
/// too loosely for the readers of a face.
const LEAST_PER_TURN: f64 = 24.0;

/// The most spans either way. Past it a sweep refuses.
// work-bound: cap — refuses as `ScrewFitError::TooManySpans`
const MOST_SPANS: usize = 1 << 14;

/// A direction of a screw wall's chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrewWay {
    /// Along the screw, whose turns set the spans.
    Turn,
    /// Along the section, whose height in climbs and own turn set them.
    Section,
}

/// What puts most of a wall's certified distance from its screw there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrayCause {
    /// The width of the numbers that the screw and its curve are stated
    /// with.
    Width,
    /// The spacing of numbers as far from the world's origin as the
    /// frame's own origin is.
    Place,
    /// The fit itself.
    Fit,
}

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
        /// Which direction.
        way: ScrewWay,
        /// The bound asked, in metres.
        target: f64,
    },
    /// The certified distance between the fit and the screw is above ε.
    Strays {
        /// The certified bound, in metres.
        bound: f64,
        /// The bound it had to keep, in metres.
        tolerance: f64,
        /// What most of it comes from.
        cause: StrayCause,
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
            Self::TooManySpans { way, target } => write!(
                f,
                "a screw's wall needs more than {MOST_SPANS} spans {} to be fitted to {target:e} m",
                match way {
                    ScrewWay::Turn => "along its turns",
                    ScrewWay::Section => "along its section",
                }
            ),
            Self::Strays {
                bound,
                tolerance,
                cause,
            } => write!(
                f,
                "a screw's wall is certified only to {bound:e} m of its screw, and the tolerance \
                 is {tolerance:e} m{}",
                match cause {
                    StrayCause::Width => ": its numbers are stated in ranges as wide as that",
                    StrayCause::Place =>
                        ": numbers as large as its place from the origin are no finer than that",
                    StrayCause::Fit => "",
                }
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
            Self::TooManySpans {
                way: ScrewWay::Turn,
                ..
            } => {
                "Recourse: make the screw shorter, bring its section nearer the axis, or take a \
                 coarser tolerance"
            }
            Self::TooManySpans {
                way: ScrewWay::Section,
                ..
            } => "Recourse: give a section that is shorter along the axis against its climb",
            Self::Strays {
                cause: StrayCause::Width,
                ..
            } => {
                "Recourse: give the climb, how far the screw goes and the section in narrower \
                 ranges, make the screw shorter, or take a coarser tolerance"
            }
            Self::Strays {
                cause: StrayCause::Place,
                ..
            } => "Recourse: sweep nearer the origin and move the body, or take a coarser tolerance",
            Self::Strays {
                cause: StrayCause::Fit,
                ..
            } => "Recourse: a smaller section, or a coarser tolerance",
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

/// **The Taylor coefficients of the curve that the screw moves**, `n` of
/// them, about its parameter `t`: `w` in the plane square to the axis, and `z`
/// its height.
#[allow(clippy::type_complexity)]
fn curve_series<T: Real>(
    s: &SweptByScrew<T>,
    t: T,
    n: usize,
) -> Result<(Vec<C<T>>, Vec<T>), ScrewFitError> {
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
    Ok((w, z))
}

/// **The Taylor coefficients of the flat section**, `n` of them, about the
/// curve's parameter `t`: `F = w·e^{−iωz}` ([`curve_series`]).
fn flat_series<T: Real>(s: &SweptByScrew<T>, t: T, n: usize) -> Result<Vec<C<T>>, ScrewFitError> {
    let (w, z) = curve_series(s, t, n)?;
    Ok(turned_series(&w, &z, T::zero() - s.screw.rate()))
}

/// The coefficients of `w·e^{i·rate·z}`, as many as `w` and `z` have.
fn turned_series<T: Real>(w: &[C<T>], z: &[T], rate: T) -> Vec<C<T>> {
    let n = w.len();
    // `y = e^{g}` for `g = i·rate·z`: `k·y_k = Σ j·g_j·y_{k−j}`.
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
    (0..n)
        .map(|k| (0..=k).fold(zero(), |a, j| add(a, mul(w[j], y[k - j]))))
        .collect()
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
/// rotation.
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
/// How the crossings and the area cut a span is each their own choice.
// work-bound: unspendable — every part is always read; the number is how close the bound stands
const STRAY_PARTS: usize = 8;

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
    let reach = 1.0 / int(STRAY_PARTS);
    let most = (0..STRAY_PARTS)
        .map(|part| {
            let at =
                Interval::integer(2 * part + 1) / Interval::integer(STRAY_PARTS) - Interval::one();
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

/// The least length of a span of `spans` even ones over `[0, 1]`: they are
/// even to rounding.
fn narrowest(spans: usize) -> f64 {
    even_knots(spans, spans)
        .windows(2)
        .map(|w| w[1] - w[0])
        .filter(|w| *w > 0.0)
        .fold(f64::INFINITY, geom_core::interval::min_bound)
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
    poles_of(|t, n| flat_series(s, t, n), s.span, spans)
}

/// The poles over `spans` even spans of `(a, b)` of the function whose
/// `n` Taylor coefficients about `t` are `series(t, n)` (module docs), on
/// [`even_shares`] of the spans.
fn poles_of<T: Real, E>(
    series: impl Fn(T, usize) -> Result<Vec<C<T>>, E>,
    (a, b): (T, T),
    spans: usize,
) -> Result<Vec<C<T>>, E> {
    let along = (b - a) / T::integer(spans);
    let even = (0..spans + DEGREE)
        .map(|j| {
            let of = series(a + along * greville(j), TERMS)?;
            let mut power = T::one();
            Ok(of.into_iter().zip(MOMENTS).fold(zero(), |sum, (c, m)| {
                let term = scale(c, power * T::lit(m));
                power = power * along;
                add(sum, term)
            }))
        })
        .collect::<Result<Vec<_>, E>>()?;
    let mut poles = clamped(&even);
    // The fit starts and ends on the flat section and along it, so two
    // walls whose curves run smoothly on meet smoothly: a fit's own error
    // would lean them apart by more than the band.
    let last = poles.len() - 1;
    let step = along / T::integer(DEGREE);
    let ends = [series(a, 2)?, series(b, 2)?];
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
    strays_of(
        |t, n| flat_series(s, t, n),
        s.span,
        row.len() - DEGREE,
        spline_pieces(row),
    )
}

/// The Taylor coefficients of the spline with the poles `row` on even knots
/// over `[0, 1]`, on its span `k` and about `mid`.
fn spline_pieces(row: &[C<Interval>]) -> impl Fn(usize, Interval) -> Vec<C<Interval>> {
    let spans = row.len() - DEGREE;
    let held = points(&even_knots(spans, spans));
    move |k, mid| piece_series(&held, k + DEGREE, &row[k..=k + DEGREE], mid)
}

/// **The most that a curve in pieces is off a function**, over all of
/// `(a, b)`: the function's Taylor coefficients about `t` are `series(t, n)`,
/// and the curve's over the even span `k` of `spans`, in the share of
/// `(a, b)` and about `mid`, are `fit(k, mid)`.
fn strays_of<E>(
    series: impl Fn(Interval, usize) -> Result<Vec<C<Interval>>, E>,
    (a, b): (Interval, Interval),
    spans: usize,
    fit: impl Fn(usize, Interval) -> Vec<C<Interval>>,
) -> Result<f64, E> {
    let knots = even_knots(spans, spans);
    let along = b - a;
    let mut most: f64 = 0.0;
    for k in 0..spans {
        let (lo, hi) = (knots[k + DEGREE], knots[k + DEGREE + 1]);
        let mid = bracket_mid((lo, hi));
        let half = certified_hi((point(hi) - point(mid)).max(point(mid) - point(lo)));
        let at = |x: Interval| a + along * x;
        // The function's series runs in its own parameter; the fit's in the
        // share of it.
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
        let of = shares(series(at(point(mid)), TERMS)?);
        let rest = shares(series(at(Interval::from_bounds(lo, hi)), TERMS + 1)?)[TERMS];
        let fit = fit(k, point(mid));
        most = geom_core::interval::max_bound(most, strays(&fit, &of, rest, half));
    }
    Ok(most)
}

/// The least number of spans from `least` on, growing by a third, whose
/// bound `strays` answers is within `target`, or past which more spans do
/// not help: what is left then is the width of the numbers themselves,
/// which the certificate answers for. `way` is what a refusal names.
fn spans_within(
    way: ScrewWay,
    least: f64,
    target: f64,
    mut strays: impl FnMut(usize) -> Result<f64, ScrewFitError>,
) -> Result<usize, ScrewFitError> {
    if !least.is_finite() || least > int(MOST_SPANS) {
        return Err(ScrewFitError::TooManySpans { way, target });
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
            return Err(ScrewFitError::TooManySpans { way, target });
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
    spans_within(ScrewWay::Turn, least, target, |n| {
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
    let spans = spans_within(ScrewWay::Section, least, target, |n| {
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
    let along = section.poles.len() - DEGREE;
    let ones = vec![T::one(); net.len()];
    let fit = NurbsSurface::new(
        clamped_knots(DEGREE, (along, along)).map_err(of)?,
        clamped_knots(DEGREE, (spans, chart_whole(spans))).map_err(of)?,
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

/// The clamped knots `0, 1 … spans`, each over `whole`, as a spline of
/// `degree` holds them.
fn clamped_knots<T: SpanLocate>(
    degree: usize,
    (spans, whole): (usize, usize),
) -> Result<Knots<T>, SplineError> {
    let one = NonZeroUsize::MIN;
    let end = one.saturating_add(degree);
    let runs = (0..=spans).map(|k| {
        let run = if k == 0 || k == spans { end } else { one };
        (T::share(Share::of(k, whole)), run)
    });
    Knots::new(runs.collect(), degree)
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
    /// [`frame_skew`] of the frame.
    skew: f64,
    /// The most that the stored net's partials in `u` and in `s` are off
    /// the product's: two poles' differences, over a span.
    slack: (f64, f64),
    /// [`Self::stretch`]'s answer.
    stretch: OnceLock<Option<WallStretch>>,
    /// [`Self::radii`]'s answer.
    radii: OnceLock<Option<WallRadii>>,
    /// [`Self::bend`]'s answer.
    bend: OnceLock<Option<f64>>,
    /// The section's spans as a line is read against them ([`line`](mod@line)).
    parts: OnceLock<Option<Vec<line::Part>>>,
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
        let by = point(net_sup) * Interval::integer(2 * DEGREE);
        Ok(Self {
            stretch: OnceLock::new(),
            radii: OnceLock::new(),
            bend: OnceLock::new(),
            parts: OnceLock::new(),
            skew: frame_skew(&s.screw.frame),
            slack: (certified_hi(by / point(narrowest(along))), certified_hi(by)),
            of: s,
            section,
            spans,
            theta,
            centre,
            net_sup,
        })
    }
}

impl ScrewNet {
    /// How far the net is from the screw that it is read against, by part
    /// (module docs, "The certificate"), whatever the run's ε.
    ///
    /// # Errors
    ///
    /// [`ScrewFitError::NotFinite`], and [`ScrewFitError::Shape`] past the
    /// count of spans that a certificate states.
    fn strays(&self) -> Result<ScrewCertificate, ScrewFitError> {
        let section_sup = section_strays(&self.of, &self.section)?;
        let told = self.told(max_size(&self.section), section_sup);
        if !told.hull.is_finite() {
            return Err(ScrewFitError::NotFinite);
        }
        Ok(ScrewCertificate {
            spans: u32::try_from(self.spans).map_err(|_| ScrewFitError::Shape)?,
            section_sup,
            turn_sup: told.turn,
            net_sup: self.net_sup,
            frame_sup: told.frame,
            hull_sup: told.hull,
        })
    }

    /// **How far the stored points of a part of the section within `reach` of
    /// the axis are from the screw of that part, all along it**, where the part
    /// itself is `section` off: for the whole section, and for a point of it,
    /// which draws a helix ([`Self::helix`]).
    fn told(&self, reach: f64, section: f64) -> Told {
        let turn = up_mul(turn_strays(self.theta, self.centre), reach);
        // All of that is read in the frame's coordinates. Of `RᵀR = 1 + E`
        // with `|E|` at most the skew, a point's coordinates are off by
        // `|E|` of how far it stands from the frame's origin, and a length read
        // in them is the world's over `√(1 − |E|)`.
        let far = up(up(reach, section), certified_hi(self.of.rise.abs()));
        let frame = up_mul(self.skew, far);
        let told = up(up(up(section, turn), self.net_sup), frame);
        let hull = if self.skew <= 0.5 {
            up_mul(told, up(1.0, self.skew))
        } else {
            f64::NAN
        };
        Told { turn, frame, hull }
    }
}

/// [`ScrewNet::told`]'s parts, in metres: what the turn's fit and the frame
/// add, and all of it. The last is not finite where nothing is known.
struct Told {
    turn: f64,
    frame: f64,
    hull: f64,
}

/// How far a frame's three vectors are from unit and square: a bound on
/// `|RᵀR − 1|`, which bounds by how much of a length the coordinates in it
/// err.
fn frame_skew(frame: &crate::Frame<Interval>) -> f64 {
    let axes = [frame.u_ref(), frame.v_ref(), frame.axis()];
    let mut skew = Interval::zero();
    for (i, a) in axes.iter().enumerate() {
        for (j, b) in axes.iter().enumerate() {
            let one = if i == j {
                Interval::one()
            } else {
                Interval::zero()
            };
            skew = skew + (a.dot(*b) - one).abs();
        }
    }
    certified_hi(skew)
}

// ----------------------------------------------------- the certificate

/// What most of `bound`, a wall's distance from its screw, comes from: the
/// widths of the numbers in `s`, each as far as it carries a point that
/// stands `reach` from the axis, or the spacing of numbers at the frame's
/// place. A guide for a refusal's words, and not a proof.
fn stray_cause(s: &SweptByScrew<Interval>, reach: f64, bound: f64) -> StrayCause {
    let width = |x: Interval| x.ends().map_or(f64::INFINITY, |e| e.hi() - e.lo());
    let most = |x: Interval| certified_hi(x.abs());
    let o = s.screw.frame.origin();
    let turned = most(s.rise * s.screw.rate()) * reach;
    let widths = width(o.x)
        + width(o.y)
        + width(o.z)
        + width(s.span.0)
        + width(s.span.1)
        + width(s.rise) * (1.0 + most(s.screw.rate()) * reach)
        + turned * width(s.screw.climb) / most(s.screw.climb);
    let spacing = |x: Interval| most(x).next_up() - most(x);
    let ulp = spacing(o.x) + spacing(o.y) + spacing(o.z);
    if widths >= ulp && widths >= bound / 8.0 {
        StrayCause::Width
    } else if ulp >= bound / 32.0 {
        StrayCause::Place
    } else {
        StrayCause::Fit
    }
}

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
    let strays = net.strays()?;
    let hull_sup = strays.hull_sup;
    if hull_sup > tol.eps() {
        return Err(ScrewFitError::Strays {
            bound: hull_sup,
            tolerance: tol.eps(),
            cause: stray_cause(&net.of, max_size(&net.section), hull_sup),
        });
    }
    Ok(strays)
}

// ------------------------------------------------------------ the lane

/// **The door that fits and certifies a screw's wall**, as a pass that runs at
/// every scalar holds it. Its one constructor asks for certification
/// arithmetic, so a value of it says that the scalar certifies; at a dual
/// the type has no value.
///
/// ```compile_fail,E0277
/// let _ = geom::surfaces::screw_fit::ScrewLane::<geom_core::Dual64>::certified();
/// ```
#[derive(Clone, Copy, Debug)]
#[allow(clippy::type_complexity)]
pub struct ScrewLane<T: Real> {
    certify: fn(
        &SurfaceDescription<T>,
        &NurbsSurface<T>,
        ApproxWindow,
        Tol,
    ) -> Result<ScrewCertificate, ScrewFitError>,
    fitting: fn(&SweptByScrew<T>, Tol) -> Result<FlatFit<T>, ScrewFitError>,
}

impl<T: CertifiedBounds> ScrewLane<T> {
    /// The certifying body.
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            certify: certify_screw::<T>,
            fitting: fit_section::<T>,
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
        (self.fitting)(s, tol)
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
mod wiring_rows {
    //! The lane's door, pinned by pointer identity at each certifying scalar
    //! (`topo/tests/certified_enclosure_impl_census.rs`, "Why a wiring row
    //! compares pointers").
    use super::{CertifiedBounds, ScrewLane, certify_screw, fit_section};

    /// `Ok(())` when every field holds its body; otherwise the name of the
    /// first that does not.
    fn holds_the_certified_screw_lane<T: CertifiedBounds>() -> Result<(), &'static str> {
        let lane = ScrewLane::<T>::certified();
        if !std::ptr::fn_addr_eq(lane.certify, certify_screw::<T> as fn(_, _, _, _) -> _) {
            return Err("certify is not `certify_screw`");
        }
        if !std::ptr::fn_addr_eq(lane.fitting, fit_section::<T> as fn(_, _) -> _) {
            return Err("fitting is not `fit_section`");
        }
        Ok(())
    }

    #[test]
    fn f64_is_wired_to_the_certified_screw_lane() {
        assert_eq!(
            holds_the_certified_screw_lane::<f64>(),
            Ok(()),
            "`ScrewLane::<f64>::certified()`"
        );
    }

    #[test]
    fn sym_over_f64_is_wired_to_the_certified_screw_lane() {
        assert_eq!(
            holds_the_certified_screw_lane::<geom_core::Sym<f64>>(),
            Ok(()),
            "`ScrewLane::<Sym<f64>>::certified()`"
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_screw_lane() {
        assert_eq!(
            holds_the_certified_screw_lane::<geom_core::Probe>(),
            Ok(()),
            "`ScrewLane::<Probe>::certified()`"
        );
    }

    #[test]
    fn interval_is_wired_to_the_certified_screw_lane() {
        assert_eq!(
            holds_the_certified_screw_lane::<geom_core::Interval>(),
            Ok(()),
            "`ScrewLane::<Interval>::certified()`"
        );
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

    pub(super) fn tol() -> Tol {
        Tol::witness()
    }

    pub(super) fn long(v: Vec3<f64>) -> f64 {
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
            (Curve3::line(a, UnitVec3::along(d)), (0.0, long(d)))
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

    pub(super) fn built(s: &SweptByScrew<f64>, tol: Tol) -> crate::SurfaceSpec<f64> {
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

    /// **A wall's column is as near its helix as is said**
    /// ([`ScrewNet::helix`]), all along it, and that is not many times what it
    /// is measured to be; and a helix is no farther from the wall's column than
    /// the wall is from its screw, whose certificate is the one sum of both.
    ///
    /// *Red where* the turn's own fit is left out of what the helix is off. The
    /// other parts, the net's poles and the frame, are rounding here, and no
    /// row tells them from none.
    #[test]
    fn a_column_keeps_to_its_helix_and_it_says_by_how_much() {
        for (name, one) in cases() {
            for turns in [1.0, 20.0] {
                let s = SweptByScrew {
                    rise: one.rise * turns,
                    ..one.clone()
                };
                let spec = built(&s, tol());
                let net = ScrewNet::read(&s, &spec.fit).unwrap();
                let cert = certify_screw(&spec.description, &spec.fit, spec.window, tol()).unwrap();
                let end = net.chart_end();
                for u in [0.0, 0.3, 1.0] {
                    let helix = net.helix(u).unwrap();
                    assert!(helix.off <= cert.hull_sup, "{name}: {cert:?}");
                    let mid = |x: Interval| x.middle().unwrap();
                    let (x, y) = (mid(helix.at.0), mid(helix.at.1));
                    let most = (0..=501_u32)
                        .map(|k| {
                            let v = end * f64::from(k) / 501.0;
                            let (sin, cos) = (mid(helix.turn) * v).sin_cos();
                            let on = (x * cos - y * sin, x * sin + y * cos, mid(helix.rise) * v);
                            long(spec.fit.eval(u, v) - s.screw.frame.at_local(on))
                        })
                        .fold(0.0, f64::max);
                    assert!(
                        most <= helix.off && most > helix.off / 20.0,
                        "{name} at {turns}, {u}: {most:e} sampled, {:e} said",
                        helix.off
                    );
                }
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

    /// **A long wall is held to its screw to its last turn**: over forty
    /// turns, a pole of any span moved by twice ε is refused, and a climb
    /// off by a part in a million is seen as the way that it carries the
    /// far end, and refused where that is more than ε.
    #[test]
    fn a_long_wall_strays_at_its_far_end() {
        let (_, mut s) = cases().remove(1);
        s.rise *= 40.0;
        let spec = built(&s, tol());
        let eps = tol().eps();
        let ask = |d: &SurfaceDescription<f64>, fit: &NurbsSurface<f64>| match certify_screw(
            d,
            fit,
            spec.window,
            tol(),
        ) {
            Ok(cert) => (true, cert.hull_sup),
            Err(ScrewFitError::Strays { bound, .. }) => (false, bound),
            Err(e) => panic!("{e}"),
        };
        assert!(ask(&spec.description, &spec.fit).0);
        let (nu, nv) = spec.fit.control_counts();
        for (row, column) in [(0, nv / 2), (nu / 2, nv - 5), (nu - 1, nv - 1)] {
            let at = row * nv + column;
            let moved = spec.fit.map_points_indexed(|k, p| {
                let by = if k == at { 2.0 * eps } else { 0.0 };
                p + Vec3::new(0.0, by, 0.0)
            });
            let (kept, bound) = ask(&spec.description, &moved);
            assert!(!kept && bound >= 1.9 * eps, "{row}, {column}: {bound:e}");
        }
        for part in [1.0e-6, -1.0e-6] {
            let screw = Screw {
                climb: s.screw.climb * (1.0 + part),
                ..s.screw
            };
            let other = SurfaceDescription::Screw(SweptByScrew { screw, ..s.clone() });
            // The far end turns by this much too little, at no less than
            // the thread's root.
            let off = core::f64::consts::TAU * 40.0 * 1.0e-6 * 2.4e-3;
            let (kept, bound) = ask(&other, &spec.fit);
            assert!(bound >= off, "{part:e}: {bound:e} for {off:e}");
            assert_eq!(kept, bound <= eps, "{part:e}: {bound:e}");
        }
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
                let along = net.columns_at(high, 1e-9).expect_err(name);
                assert_eq!(along, ColumnsUnshown::Along, "{name}");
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
                    // The row's own sine to the cylinder there, and no more.
                    let jet = fit.ders(column.u, 0.4 * end);
                    let out = jet.point - frame.origin();
                    let out = (out - frame.axis() * out.dot(frame.axis())).normalize();
                    let sine = (jet.du.dot(out) / long(jet.du)).abs();
                    let across = column.across;
                    assert!(
                        across <= sine * (1.0 + 1e-6),
                        "{name}: {across} over {sine}"
                    );
                    assert!(across >= 0.5 * sine, "{name}: {across} for {sine}");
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

    /// **A cylinder just inside or outside where a wall comes nearest the axis
    /// is read as clear of it or crossing it twice**, and one within the room
    /// asked for as touching it: the side of a twisted bar, whose section turns
    /// back at its middle.
    #[test]
    fn a_wall_that_turns_back_is_told_from_one_that_crosses() {
        let (_, crest) = cases().remove(0);
        let frame = crest.screw.frame;
        let from = frame.at_local((2.0e-3, -1.5e-3, 0.0));
        let to = frame.at_local((2.0e-3, 1.5e-3, 0.0));
        let s = SweptByScrew {
            screw: Screw {
                frame,
                climb: -2.0e-2,
            },
            curve: Curve3::line(from, UnitVec3::along(to - from)),
            span: (0.0, long(to - from)),
            rise: 5.0e-3,
        };
        let net = ScrewNet::read(&s, &built(&s, tol()).fit).expect("a net");
        let room = 10.0 * tol().eps();
        for by in [2.0 * room, 10.0 * room, 3.4e-6_f64.max(3.0 * room), 1e-4] {
            let clear = net.columns_at(2.0e-3 - by, room).expect("read");
            assert!(clear.is_empty(), "{by:e} inside: {clear:?}");
            let crossed = net.columns_at(2.0e-3 + by, room).expect("read");
            assert_eq!(crossed.len(), 2, "{by:e} outside: {crossed:?}");
        }
        for by in [-0.5 * room, 0.0, 0.5 * room] {
            let touched = net.columns_at(2.0e-3 + by, room);
            assert!(
                matches!(touched, Err(ColumnsUnshown::Along)),
                "{by:e}: {touched:?}"
            );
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
                near - radii.near <= 0.001 * far && radii.far - far <= 0.001 * far,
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
                    curve: Curve3::line(corner, UnitVec3::along(leant)),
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

    /// **A line's wall is straight along `u` on its leaning chart, and turns
    /// along `w` as the bounds say**, and the product of the two ways is what it
    /// says. Against the described wall, differenced:
    /// each bound is above what is found at every place and at most a
    /// hundredth over the most that is, the run along `u` is straight to
    /// rounding, and the fit is within the stray. An arc's wall has no such
    /// chart. Red where the lean, a bound's factor or the hand is wrong.
    #[test]
    fn a_lines_wall_is_straight_along_its_leaning_chart() {
        // Every section there lies in a half-plane of the axis. A bar's side
        // lies in none: its line passes the axis on one side or the other.
        let bar = cases().into_iter().filter(|(name, _)| *name == "flank");
        let bar = bar.map(|(_, s)| {
            let at = |y: f64, z: f64| s.screw.frame.at_local((2.0e-3, y, z));
            let (a, b) = (at(-1.0e-3, 0.0), at(1.5e-3, 0.2e-3));
            let curve = Curve3::line(a, UnitVec3::along(b - a));
            let span = (0.0, long(b - a));
            ("bar", SweptByScrew { curve, span, ..s })
        });
        for (name, s) in cases().into_iter().chain(bar) {
            let s = SweptByScrew {
                rise: s.screw.climb.abs() * 1.7,
                ..s
            };
            let fit = built(&s, tol()).fit;
            let net = ScrewNet::read(&s, &fit).expect("a screw's net");
            let Some(wall) = net.straight() else {
                assert!(matches!(s.curve, Curve3::Circle(_)), "{name}");
                continue;
            };
            assert!(wall.stray <= tol().eps() / 4.0, "{name}: {wall:?}");
            let own = |u: f64, w: f64| (u, w + wall.slope * u);
            let on = |u: f64, w: f64| {
                let (u, v) = own(u, w);
                s.at(u, v * s.rise / wall.end)
            };
            let (du, dw) = (1.0e-2, 1.0e-4 * wall.end);
            let mut most = [0.0_f64; 5];
            for (i, j) in (0..=8).flat_map(|i| (0..=8).map(move |j| (i, j))) {
                let u = du + (1.0 - 2.0 * du) * f64::from(i) / 8.0;
                let w = wall.end * f64::from(j) / 8.0;
                let at = |a: f64, b: f64| on(u + a * du, w + b * dw);
                let mid = at(0.0, 0.0);
                let bent = |p: Point3<f64>, q: Point3<f64>| long((p - mid) + (q - mid));
                let across = (at(1.0, 1.0) - at(1.0, -1.0)) - (at(-1.0, 1.0) - at(-1.0, -1.0));
                let (along, by) = (at(1.0, 0.0) - at(-1.0, 0.0), at(0.0, 1.0) - at(0.0, -1.0));
                let product = along.dot(by) / (4.0 * du * dw);
                assert!(
                    (product - wall.across).abs() <= 1.0e-5 * wall.first.0 * wall.first.1,
                    "{name}: {product:e} for {:e}",
                    wall.across
                );
                let found = [
                    long(at(1.0, 0.0) - at(-1.0, 0.0)) / (2.0 * du),
                    long(at(0.0, 1.0) - at(0.0, -1.0)) / (2.0 * dw),
                    bent(at(1.0, 0.0), at(-1.0, 0.0)),
                    long(across) / (4.0 * du * dw),
                    bent(at(0.0, 1.0), at(0.0, -1.0)) / dw.powi(2),
                ];
                for (m, x) in most.iter_mut().zip(found) {
                    *m = m.max(x);
                }
                let (u, v) = own(u, w);
                if (0.0..=wall.end).contains(&v) {
                    assert!(long(fit.eval(u, v) - on(u, w)) <= wall.stray, "{name}");
                }
            }
            assert!(most[2] < 1.0e-15, "{name}: bent by {:e} m", most[2]);
            assert!(wall.second.0 < 1.0e-12, "{name}: {wall:?}");
            let bounds = [
                (wall.first.0, most[0]),
                (wall.first.1, most[1]),
                (wall.second.1, most[3]),
                (wall.second.2, most[4]),
            ];
            for (k, (bound, found)) in bounds.into_iter().enumerate() {
                // Of the differences, what rounding and the steps leave.
                let by = 1.0e-5 * bound + 1.0e-9;
                assert!(found <= bound + by, "{name}, {k}: {found:e} over {bound:e}");
                assert!(
                    bound <= 1.01 * found + 1.0e-9,
                    "{name}, {k}: {bound:e} for {found:e}"
                );
            }
        }
    }

    /// Points of the net against the screw: the most that one is off.
    fn sampled(s: &SweptByScrew<f64>, fit: &NurbsSurface<f64>, (nu, nv): (u32, u32)) -> f64 {
        let end = fit.knot_values_v().domain().1;
        let mut most: f64 = 0.0;
        for i in 0..=nu {
            for j in 0..=nv {
                let (u, v) = (f64::from(i) / f64::from(nu), f64::from(j) / f64::from(nv));
                most = most.max(long(fit.eval(u, v * end) - s.at(u, v * s.rise)));
            }
        }
        most
    }

    fn asked(
        spec: &crate::SurfaceSpec<f64>,
        fit: &NurbsSurface<f64>,
    ) -> Result<ScrewCertificate, ScrewFitError> {
        certify_screw(&spec.description, fit, spec.window, tol())
    }

    /// The bound of an answer, given or refused.
    fn bound_of(answer: Result<ScrewCertificate, ScrewFitError>) -> f64 {
        match answer {
            Ok(cert) => cert.hull_sup,
            Err(ScrewFitError::Strays { bound, .. }) => bound,
            Err(e) => panic!("{e}"),
        }
    }

    /// **A wall that is one section turned, of a section that is wrong in
    /// one place**: each pole of the section in turn is off by what puts
    /// the wall 1.1 ε from its screw at its worst, and the net is that
    /// section's product throughout. Only the section's own term sees it,
    /// and only on the spans that the pole reaches.
    #[test]
    fn a_section_wrong_on_a_few_spans_is_refused() {
        let eps = tol().eps();
        let (_, s) = cases().remove(1);
        let spec = built(&s, tol());
        let section = fit_section(&s, tol()).expect("fits");
        let spans = spec.fit.control_counts().1 - DEGREE;
        for at in 0..section.poles.len() {
            let with = |by: f64| {
                let mut section = section.clone();
                section.poles[at].0 += by;
                wall(&s, &section, spans).expect("stands").fit
            };
            // A pole's own weight at its worst place, by trial.
            let weight = sampled(&s, &with(100.0 * eps), (400, 1)) / (100.0 * eps);
            let wrong = with(1.1 * eps / weight);
            let cert = asked(&spec, &wrong);
            assert!(
                matches!(
                    cert,
                    Err(ScrewFitError::Strays { bound, cause: StrayCause::Fit, .. })
                        if (1.05 * eps..2.5 * eps).contains(&bound)
                ),
                "pole {at}: {cert:?}"
            );
        }
    }

    /// **A bound over a span reads all of it**: a bump at the middle of
    /// each part in turn, which is slight on the rest, and a remainder
    /// beside no difference at all.
    #[test]
    fn a_difference_is_bounded_on_every_part_of_a_span() {
        let half = 0.75;
        for part in 0..STRAY_PARTS {
            let at = int(2 * part + 1) / int(STRAY_PARTS) - 1.0;
            // `(1 − ((x/half − at)/2)²)^5`, about the middle.
            let base = [1.0 - at * at / 4.0, at / 2.0 / half, -0.25 / half / half];
            let mut of = vec![1.0];
            for _ in 0..5 {
                let mut next = vec![0.0; of.len() + 2];
                for (i, a) in of.iter().enumerate() {
                    for (j, b) in base.iter().enumerate() {
                        next[i + j] += a * b;
                    }
                }
                of = next;
            }
            let of: Vec<C<Interval>> = of
                .iter()
                .map(|a| (point(*a), zero::<Interval>().0))
                .collect();
            let bound = strays(&[], &of, zero(), half);
            assert!((0.999..1.2).contains(&bound), "part {part}: {bound}");
        }
        let rest = (point(3.0), point(-4.0));
        let bound = strays(&[], &[zero(); TERMS], rest, half);
        let want = 5.0 * half.powi(12);
        assert!(bound >= want && bound < 1.001 * want, "{bound} for {want}");
    }

    /// **What twelve terms leave of a series is charged**, for the turn and
    /// for the section: on a span so wide that it is no rounding.
    #[test]
    fn the_rest_of_a_series_is_charged() {
        // The turn, of six radians a span: `(θ/2)^12/12!`.
        let theta = point(6.0);
        let row: Vec<C<Interval>> = (0..=DEGREE)
            .map(|j| scale(cis(theta * greville(j)), centring(theta)))
            .collect();
        let fit = piece_series(&unit_knots(), DEGREE, &row, point(0.5));
        let factorial = (1..=TERMS).map(int).product::<f64>();
        let phase = cis(theta * point(0.5));
        // `i^k·θ^k/k!`, turned to the middle.
        let of: Vec<C<Interval>> = (0..TERMS)
            .map(|k| {
                let size = (1..=k).map(|i| 6.0 / int(i)).product::<f64>();
                let turned = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][k % 4];
                mul(phase, (point(turned.0 * size), point(turned.1 * size)))
            })
            .collect();
        let without = strays(&fit, &of, zero(), 0.5);
        let rest = 3.0_f64.powi(12) / factorial;
        let bound = turn_strays(theta, centring(theta));
        assert!(
            bound >= without + 0.999 * rest,
            "{bound} for {without} and {rest}"
        );

        // The section: a straight line up the thread's root is a turn of
        // its height, so a climb's tenth on one span is one of 0.63.
        let (_, mut s) = cases().remove(2);
        s.span = (0.0, s.screw.climb);
        let read = enclosed(&s).expect("read");
        let row = section_poles(&read, 1).expect("poles");
        let knots = points(&even_knots(1, 1));
        let fit = piece_series(&knots, DEGREE, &row, point(0.5));
        let mid = read.span.1 * point(0.5);
        let mut power = Interval::one();
        let of: Vec<C<Interval>> = flat_series(&read, mid, TERMS)
            .expect("a line")
            .into_iter()
            .map(|c| {
                let out = scale(c, power);
                power = power * read.span.1;
                out
            })
            .collect();
        let without = strays(&fit, &of, zero(), 0.5);
        let radius = 3.0e-3 - 0.541_265_877e-3;
        let rest = radius * core::f64::consts::PI.powi(12) / factorial;
        let bound = section_strays(&read, &row).expect("read");
        assert!(
            bound >= without + 0.99 * rest,
            "{bound:e} for {without:e} and {rest:e}"
        );
    }

    /// **A net that is off its product up the axis alone** is refused, one
    /// pole and the whole of it.
    #[test]
    fn a_net_at_the_wrong_height_is_refused() {
        let eps = tol().eps();
        let (_, s) = cases().remove(1);
        let spec = built(&s, tol());
        let up = s.screw.frame.axis();
        let (nu, nv) = spec.fit.control_counts();
        for only in [
            Some(0),
            Some((nu / 2) * nv + nv / 2),
            Some(nu * nv - 1),
            None,
        ] {
            let off = spec.fit.map_points_indexed(|k, p| {
                let by = if only.is_none_or(|at| at == k) {
                    1.5 * eps
                } else {
                    0.0
                };
                p + up * by
            });
            let bound = bound_of(asked(&spec, &off));
            assert!(
                (1.5 * eps..2.0 * eps).contains(&bound),
                "{only:?}: {bound:e}"
            );
        }
    }

    /// **The turn is charged at the farthest that the section stands**,
    /// wherever along it that is: at neither end of the coil.
    #[test]
    fn the_turn_is_charged_at_the_farthest_pole() {
        for (name, mut s) in cases() {
            if name == "coil" {
                // The arc's farthest point is where its angle is nought.
                s.span = (-2.0, 1.4);
            }
            let spec = built(&s, tol());
            let cert = asked(&spec, &spec.fit).expect("certifies");
            let net = ScrewNet::read(&s, &spec.fit).expect("a screw's net");
            let far = (0..=200)
                .map(|k| {
                    let (x, y, _) = s.screw.frame.local(s.at(f64::from(k) / 200.0, 0.0));
                    x.hypot(y)
                })
                .fold(0.0, f64::max);
            let unit = turn_strays(net.theta, net.centre);
            assert!(
                cert.turn_sup >= 0.999 * unit * far && cert.turn_sup <= 1.1 * unit * far,
                "{name}: {cert:?}, {far:e} from the axis"
            );
            let first = size(net.section[0]);
            assert!(name != "coil" || far > 1.02 * first, "{far:e}, {first:e}");
        }
    }

    /// **A fit's shape is asked for all that the certificate takes of it**:
    /// its window, the evenness of its knots either way, and one weight.
    #[test]
    fn a_net_of_another_shape_is_refused() {
        let (_, s) = cases().remove(1);
        let spec = built(&s, tol());
        let (u, v) = (spec.fit.knot_values_u(), spec.fit.knot_values_v());
        let (control, ones) = (spec.fit.control(), vec![1.0; spec.fit.control().len()]);
        let with = |u: &Knots<f64>, v: &Knots<f64>, weights: &[f64]| {
            NurbsSurface::new(u.clone(), v.clone(), control.to_vec(), weights.to_vec())
                .expect("stands")
        };
        // One inner knot is off by a part in a thousand million of a span,
        // which moves the wall by far less than ε.
        let slid = |knots: &Knots<f64>| {
            let mut at = knots.values().to_vec();
            at[DEGREE + 2] += 1e-9 * (at[DEGREE + 2] - at[DEGREE + 1]);
            Knots::from(geom_core::spline::KnotVector::clamped(at, DEGREE).expect("knots"))
        };
        assert!(asked(&spec, &with(u, v, &ones)).is_ok());
        assert_eq!(
            asked(&spec, &with(&slid(u), v, &ones)),
            Err(ScrewFitError::Shape)
        );
        assert_eq!(
            asked(&spec, &with(u, &slid(v), &ones)),
            Err(ScrewFitError::Shape)
        );
        let mut heavy = ones.clone();
        heavy[control.len() / 2] = 1.0 + 1e-9;
        assert_eq!(asked(&spec, &with(u, v, &heavy)), Err(ScrewFitError::Shape));

        let mut short = spec.window;
        short.v.1 *= 0.5;
        assert_eq!(
            certify_screw(&spec.description, &spec.fit, short, tol()),
            Err(ScrewFitError::Window)
        );
    }

    /// **Two walls hold one strut only where they take one count of
    /// spans**, whatever their screw.
    #[test]
    fn walls_of_other_counts_of_spans_share_no_strut() {
        let (crest, flank) = (cases().remove(0).1, cases().remove(1).1);
        let read = |s: &SweptByScrew<f64>, spans: usize| {
            let section = fit_section(s, tol()).expect("fits");
            ScrewNet::read(s, &wall(s, &section, spans).expect("stands").fit).expect("a net")
        };
        let one = read(&crest, 40);
        assert!(one.along_strut(&read(&flank, 40), (1.0, 0.0)).is_some());
        assert!(one.along_strut(&read(&flank, 41), (1.0, 0.0)).is_none());
    }

    /// **What a stored net is off its product by is in every measure of
    /// it**: with each pole but the first row's put off by a
    /// micron, out from the axis or any way at random, the flux, the
    /// area, the crossings, the sine at a strut and the one patch that stands
    /// for every span hold what the net itself shows, and hold it only by
    /// that.
    ///
    /// The frame's skew is charged in each beside it. A frame's vectors are
    /// unit and square to rounding by how they are made, so no wall here can
    /// show that term.
    #[test]
    fn a_net_off_its_product_is_still_enclosed() {
        let by = 1.0e-6;
        let mut draw = 0x9e37_79b9_7f4a_7c15_u64;
        let mut sign = || {
            draw ^= draw << 13;
            draw ^= draw >> 7;
            draw ^= draw << 17;
            if draw & 1 == 0 { 1.0 } else { -1.0 }
        };
        for (name, mut s) in cases() {
            s.rise = s.screw.climb.abs() * 0.4;
            let spec = built(&s, tol());
            let clean = ScrewNet::read(&s, &spec.fit).expect("a net");
            let nv = spec.fit.control_counts().1;
            let axis = s.screw.frame.axis();
            for noisy in [false, true] {
                let ways: Vec<Vec3<f64>> = (0..spec.fit.control().len())
                    .map(|_| Vec3::new(sign(), sign(), sign()) / 3.0_f64.sqrt())
                    .collect();
                let fit = spec.fit.map_points_indexed(|k, p| {
                    if k % nv == 0 {
                        return p;
                    }
                    let q = p - s.screw.frame.origin();
                    let out = q - axis * q.dot(axis);
                    let way = if noisy { ways[k] } else { out / long(out) };
                    p + way * by
                });
                let net = ScrewNet::read(&s, &fit).expect("a net");
                assert!((by..1.001 * by).contains(&net.net_sup), "{:e}", net.net_sup);
                let end = fit.knot_values_v().domain().1;
                let (flux, area) = summed(&fit);
                let own = net.measure((0.0, 1.0), (0.0, end), None).expect("measured");
                let bare = clean
                    .measure((0.0, 1.0), (0.0, end), None)
                    .expect("measured");
                for (what, held, bare, sum) in [
                    ("flux", own.flux, bare.flux, flux),
                    ("area", own.area, bare.area, area),
                ] {
                    assert!(
                        holds(held, sum, 1e-12 * area),
                        "{name}, {what}: {held:?}, {sum:e}"
                    );
                    assert!(
                        noisy || !holds(bare, sum, 1e-12 * area),
                        "{name}, {what}: {sum:e} shows nothing in {bare:?}"
                    );
                }
                // How far from the axis a point stands, read at its column.
                let mut bare_holds = true;
                for i in 0..=40 {
                    for j in 0..=40 {
                        let u = f64::from(i) / 40.0;
                        let (x, y, _) = s.screw.frame.local(fit.eval(u, f64::from(j) / 40.0 * end));
                        let r = x.hypot(y);
                        let (off, _) = net.off_radius(u, r);
                        assert!(off <= 1e-13, "{name}, at {u}: {r:e} is off by {off:e}");
                        bare_holds &= clean.off_radius(u, r).0 <= 1e-13;
                    }
                }
                assert!(
                    noisy || !bare_holds,
                    "{name}: no distance is off the clean net's"
                );
                let row = net.along_row(axis.map(Interval::from_f64)).expect("a row");
                let bare = clean
                    .along_row(axis.map(Interval::from_f64))
                    .expect("a row");
                let mut seen = false;
                for i in 0..=40 {
                    for j in 0..=40 {
                        let jet = fit.ders(f64::from(i) / 40.0, f64::from(j) / 40.0 * end);
                        let turned = jet.du.cross(jet.dv).cross(axis).dot(jet.du) * net.spans().1;
                        assert!(
                            holds(row, turned, 1e-12 * turned.abs()),
                            "{name}: {turned:e}"
                        );
                        seen |= !holds(bare, turned, 1e-12 * turned.abs());
                    }
                }
                // Moved as one, the poles hardly turn the wall.
                assert!(seen || !noisy, "{name}: no row leaves {bare:?}");
                let (told, bare) = (net.span().expect("a patch"), clean.span().expect("a patch"));
                let mut left = false;
                for i in 0..net.spans().0 {
                    let back = geom_core::interval::middle_of(net.theta) * i as f64;
                    let up = geom_core::interval::middle_of(net.climb()) * i as f64;
                    for (u, t) in [(0.0, 0.0), (0.3, 0.5), (0.5, 1.0), (1.0, 0.7)] {
                        let q =
                            fit.eval(u, (i as f64 + t) * net.spans().1) - s.screw.frame.origin();
                        let (x, y) = (q.dot(s.screw.frame.u_ref()), q.dot(s.screw.frame.v_ref()));
                        let (sin, cos) = back.sin_cos();
                        let turned = [x * cos + y * sin, y * cos - x * sin, q.dot(axis) - up];
                        let within = |patch: &NurbsSurface<Interval>| {
                            let at = patch
                                .eval(Interval::from_f64(u), Interval::from_f64(t * net.spans().1));
                            [at.x, at.y, at.z]
                                .into_iter()
                                .zip(turned)
                                .all(|(held, at)| holds(held, at, 1e-13))
                        };
                        assert!(
                            within(&told),
                            "{name}: span {i} at {u}, {t} leaves its patch"
                        );
                        left |= !within(&bare);
                    }
                }
                assert!(left, "{name}: no span leaves the clean patch");
            }
        }
    }

    /// The flux about the origin and the area of a net over its chart, by
    /// Gauss' rule on each span cut in four.
    fn summed(fit: &NurbsSurface<f64>) -> (f64, f64) {
        let (a, b) = (0.861_136_311_594_052_6, 0.339_981_043_584_856_3);
        let (wa, wb) = (0.347_854_845_137_453_85, 0.652_145_154_862_546_2);
        let rule = [(-a, wa), (-b, wb), (b, wb), (a, wa)];
        let cuts = |knots: &Knots<f64>| -> Vec<(f64, f64)> {
            let mut at = knots.values().to_vec();
            at.dedup();
            at.windows(2)
                .flat_map(|w| {
                    let step = (w[1] - w[0]) / 4.0;
                    (0..4).map(move |k| (w[0] + step * f64::from(k), step))
                })
                .collect()
        };
        let (cu, cv) = (cuts(fit.knot_values_u()), cuts(fit.knot_values_v()));
        let (mut flux, mut area) = (0.0, 0.0);
        for (x, dx) in &cu {
            for (y, dy) in &cv {
                for (s, ws) in rule {
                    for (t, wt) in rule {
                        let jet = fit.ders(x + 0.5 * dx * (1.0 + s), y + 0.5 * dy * (1.0 + t));
                        let n = jet.du.cross(jet.dv);
                        let w = ws * wt * 0.25 * dx * dy;
                        flux += w * (jet.point - Point3::origin()).dot(n);
                        area += w * long(n);
                    }
                }
            }
        }
        (flux, area)
    }

    /// **The sine at a strut is the nets' own at its most**: two halves of
    /// one wall, whose normals are one, each put off its product by up to a
    /// tenth of a micron beside the strut and on it.
    #[test]
    fn a_struts_sine_holds_what_the_nets_are_off() {
        let by = 1.0e-7;
        for (name, s) in cases() {
            let ((a, b), mid) = (s.span, 0.5 * (s.span.0 + s.span.1));
            let s = SweptByScrew {
                rise: s.screw.climb.abs() * 0.3,
                ..s
            };
            let far = fit_section(&s, tol()).expect("fits").reach();
            let spans = turn_spans(&s.screw, s.rise, far, tol()).expect("turns");
            let half = |span| {
                let s = SweptByScrew { span, ..s.clone() };
                let section = fit_section(&s, tol()).expect("fits");
                let fit = wall(&s, &section, spans).expect("stands").fit;
                (s, fit)
            };
            let ((left, one), (right, two)) = (half((a, mid)), half((mid, b)));
            let (nu, nv) = one.control_counts();
            // The column beside the strut on the left, and the strut's own on
            // the right, each along the normal but for its first pole.
            let n = |fit: &NurbsSurface<f64>, u: f64, v: f64| {
                let jet = fit.ders(u, v);
                let n = jet.du.cross(jet.dv);
                n / long(n)
            };
            let end = one.knot_values_v().domain().1;
            let lean = |fit: &NurbsSurface<f64>, column: usize, u: f64, wave: bool| {
                fit.map_points_indexed(|k, p| {
                    let j = k % nv;
                    if k / nv != column || j == 0 {
                        return p;
                    }
                    let to = if wave && j % 2 == 0 { -by } else { by };
                    p + n(fit, u, end * int(j) / int(nv - 1)) * to
                })
            };
            for (one, two) in [
                (lean(&one, nu - 2, 1.0, false), two.clone()),
                (one.clone(), lean(&two, 1, 0.0, false)),
                (lean(&one, nu - 1, 1.0, true), two.clone()),
                (one.clone(), lean(&two, 0, 0.0, true)),
            ] {
                let read = |s, fit| ScrewNet::read(s, fit).expect("a net");
                let strut = read(&left, &one)
                    .along_strut(&read(&right, &two), (1.0, 0.0))
                    .expect("one screw");
                let most = (0..=200)
                    .map(|j| {
                        let v = f64::from(j) / 200.0 * end;
                        long(n(&one, 1.0, v).cross(n(&two, 0.0, v)))
                    })
                    .fold(0.0, f64::max);
                assert!(
                    most > 1e-6 && strut.sine_sup >= most,
                    "{name}: {most:e} in {:e}",
                    strut.sine_sup
                );
            }
        }
    }

    /// **A refusal names its own cause, and each its own way out**: a wall
    /// too long, a section too tall, a climb stated in a range, and a place
    /// too far from the origin.
    #[test]
    fn a_refused_fit_says_what_to_change() {
        use geom_core::scalar_map::Included as _;
        let (_, s) = cases().remove(1);
        let long = turn_spans(&s.screw, s.screw.climb * 700.0, 3.0e-3, tol());
        let tall = fit_section(
            &SweptByScrew {
                span: (0.0, s.screw.climb * 1.0e4),
                ..s.clone()
            },
            tol(),
        );
        let (Err(long), Err(tall)) = (long, tall) else {
            panic!("served");
        };
        assert!(matches!(
            long,
            ScrewFitError::TooManySpans {
                way: ScrewWay::Turn,
                ..
            }
        ));
        assert!(matches!(
            tall,
            ScrewFitError::TooManySpans {
                way: ScrewWay::Section,
                ..
            }
        ));

        let spec = built(&s, tol());
        let at = |x: f64| Interval::from_f64(x);
        let frame = &s.screw.frame;
        let vec = |v: Vec3<f64>| v.map(at);
        let climb = s.screw.climb;
        let ranged = SweptByScrew {
            screw: Screw {
                frame: Frame::new(
                    frame.origin().map(at),
                    vec(frame.axis()),
                    vec(frame.u_ref()),
                ),
                climb: Interval::from_bounds(climb * (1.0 - 1e-4), climb * (1.0 + 1e-4)),
            },
            curve: s.curve.included(),
            span: (at(s.span.0), at(s.span.1)),
            rise: at(s.rise),
        };
        let wide = certify_screw(
            &SurfaceDescription::Screw(ranged),
            &spec.fit.included(),
            spec.window,
            tol(),
        )
        .expect_err("a wide climb");

        // Numbers this far out are spaced wider than ε.
        let away = Frame::new(
            Point3::new(1.0e18 * tol().eps(), 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let start = away.at_local((3.0e-3, 0.0, 0.0));
        let distant = SweptByScrew {
            screw: Screw { frame: away, climb },
            curve: Curve3::line(start, UnitVec3::along(Vec3::new(1.0, 0.0, 0.0))),
            span: (0.0, 1.0e-3),
            rise: s.rise,
        };
        let spec = built(&distant, tol());
        let place = asked(&spec, &spec.fit).expect_err("too far out");
        assert!(
            matches!(
                wide,
                ScrewFitError::Strays {
                    cause: StrayCause::Width,
                    ..
                }
            ),
            "{wide:?}"
        );
        assert!(
            matches!(
                place,
                ScrewFitError::Strays {
                    cause: StrayCause::Place,
                    ..
                }
            ),
            "{place:?}"
        );
        let mut ways: Vec<&str> = [long, tall, wide, place]
            .iter()
            .map(|e| e.recourse())
            .collect();
        ways.sort_unstable();
        ways.dedup();
        assert_eq!(ways.len(), 4);
    }
}
