//! **Where a screw's wall meets a cone about its axis**, from its flat
//! section: the curve, its fit, and what the fit is off by.
//!
//! A cone about the axis has one radius `r + k·h` at each height `h`, and a
//! point of the wall keeps its distance `ρ(u)` from the axis at every height.
//! So the two meet in a graph over the section,
//!
//! ```text
//! h(u) = (ρ(u) − r)/k,
//! ```
//!
//! once for each `u`, and nothing is searched for. Carried there, a point of
//! the moved curve `(w, z)` stands at
//!
//! ```text
//! ( w(u)·e^{iω(h(u) − z(u))},  h(u) ).
//! ```
//!
//! Across the axis that is a flat section too ([`flat_series`](super)), of the
//! same curve with its heights sheared by the cone. So it is fitted and bounded
//! as the section is, by the one map from Taylor coefficients to poles and the
//! one comparison of them: nothing here is a second way to do either.
//!
//! Where the moved curve is a line in a plane with the axis, `ρ` is linear, so
//! `h` is, and the curve is a conical spiral whose image on the wall's chart is
//! a straight line. Any other curve has a smooth `h`, and its image is a spline
//! on the curve's own knots. Which of the two a wall takes is read off the
//! bound of the straight one, and not off the curve's kind.
//!
//! # The certificate
//!
//! It is read off the stored curve and the stored image, and takes nothing from
//! how they were made. With `P(u)` the exact point above and `S` the screw's
//! surface,
//!
//! - the curve is off `P` by the strays of its coordinates, as the section's
//!   are bounded, and `P` is on the cone and on `S`;
//! - the image names the chart's point `(u, v)` within the strays of its two
//!   coordinates, each times the most that the wall runs for a unit of it;
//! - the stored wall is off `S` by its own certificate.
//!
//! So the curve is off the cone by the first, and off the stored wall at its
//! image by the three.
//!
//! # The distance from the axis
//!
//! `ρ² = |w|²` is a polynomial's series or an arc's, and `ρ` its root,
//! term by term: `2ρ₀·ρ_k = (ρ²)_k − Σ ρ_j·ρ_{k−j}`. It divides by `ρ₀`, so a
//! section that comes to the axis has no bound, and is refused.

use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::spline::SplineError;
use geom_core::{
    CertifiedBounds, Interval, KERNEL_DEFECT_ENDING, Point2, Real, SpanLocate, Tol, Vec3,
    bracket_mid,
};

use super::measure::{at, conjugate, derived, times};
use super::{
    C, DEGREE, FIT_SHARE, LEAST_PER_TURN, ScrewFitError, ScrewNet, ScrewWay, add, clamped_knots,
    curve_series, enclosed, full_turn, int, max_size, piece_series, point, points, poles_of, risen,
    spans_within, spline_pieces, stand_even, strays_of, turned_series, up, up_mul, zero,
};
use crate::surfaces::screw::SweptByScrew;
use crate::{NurbsCurve2, NurbsCurve3};

/// Into how many equal parts a span of the section is cut to read a wall
/// against a cone: as many as keep the sine close, whatever the other readers
/// take.
// work-bound: unspendable — every part is always read; the number is how close the bounds stand
const PARTS: u32 = 16;

/// **A nappe of a cone about a screw's axis**, as the screw sees it: its
/// signed radius at the plane of the screw's frame, and what the radius gains
/// for each metre along the axis. The nappe is where the radius is positive, so
/// the other nappe of one cone has both numbers' signs turned.
#[derive(Clone, Copy, Debug)]
pub struct CoaxialCone<T> {
    /// The signed radius at the frame's plane, in metres.
    pub radius: T,
    /// What the radius gains for a metre of height.
    pub slope: T,
}

impl<T: CertifiedBounds> CoaxialCone<T> {
    /// The cone as enclosures.
    fn enclosed(&self) -> CoaxialCone<Interval> {
        CoaxialCone {
            radius: Interval::from_certified(self.radius),
            slope: Interval::from_certified(self.slope),
        }
    }
}

/// Why a spiral was not fitted, or its fit not certified.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpiralUnfit {
    /// A number of it is not finite. A section that comes to the axis is one
    /// such, whose distance from it has no series there.
    NotFinite,
    /// It would need more spans than a fit has.
    TooManySpans,
    /// The certified distance is above ε.
    Strays {
        /// The certified bound, in metres.
        bound: f64,
        /// The bound that it had to keep, in metres.
        tolerance: f64,
    },
    /// The curve or its image is not on the knots that a spiral's fit has, or
    /// its run is none of the chart's.
    Shape,
}

impl core::fmt::Display for SpiralUnfit {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotFinite => f.write_str(
                "the curve that a screw's wall meets a cone in holds a number that is not finite",
            ),
            Self::TooManySpans => f.write_str(
                "the curve that a screw's wall meets a cone in needs too many spans to be fitted",
            ),
            Self::Strays { bound, tolerance } => write!(
                f,
                "the curve that a screw's wall meets a cone in is certified only to {bound:e} m, \
                 and the tolerance is {tolerance:e} m"
            ),
            Self::Shape => f.write_str("a curve read as where a screw's wall meets a cone is none"),
        }
    }
}

impl SpiralUnfit {
    /// What to do about it.
    #[must_use]
    pub const fn recourse(&self) -> &'static str {
        match self {
            Self::NotFinite => "Recourse: keep the thread's section clear of its axis",
            Self::TooManySpans => "Recourse: a wider cone, or a coarser tolerance",
            Self::Strays { .. } => "Recourse: a coarser tolerance",
            Self::Shape => KERNEL_DEFECT_ENDING,
        }
    }
}

impl core::error::Error for SpiralUnfit {}

impl From<ScrewFitError> for SpiralUnfit {
    /// The refusals of the steps that a spiral's fit shares with a wall's.
    fn from(e: ScrewFitError) -> Self {
        match e {
            ScrewFitError::NotFinite => Self::NotFinite,
            ScrewFitError::TooManySpans { .. } => Self::TooManySpans,
            ScrewFitError::Strays {
                bound, tolerance, ..
            } => Self::Strays { bound, tolerance },
            ScrewFitError::CurveKind { .. }
            | ScrewFitError::Shape
            | ScrewFitError::Window
            | ScrewFitError::NotAScrew
            | ScrewFitError::Structure => Self::Shape,
        }
    }
}

impl From<SplineError> for SpiralUnfit {
    /// A net that does not stand, which a number that is not finite makes.
    fn from(_: SplineError) -> Self {
        Self::NotFinite
    }
}

/// **The curve that a screw's wall meets a coaxial cone in, fitted**
/// ([`fit_spiral`]).
#[derive(Clone, Debug)]
pub struct Spiral<T: Real> {
    /// The run of the wall's chart that it is over.
    pub run: (f64, f64),
    /// The curve, over `[0, 1]`.
    pub curve: NurbsCurve3<T>,
    /// Its image on the wall's chart at the curve's own parameter: `u` runs
    /// evenly over the run and `v` is a graph over it. A straight line where
    /// the image is one.
    pub image: NurbsCurve2<T>,
}

/// What a spiral is proved to be ([`ScrewNet::certify_spiral`]), in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpiralCertificate {
    /// Above how far the curve is from the exact one, at the same parameter.
    /// The exact one is on the cone.
    pub curve_sup: f64,
    /// Above how far the chart's point that the image names is from the one
    /// that the exact curve stands at, along the wall.
    pub image_sup: f64,
    /// Above how far the curve is from the stored wall at its image.
    pub wall_sup: f64,
}

/// How a screw's wall crosses a cone about its axis, over a run of its section
/// ([`ScrewNet::on_cone`]).
#[derive(Clone, Copy, Debug)]
pub struct ConeCrossing {
    /// Below the sine that the wall crosses the cone at, anywhere on the run.
    pub across: f64,
    /// Above how far round the axis the curve goes, in radians, from where it
    /// is least to where it is most.
    pub round: f64,
}

/// How far a wall's flat section goes ([`ScrewNet::section_travel`]), each from
/// where it is least to where it is most, and above it.
#[derive(Clone, Copy, Debug)]
pub struct SectionTravel {
    /// Round the axis, in radians.
    pub round: f64,
    /// Away from the axis, in metres.
    pub out: f64,
}

/// The Taylor coefficients of `√a` from those of `a`, a positive function.
fn root_series<T: Real>(a: &[T]) -> Vec<T> {
    let mut out: Vec<T> = Vec::with_capacity(a.len());
    for (k, &of) in a.iter().enumerate() {
        if k == 0 {
            out.push(of.sqrt());
            continue;
        }
        let known = (1..k).fold(T::zero(), |sum, j| sum + out[j] * out[k - j]);
        out.push((of - known) / (out[0] * T::integer(2)));
    }
    out
}

/// The Taylor coefficients about `t` of the curve that the wall of `s` meets
/// `cone` in: across the axis, and its height (module docs).
#[allow(clippy::type_complexity)]
fn spiral_series<T: Real>(
    s: &SweptByScrew<T>,
    cone: &CoaxialCone<T>,
    t: T,
    n: usize,
) -> Result<(Vec<C<T>>, Vec<T>), ScrewFitError> {
    let (w, z) = curve_series(s, t, n)?;
    let square: Vec<T> = (0..n)
        .map(|k| {
            (0..=k).fold(T::zero(), |sum, j| {
                sum + w[j].0 * w[k - j].0 + w[j].1 * w[k - j].1
            })
        })
        .collect();
    let mut height = root_series(&square);
    height[0] = height[0] - cone.radius;
    for h in &mut height {
        *h = *h / cone.slope;
    }
    let lift: Vec<T> = height.iter().zip(&z).map(|(h, z)| *h - *z).collect();
    Ok((turned_series(&w, &lift, s.screw.rate()), height))
}

/// Real coefficients as a complex row's.
fn real<T: Real>(row: Vec<T>) -> Vec<C<T>> {
    row.into_iter().map(|x| (x, T::zero())).collect()
}

/// The stretch of the curve's parameter that the run `(u0, u1)` of the chart
/// is, where it is one of the chart's.
fn stretch_of<T: Real>(
    s: &SweptByScrew<T>,
    run: (f64, f64),
    held: impl Fn(f64) -> T,
) -> Result<(T, T), SpiralUnfit> {
    if !(0.0 <= run.0 && run.0 < run.1 && run.1 <= 1.0) {
        return Err(SpiralUnfit::Shape);
    }
    let (a, b) = s.span;
    Ok((a + (b - a) * held(run.0), a + (b - a) * held(run.1)))
}

/// **The curve that the wall of `s` meets `cone` in over the run `run` of its
/// chart, fitted** to half of the fit's share of ε (module docs). `net` is the
/// wall's own.
///
/// An end of the run where the curve leaves the wall through one of its two end
/// rows, `rows`, high for `true`, is set where the exact curve reaches that
/// row: the run was read off the stored section, which is off the curve's own by
/// the fit, and a height off by that is many times as far along a thread. The
/// curve and its image then end on the row exactly, and the certificate charges
/// the rounding.
///
/// # Errors
///
/// [`SpiralUnfit`]. What was built is proved by [`ScrewNet::certify_spiral`].
pub fn fit_spiral<T: CertifiedBounds>(
    (s, net): (&SweptByScrew<T>, &ScrewNet),
    cone: &CoaxialCone<T>,
    (run, rows): ((f64, f64), [Option<bool>; 2]),
    tol: Tol,
) -> Result<Spiral<T>, SpiralUnfit> {
    let target = tol.eps() * FIT_SHARE / 2.0;
    let (read, on) = (enclosed(s)?, cone.enclosed());
    let ends = [(run.0, rows[0]), (run.1, rows[1])].map(|(u, row)| match row {
        Some(top) => on_row((&read, &on), u, top, tol),
        None => Ok(u),
    });
    let run = (ends[0]?, ends[1]?);
    let over = stretch_of(&read, run, point)?;
    let across = |t, n| spiral_series(&read, &on, t, n).map(|(w, _)| w);
    let height = |t, n| spiral_series(&read, &on, t, n).map(|(_, h)| real(h));
    // How far it turns, as a wall's section is asked.
    let own = match &read.curve {
        crate::Curve3::Circle(_) => certified_hi((over.1 - over.0).abs()),
        _ => 0.0,
    };
    let lifts = (0..=8)
        .map(|k| {
            let t = over.0 + (over.1 - over.0) * Interval::integer(k) / Interval::integer(8);
            let z = read.screw.frame.height(read.curve.eval(t));
            Ok(height(t, 1)?[0].0 - z)
        })
        .collect::<Result<Vec<Interval>, ScrewFitError>>()?;
    let turned: f64 = (lifts.windows(2))
        .map(|w| certified_hi(((w[1] - w[0]) * read.screw.rate()).abs()))
        .sum();
    if !turned.is_finite() {
        return Err(SpiralUnfit::NotFinite);
    }
    let least = ((own + turned) / full_turn() * LEAST_PER_TURN).max(int(DEGREE));
    let middles = |mut row: Vec<C<Interval>>| {
        let mid = |x: Interval| point(x.middle().unwrap_or(f64::NAN));
        for p in &mut row {
            *p = (mid(p.0), mid(p.1));
        }
        row
    };
    let spans = spans_within(ScrewWay::Section, least, target, |n| {
        let wide = middles(poles_of(&across, over, n)?);
        let high = middles(poles_of(&height, over, n)?);
        let most = max_bound(
            strays_of(&across, over, n, spline_pieces(&wide))?,
            strays_of(&height, over, n, spline_pieces(&high))?,
        );
        if most.is_finite() {
            Ok(most)
        } else {
            Err(ScrewFitError::NotFinite)
        }
    })?;
    // from_f64: owed(a-screw-walls-certified-bounds-enter-as-t) — where the run
    // ends, a choice that the certificate charges
    let held = |x: f64| T::from_f64(x);
    let own = stretch_of(s, run, held)?;
    let wide = poles_of(
        |t, n| spiral_series(s, cone, t, n).map(|(w, _)| w),
        own,
        spans,
    )?;
    let high = poles_of(
        |t, n| spiral_series(s, cone, t, n).map(|(_, h)| real(h)),
        own,
        spans,
    )?;
    let mut high: Vec<T> = high.into_iter().map(|h| h.0).collect();
    let last = high.len() - 1;
    for (row, at, beside) in [(rows[0], 0, 1), (rows[1], last, last - 1)] {
        let Some(top) = row else { continue };
        let to = if top { s.rise } else { T::zero() };
        // The pole that the curve leaves towards comes along, and its slope
        // stays.
        high[beside] = high[beside] + (to - high[at]);
        high[at] = to;
    }
    let control = (wide.iter().zip(&high))
        .map(|(w, h)| s.screw.frame.at_local((w.0, w.1, *h)))
        .collect();
    let ones = |n: usize| vec![T::one(); n];
    let curve = NurbsCurve3::new(
        clamped_knots(DEGREE, (spans, spans))?,
        control,
        ones(last + 1),
    )?;

    // The image. A height on a row is the chart's end there, and not a
    // quotient that rounds to it.
    let end = held(net.chart_end());
    let on_chart = |k: usize| {
        let row = if k == 0 {
            rows[0]
        } else if k == last {
            rows[1]
        } else {
            None
        };
        match row {
            Some(true) => end,
            Some(false) => T::zero(),
            None => high[k] / s.rise * end,
        }
    };
    let (from, to) = (held(run.0), held(run.1));
    let straight = NurbsCurve2::new(
        clamped_knots(1, (1, 1))?,
        vec![
            Point2::new(from, on_chart(0)),
            Point2::new(to, on_chart(last)),
        ],
        ones(2),
    )?;
    let strays = net.image_strays(&on, run, &straight)?;
    let image = if strays <= target {
        straight
    } else {
        let poles = (0..=last)
            .map(|k| {
                let u = match k {
                    0 => from,
                    k if k == last => to,
                    k => from + (to - from) * T::share(risen(spans, k)),
                };
                Point2::new(u, on_chart(k))
            })
            .collect();
        NurbsCurve2::new(
            clamped_knots(DEGREE, (spans, spans))?,
            poles,
            ones(last + 1),
        )?
    };
    Ok(Spiral { run, curve, image })
}

/// How many times the end of a run is put nearer its row: each squares what is
/// left, which starts within the tolerance.
// work-bound: unspendable — each is taken, and the certificate charges what is left
const STEPS_TO_A_ROW: usize = 6;

/// Where beside `u` of the chart the exact curve is at the height of an end row
/// of the wall, the high one for `top`.
///
/// # Errors
///
/// [`SpiralUnfit::Strays`] where that is more than ε along the section from `u`.
fn on_row(
    (s, cone): (&SweptByScrew<Interval>, &CoaxialCone<Interval>),
    u: f64,
    top: bool,
    tol: Tol,
) -> Result<f64, SpiralUnfit> {
    let (a, b) = s.span;
    let to = if top { s.rise } else { Interval::zero() };
    let mut at = u;
    for _ in 0..STEPS_TO_A_ROW {
        let (_, h) = spiral_series(s, cone, a + (b - a) * point(at), 2)?;
        let by = ((h[0] - to) / (h[1] * (b - a))).middle();
        at = (at - by.ok_or(SpiralUnfit::NotFinite)?).clamp(0.0, 1.0);
    }
    let (w, z) = curve_series(s, a + (b - a) * point(u), 2)?;
    let speed = (w[1].0.powi(2) + w[1].1.powi(2) + z[1].powi(2)).sqrt() * (b - a).abs();
    let bound = certified_hi((point(at) - point(u)).abs() * speed);
    if bound <= tol.eps() {
        Ok(at)
    } else if bound.is_finite() {
        Err(SpiralUnfit::Strays {
            bound,
            tolerance: tol.eps(),
        })
    } else {
        Err(SpiralUnfit::NotFinite)
    }
}

/// A coordinate of a stored pole as an enclosure, one with no end standing as
/// a number that no bound is finite over.
fn read<T: SpanLocate>(x: T) -> Interval {
    x.structure_ends()
        .map_or_else(|| point(f64::NAN), Interval::from)
}

impl ScrewNet {
    /// **How far `image` names the wall's points from where the exact curve on
    /// `cone` stands over `run`**, in metres along the wall.
    fn image_strays<T: SpanLocate>(
        &self,
        cone: &CoaxialCone<Interval>,
        run: (f64, f64),
        image: &NurbsCurve2<T>,
    ) -> Result<f64, SpiralUnfit> {
        let poles: Vec<C<Interval>> = (image.control().iter())
            .map(|p| (read(p.x), read(p.y)))
            .collect();
        let knots = image.knot_values();
        // A straight image is compared over as many pieces as a section has at
        // the least.
        let straight = knots.degree() == 1
            && poles.len() == 2
            && (knots.values().iter().map(|k| k.point_value())).eq([0.0, 0.0, 1.0, 1.0].map(Some));
        let spans = if straight {
            image_pieces(run)
        } else {
            poles.len().saturating_sub(DEGREE)
        };
        let even = knots.degree() == DEGREE && spans > 0 && stand_even(knots, spans, spans);
        if !(straight || even) || image.constant_weight().is_none() {
            return Err(SpiralUnfit::Shape);
        }
        let row = |of: fn(&C<Interval>) -> Interval| real(poles.iter().map(of).collect());
        let strays =
            |series: &dyn Fn(Interval, usize) -> Result<Vec<C<Interval>>, ScrewFitError>,
             over: (Interval, Interval),
             row: &[C<Interval>]| {
                if straight {
                    let step = super::sub(row[1], row[0]);
                    strays_of(series, over, spans, |_, mid| {
                        vec![add(row[0], super::scale(step, mid)), step]
                    })
                } else {
                    strays_of(series, over, spans, spline_pieces(row))
                }
            };
        // `u` runs evenly over the run.
        let even = |t: Interval, n: usize| {
            let mut c = vec![zero(); n];
            c[0].0 = t;
            if n > 1 {
                c[1].0 = Interval::one();
            }
            Ok(c)
        };
        let aside = strays(&even, (point(run.0), point(run.1)), &row(|p| p.0))?;
        // `v` is the height, in the chart's share of the rise.
        let scale_by = point(self.chart_end()) / self.of.rise;
        let share = |t: Interval, n: usize| {
            let (_, h) = spiral_series(&self.of, cone, t, n)?;
            Ok(real(h.into_iter().map(|h| h * scale_by).collect()))
        };
        let over = stretch_of(&self.of, run, point)?;
        let along = strays(&share, over, &row(|p| p.1))?;
        let most = self.stretch().ok_or(SpiralUnfit::NotFinite)?.sup;
        let off = up(up_mul(aside, most.0), up_mul(along, most.1));
        off.is_finite().then_some(off).ok_or(SpiralUnfit::NotFinite)
    }

    /// **What `spiral` is off the cone and the stored wall by**, over its run of
    /// the chart (module docs, "The certificate"), however it was made.
    ///
    /// # Errors
    ///
    /// [`SpiralUnfit::Strays`] where either is above ε,
    /// [`SpiralUnfit::Shape`] for a curve or an image on other knots, and
    /// [`SpiralUnfit::NotFinite`].
    pub fn certify_spiral<T: CertifiedBounds>(
        &self,
        cone: &CoaxialCone<T>,
        spiral: &Spiral<T>,
        tol: Tol,
    ) -> Result<SpiralCertificate, SpiralUnfit> {
        let (cone, run) = (cone.enclosed(), spiral.run);
        let over = stretch_of(&self.of, run, point)?;
        let (knots, control) = (spiral.curve.knot_values(), spiral.curve.control());
        let spans = control.len().saturating_sub(DEGREE);
        if knots.degree() != DEGREE
            || spans == 0
            || !stand_even(knots, spans, spans)
            || spiral.curve.constant_weight().is_none()
        {
            return Err(SpiralUnfit::Shape);
        }
        let frame = &self.of.screw.frame;
        let (wide, high): (Vec<C<Interval>>, Vec<Interval>) = (control.iter())
            .map(|p| {
                let (x, y, z) = frame.local(p.map(read));
                ((x, y), z)
            })
            .unzip();
        let high = real(high);
        let across = |t, n| spiral_series(&self.of, &cone, t, n).map(|(w, _)| w);
        let height = |t, n| spiral_series(&self.of, &cone, t, n).map(|(_, h)| real(h));
        let wide_off = strays_of(across, over, spans, spline_pieces(&wide))?;
        let high_off = strays_of(height, over, spans, spline_pieces(&high))?;
        // Read in the frame's coordinates, as a wall's strays are.
        let far = up(up(max_size(&wide), wide_off), up(max_size(&high), high_off));
        let told = up(up(wide_off, high_off), up_mul(self.skew, far));
        let curve_sup = up_mul(told, up(1.0, self.skew));
        let image_sup = self.image_strays(&cone, run, &spiral.image)?;
        let wall = self.strays()?.hull_sup;
        let wall_sup = up(up(curve_sup, image_sup), wall);
        if !wall_sup.is_finite() {
            return Err(SpiralUnfit::NotFinite);
        }
        if wall_sup > tol.eps() {
            return Err(SpiralUnfit::Strays {
                bound: wall_sup,
                tolerance: tol.eps(),
            });
        }
        Ok(SpiralCertificate {
            curve_sup,
            image_sup,
            wall_sup,
        })
    }

    /// **How the stored wall crosses `cone` over the run `run` of its
    /// section**, and how far round the axis the curve that they share goes.
    /// `lean` is above the sine between the two axes. `None` where a number
    /// that it needs is not finite, or the section comes to the axis.
    ///
    /// Read in the directions away from the axis at the point, round it and
    /// along it, in which the cone's normal is `(1, 0, −k)` everywhere, and
    /// with `q` the section,
    ///
    /// ```text
    /// S_u = ( Re(q̄q'), Im(q̄q'), 0 )/ρ,     S_h = ( 0, ωρ, 1 ),
    /// ```
    ///
    /// each grown as [`ScrewNet::stretch`]'s are. The products are formed as
    /// polynomials of the span first: a section turns much faster than it goes
    /// outward, and the enclosures of `q` and `q'` multiplied would lose the
    /// second in the first.
    #[must_use]
    pub fn on_cone(
        &self,
        cone: &CoaxialCone<f64>,
        run: (f64, f64),
        lean: f64,
    ) -> Option<ConeCrossing> {
        let k = point(cone.slope);
        let long = (Interval::one() + k.powi(2)).sqrt();
        let lean = up(lean, self.skew);
        let tilt = Interval::from_bounds(-lean, lean);
        let normal = Vec3::new(
            Interval::one() / long + tilt,
            tilt,
            Interval::zero() - k / long + tilt,
        );
        let turn = self.turn();
        let rate = self.of.screw.rate();
        let mut across = f64::INFINITY;
        let mut round = Travel::default();
        self.along_run(run, |part| {
            let (rho, moved) = (part.from_axis, part.moved);
            let s_u = self.along_section(&turn, moved);
            let s_s = self.along_screw(&turn, (rho, Interval::zero()));
            let n = s_u.cross(s_s);
            across = min_bound(
                across,
                certified_lo(n.cross(normal).norm() / (n.norm() * normal.norm())),
            );
            // The section's own turn, and the screw's over the height gained.
            let gained = rate * (part.ends.1 - part.ends.0) / k;
            let fast = moved.1 / rho + rate * moved.0 / k;
            round.go(fast * part.width, part.turned + gained);
        })?;
        let round = round.length();
        (across.is_finite() && round.is_finite()).then_some(ConeCrossing { across, round })
    }

    /// How far the flat section goes round the axis and away from it. `None`
    /// where a number that it needs is not finite, or the section comes to the
    /// axis.
    #[must_use]
    pub fn section_travel(&self) -> Option<SectionTravel> {
        let (mut round, mut out) = (Travel::default(), Travel::default());
        self.along_run((0.0, 1.0), |part| {
            let (away, about) = part.moved;
            round.go(about / part.from_axis * part.width, part.turned);
            out.go(away * part.width, part.ends.1 - part.ends.0);
        })?;
        let (round, out) = (round.length(), out.length());
        (round.is_finite() && out.is_finite()).then_some(SectionTravel { round, out })
    }

    /// The flat section over `run`, in short parts in order. `None` for no run
    /// of the chart, or where the section is not shown to keep off the axis.
    fn along_run(&self, (from, to): (f64, f64), mut each: impl FnMut(RunPart)) -> Option<()> {
        if !(0.0 <= from && from < to && to <= 1.0) {
            return None;
        }
        let knots = self.knots();
        let held = points(&knots);
        for k in DEGREE..knots.len() - DEGREE - 1 {
            let (a, b) = (knots[k].max(from), knots[k + 1].min(to));
            if a >= b {
                continue;
            }
            let mid = point(bracket_mid((knots[k], knots[k + 1])));
            let q = piece_series(&held, k, &self.section[k - DEGREE..=k], mid);
            let back = conjugate(&q);
            let (square, moved) = (times(&back, &q), times(&back, &derived(&q)));
            let width = (point(b) - point(a)) / Interval::integer(PARTS);
            for i in 0..PARTS {
                let part = Interval::from_bounds(f64::from(i), f64::from(i + 1));
                let x = point(a) - mid + width * part;
                let rho = at(&square, x).0.max(Interval::zero()).sqrt();
                if certified_lo(rho).partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
                    return None;
                }
                let m = at(&moved, x);
                let end = |k: u32| at(&q, point(a) - mid + width * Interval::integer(k));
                let (p, r) = (end(i), end(i + 1));
                let long = |q: C<Interval>| (q.0.powi(2) + q.1.powi(2)).sqrt();
                each(RunPart {
                    from_axis: rho,
                    moved: (m.0 / rho, m.1 / rho),
                    width,
                    ends: (long(p), long(r)),
                    // atan2: turn — the angle between two directions, atan2(cross, dot)
                    turned: Real::atan2(p.0 * r.1 - p.1 * r.0, p.0 * r.0 + p.1 * r.1),
                });
            }
        }
        Some(())
    }
}

/// A short part of a flat section ([`ScrewNet::along_run`]).
struct RunPart {
    /// Its distance from the axis, all over it.
    from_axis: Interval,
    /// Its derivative in `u`, away from the axis and round it.
    moved: C<Interval>,
    /// How wide it is, in `u`.
    width: Interval,
    /// Its distance from the axis at its two ends.
    ends: (Interval, Interval),
    /// How far round the axis it goes from one to the other.
    turned: Interval,
}

/// How far a number has gone from where it started: where it is, and the least
/// and the most that it has been.
struct Travel {
    at: Interval,
    low: f64,
    high: f64,
}

impl Default for Travel {
    fn default() -> Self {
        let (low, high) = (0.0, 0.0);
        let at = Interval::zero();
        Self { at, low, high }
    }
}

impl Travel {
    /// Past a part that goes `on` by its end, and that would go `over` in its
    /// width at the speed that it has somewhere on it.
    fn go(&mut self, over: Interval, on: Interval) {
        let reach = self.at + over;
        self.at = self.at + on;
        self.low = min_bound(self.low, certified_lo(reach));
        self.high = max_bound(self.high, certified_hi(reach));
    }

    /// Above how far apart those two are.
    fn length(&self) -> f64 {
        certified_hi(point(self.high) - point(self.low))
    }
}

/// Over how many pieces a straight image is compared: a power of two that cuts
/// the run no wider than a section's widest span.
fn image_pieces((from, to): (f64, f64)) -> usize {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // of a run in `[0, 1]`: at most 16
    let pieces = ((to - from) * 16.0).ceil() as usize;
    pieces.clamp(1, 16).next_power_of_two()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::tests::{built, cases, long, tol};
    use super::*;
    use crate::{Curve3, NurbsSurface, Screw};
    use geom_core::{Point3, UnitVec3};

    /// A wall, its fit and the reading of it.
    struct Wall {
        name: String,
        s: SweptByScrew<f64>,
        fit: NurbsSurface<f64>,
        net: ScrewNet,
    }

    /// A thread's two flanks, three turns long, of either hand, by the radius,
    /// the pitch, the depth and how high a flank climbs: an ISO thread of a
    /// coarse and of a fine pitch, and a square one. And the arcs of
    /// [`cases`], one in a plane with the axis and one square to it.
    fn walls() -> Vec<Wall> {
        let frame = cases()[0].1.screw.frame;
        let mut out = Vec::new();
        let mut put = |name: String, s: SweptByScrew<f64>| {
            let fit = built(&s, tol()).fit;
            let net = ScrewNet::read(&s, &fit).unwrap();
            out.push(Wall { name, s, fit, net });
        };
        // The depth and the height of an ISO flank in pitches.
        let iso = (0.541_265_877, 0.3125);
        for (name, r, pitch, (depth, tall)) in [
            ("M6x1", 3.0e-3, 1.0e-3, iso),
            ("M60x2", 30.0e-3, 2.0e-3, iso),
            ("square", 10.0e-3, 4.0e-3, (0.5, 0.0)),
        ] {
            for hand in [1.0, -1.0] {
                for falls in [1.0, -1.0] {
                    let at = |r: f64, z: f64| frame.at_local((r, 0.0, z * pitch));
                    let (a, b) = (at(r, 0.2), at(r - depth * pitch, 0.2 + falls * tall));
                    let s = SweptByScrew {
                        screw: Screw {
                            frame,
                            climb: hand * pitch,
                        },
                        curve: Curve3::line(a, UnitVec3::along(b - a)),
                        span: (0.0, long(b - a)),
                        rise: 3.0 * pitch,
                    };
                    put(format!("{name}, hand {hand}, {falls}"), s);
                }
            }
        }
        for (name, s) in cases() {
            if matches!(s.curve, Curve3::Circle(_)) {
                put(format!("{name} {}", s.screw.climb), s);
            }
        }
        out
    }

    /// The distance from the axis and the height of `p`.
    fn about(s: &SweptByScrew<f64>, p: Point3<f64>) -> (f64, f64) {
        let (x, y, z) = s.screw.frame.local(p);
        (x.hypot(y), z)
    }

    /// The cone of `slope` that passes the wall's middle at the share `up` of
    /// its rise.
    fn cone(wall: &Wall, slope: f64, up: f64) -> CoaxialCone<f64> {
        let (rho, _) = about(&wall.s, wall.s.at(0.5, 0.0));
        CoaxialCone {
            radius: rho - slope * up * wall.s.rise,
            slope,
        }
    }

    /// The exact curve at `u`, by the surface's own definition.
    fn exact(wall: &Wall, cone: &CoaxialCone<f64>, u: f64) -> Point3<f64> {
        let (rho, _) = about(&wall.s, wall.s.at(u, 0.0));
        wall.s.at(u, (rho - cone.radius) / cone.slope)
    }

    /// The tangents of cones' half-angles that the rows read: the last is an
    /// ISO flank's own, which a side of the thread is parallel to.
    const SLOPES: [f64; 4] = [5.0, 1.0, 0.869_286_737_816, 1.732_050_807_568_877_2];

    /// **The fit is as near the exact curve, the cone and the stored wall as
    /// its certificate says**, at random points of random cones and of random
    /// runs, on every wall of [`walls`]. It is not said to be many times
    /// farther than it is, and a line in a plane with the axis has a straight
    /// image.
    #[test]
    fn a_spiral_keeps_to_its_cone_and_its_wall() {
        let mut rng = test_utils::fuzz::start("screw_fit::spiral");
        let walls = walls();
        assert_eq!(walls.len(), 16);
        // What `f64` itself rounds the two sides by, at a place of 0.4 m.
        let noise = 4.0e-16;
        for wall in &walls {
            let name = &wall.name;
            for slope in SLOPES.into_iter().flat_map(|k| [k, -k]) {
                let cone = cone(wall, slope, rng.range(0.45, 0.55));
                for whole in [true, false] {
                    let run = if whole {
                        (0.0, 1.0)
                    } else {
                        let from = rng.range(0.0, 0.6);
                        (from, from + rng.range(0.01, 0.4))
                    };
                    let spiral =
                        fit_spiral((&wall.s, &wall.net), &cone, (run, [None; 2]), tol()).unwrap();
                    let cert = wall
                        .net
                        .certify_spiral(&cone, &spiral, tol())
                        .unwrap_or_else(|e| panic!("{name}, {slope}: {e}"));
                    let lines = matches!(wall.s.curve, Curve3::Line(_));
                    assert_eq!(spiral.image.control().len() == 2, lines, "{name}");
                    assert!(cert.wall_sup <= 0.5 * tol().eps(), "{name}: {cert:?}");
                    let (mut off, mut aside) = (0.0_f64, 0.0_f64);
                    for _ in 0..test_utils::fuzz::scaled(60) {
                        let t = rng.range(0.0, 1.0);
                        let p = spiral.curve.eval(t);
                        let on = exact(wall, &cone, run.0 + (run.1 - run.0) * t);
                        off = off.max(long(p - on));
                        let (rho, h) = about(&wall.s, p);
                        let leg = (rho - cone.radius - cone.slope * h).abs();
                        let from_cone = leg / cone.slope.hypot(1.0);
                        let at = spiral.image.eval(t);
                        aside = aside.max(long(p - wall.fit.eval(at.x, at.y)));
                        assert!(
                            from_cone <= cert.curve_sup + noise,
                            "{name}, {slope}: {from_cone:e} off the cone, {cert:?}, {}",
                            test_utils::fuzz::replay()
                        );
                    }
                    assert!(
                        off <= cert.curve_sup + noise && aside <= cert.wall_sup + noise,
                        "{name}, {slope}, {run:?}: {off:e} and {aside:e} of {cert:?}, {}",
                        test_utils::fuzz::replay()
                    );
                    // A short run is fitted to rounding, where a bound says
                    // little.
                    assert!(
                        !whole || cert.curve_sup <= 100.0 * off + 1.0e-13,
                        "{name}, {slope}: {off:e} of {cert:?}"
                    );
                }
            }
        }
    }

    /// The wall of [`walls`] so named, a cone across it and the spiral there.
    fn one(name: &str, slope: f64) -> (Wall, CoaxialCone<f64>, Spiral<f64>) {
        let wall = (walls().into_iter())
            .find(|w| w.name.starts_with(name))
            .unwrap();
        let cone = cone(&wall, slope, 0.5);
        let rows = ((0.0, 1.0), [None; 2]);
        let spiral = fit_spiral((&wall.s, &wall.net), &cone, rows, tol()).unwrap();
        (wall, cone, spiral)
    }

    /// **The certificate reads what is stored**: a pole of the curve or of the
    /// image moved by half of ε shows by about as much, and one moved by many ε
    /// is refused, as is the curve of another cone, of another run or of the
    /// other hand, and one on other knots.
    #[test]
    fn a_spiral_that_strays_is_refused() {
        let eps = tol().eps();
        for name in ["M6x1", "coil"] {
            let (wall, cone, spiral) = one(name, 1.0);
            let ask = |cone: &CoaxialCone<f64>, spiral: &Spiral<f64>| {
                wall.net.certify_spiral(cone, spiral, tol())
            };
            let honest = ask(&cone, &spiral).unwrap();
            let strays = |answer: Result<SpiralCertificate, SpiralUnfit>, what: &str| {
                assert!(
                    matches!(answer, Err(SpiralUnfit::Strays { bound, .. }) if bound > eps),
                    "{name}, {what}: {answer:?}"
                );
            };
            let last = spiral.curve.control().len() - 1;
            let axis = wall.s.screw.frame.axis();
            for at in [0, 2, last / 2, last] {
                let moved = |by: f64| Spiral {
                    curve: {
                        let k = core::cell::Cell::new(0);
                        spiral.curve.map_points(|p| {
                            let this = k.replace(k.get() + 1) == at;
                            if this { p + axis * by } else { p }
                        })
                    },
                    ..spiral.clone()
                };
                let small = ask(&cone, &moved(0.4 * eps)).unwrap();
                assert!(
                    small.curve_sup > honest.curve_sup + 0.05 * eps,
                    "{name}, pole {at}: {small:?} for {honest:?}"
                );
                strays(ask(&cone, &moved(100.0 * eps)), "a pole");
            }
            // A metre of the chart is its end over the rise.
            let per_metre = wall.net.chart_end() / wall.s.rise;
            for at in [0, spiral.image.control().len() - 1] {
                for (along, by) in [(true, 100.0 * eps * per_metre), (false, 1.0e5 * eps)] {
                    let k = core::cell::Cell::new(0);
                    let image = spiral.image.map_points(|p| {
                        let by = if k.replace(k.get() + 1) == at {
                            by
                        } else {
                            0.0
                        };
                        if along {
                            Point2::new(p.x, p.y + by)
                        } else {
                            Point2::new(p.x + by, p.y)
                        }
                    });
                    let spiral = spiral.clone();
                    strays(ask(&cone, &Spiral { image, ..spiral }), "an image");
                }
            }
            let wider = CoaxialCone {
                radius: cone.radius + 10.0 * eps,
                ..cone
            };
            strays(ask(&wider, &spiral), "a wider cone");
            let steeper = CoaxialCone {
                slope: cone.slope * (1.0 + 1.0e4 * eps),
                ..cone
            };
            strays(ask(&steeper, &spiral), "a steeper cone");
            let over = |run| Spiral {
                run,
                ..spiral.clone()
            };
            strays(ask(&cone, &over((0.0, 1.0 - 1.0e5 * eps))), "a shorter run");
            let other = SweptByScrew {
                screw: Screw {
                    climb: -wall.s.screw.climb,
                    ..wall.s.screw
                },
                ..wall.s.clone()
            };
            let other = ScrewNet::read(&other, &built(&other, tol()).fit).unwrap();
            strays(
                other.certify_spiral(&cone, &spiral, tol()),
                "the other hand",
            );
            let split = Spiral {
                curve: spiral.curve.insert_knot(0.3, 1).unwrap(),
                ..spiral.clone()
            };
            assert_eq!(ask(&cone, &split), Err(SpiralUnfit::Shape));
            for run in [(0.5, 0.5), (-0.1, 1.0), (0.0, 1.1), (0.0, f64::NAN)] {
                assert_eq!(ask(&cone, &over(run)), Err(SpiralUnfit::Shape));
            }
        }
    }

    /// **An end on a row of the wall is on it exactly**, in height and on the
    /// chart, and no farther from the exact curve for that: the run's end goes
    /// to the curve's own, from one read a fraction of ε off, and a run that
    /// ends farther from the row is refused.
    #[test]
    fn a_spiral_that_ends_on_a_row_ends_there() {
        let eps = tol().eps();
        for wall in walls().iter().filter(|w| !w.name.starts_with("disc")) {
            let name = &wall.name;
            let from = 0.3;
            let (rho, _) = about(&wall.s, wall.s.at(from, 0.0));
            let (later, _) = about(&wall.s, wall.s.at(0.35, 0.0));
            let run = (from, 0.35);
            let inward = (later - rho).signum();
            for (top, height, end) in [(false, 0.0, 0.0), (true, wall.s.rise, wall.net.chart_end())]
            {
                let slope = if top { -inward } else { inward };
                let ask = |by: f64| {
                    let radius = rho + by - slope * height;
                    let cone = CoaxialCone { radius, slope };
                    let rows = [Some(top), None];
                    (
                        cone,
                        fit_spiral((&wall.s, &wall.net), &cone, (run, rows), tol()),
                    )
                };
                let (cone, held) = ask(0.3 * eps);
                let held = held.unwrap();
                assert!(held.run.0 != from && held.run.1 == run.1, "{name}");
                let at = held.image.eval(0.0);
                assert_eq!((at.x, at.y), (held.run.0, end), "{name}");
                let (_, h) = about(&wall.s, held.curve.eval(0.0));
                assert!((h - height).abs() <= 4.0e-16, "{name}: {h:e}");
                let cert = wall.net.certify_spiral(&cone, &held, tol()).unwrap();
                assert!(cert.wall_sup <= 0.5 * eps, "{name}: {cert:?}");
                let (_, far) = ask(30.0 * eps);
                assert!(
                    matches!(far, Err(SpiralUnfit::Strays { .. })),
                    "{name}: {far:?}"
                );
            }
        }
    }

    /// **The sine that a wall crosses a cone at, and how far round the curve
    /// goes, are bounds of the stored wall's own, and close ones**: against its
    /// normal at points of the spiral, with the flanks that a cone is parallel
    /// to among them, where the sine is all the lead's.
    #[test]
    fn a_wall_crosses_a_cone_as_its_net_does() {
        let mut least = f64::INFINITY;
        for wall in walls() {
            let name = &wall.name;
            let frame = &wall.s.screw.frame;
            for slope in SLOPES.into_iter().flat_map(|k| [k, -k]) {
                let cone = cone(&wall, slope, 0.5);
                for run in [(0.0, 1.0), (0.13, 0.77)] {
                    let read = wall.net.on_cone(&cone, run, 0.0).unwrap();
                    let scale_by = wall.net.chart_end() / wall.s.rise;
                    let (mut sine, mut round) = (f64::INFINITY, (0.0_f64, 0.0_f64));
                    let mut before: Option<(f64, f64)> = None;
                    let mut turned = 0.0;
                    for k in 0..=2000_u32 {
                        let u = run.0 + (run.1 - run.0) * f64::from(k) / 2000.0;
                        let (rho, _) = about(&wall.s, wall.s.at(u, 0.0));
                        let jet = wall.fit.ders(u, (rho - cone.radius) / slope * scale_by);
                        let (x, y, _) = frame.local(jet.point);
                        let out = (frame.u_ref() * x + frame.v_ref() * y) / rho;
                        let n = jet.du.cross(jet.dv);
                        let m = (out - frame.axis() * slope) / slope.hypot(1.0);
                        sine = sine.min(long(n.cross(m)) / long(n));
                        if let Some((a, b)) = before {
                            turned += (a * y - b * x).atan2(a * x + b * y);
                            round = (round.0.min(turned), round.1.max(turned));
                        }
                        before = Some((x, y));
                    }
                    let round = round.1 - round.0;
                    assert!(
                        read.across <= sine && read.across >= 0.8 * sine,
                        "{name}, {slope}: {} for {sine}",
                        read.across
                    );
                    assert!(
                        read.round >= round - 1e-9 && read.round <= 1.002 * round + 1e-3,
                        "{name}, {slope}: {} for {round}",
                        read.round
                    );
                    least = least.min(sine);
                }
                // A cone that leans shows as much less.
                let (straight, leaning) = [0.0, 1e-3]
                    .map(|lean| wall.net.on_cone(&cone, (0.0, 1.0), lean).unwrap())
                    .into();
                let less = straight.across - leaning.across;
                assert!(less > 0.5e-3 && less < 5e-3, "{name}, {slope}: {less:e}");
            }
        }
        // The fine thread's flank, parallel to the cone.
        assert!(least > 5e-3 && least < 2e-2, "{least:e}");
    }

    /// **A section that comes to the axis is refused**, and a cone with a
    /// number that is not finite.
    #[test]
    fn a_spiral_at_the_axis_is_refused() {
        let (_, crest) = cases().remove(0);
        let frame = crest.screw.frame;
        let (from, to) = (
            frame.at_local((-1.0e-3, 0.0, 0.0)),
            frame.at_local((1.0e-3, 0.0, 0.0)),
        );
        let s = SweptByScrew {
            curve: Curve3::line(from, UnitVec3::along(to - from)),
            span: (0.0, 2.0e-3),
            ..crest
        };
        let net = ScrewNet::read(&s, &built(&s, tol()).fit).unwrap();
        let whole = ((0.0, 1.0), [None; 2]);
        let cone = CoaxialCone {
            radius: 1.0e-3,
            slope: -1.0,
        };
        let through = fit_spiral((&s, &net), &cone, whole, tol());
        assert_eq!(through.err(), Some(SpiralUnfit::NotFinite));
        assert!(net.on_cone(&cone, whole.0, 0.0).is_none());
        for (radius, slope) in [(f64::NAN, 1.0), (1.0e-3, 0.0), (f64::INFINITY, 1.0)] {
            let run = ((0.8, 1.0), [None; 2]);
            let cone = CoaxialCone { radius, slope };
            let asked = fit_spiral((&s, &net), &cone, run, tol());
            assert_eq!(asked.err(), Some(SpiralUnfit::NotFinite), "{cone:?}");
        }
    }

    /// At the interval scalar the fit encloses the one at `f64`.
    #[test]
    fn a_spiral_of_enclosures_holds_the_one_of_numbers() {
        use geom_core::scalar_map::Included as _;
        let (wall, cone, spiral) = one("M6x1", 1.0);
        let held = super::super::enclosed(&wall.s).unwrap();
        let on = CoaxialCone {
            radius: point(cone.radius),
            slope: point(cone.slope),
        };
        let net = ScrewNet::read(&held, &wall.fit.included()).unwrap();
        let run = ((0.0, 1.0), [None; 2]);
        let wide = fit_spiral((&held, &net), &on, run, tol()).unwrap();
        assert_eq!(wide.curve.control().len(), spiral.curve.control().len());
        for (a, b) in wide.curve.control().iter().zip(spiral.curve.control()) {
            for (a, b) in [(a.x, b.x), (a.y, b.y), (a.z, b.z)] {
                assert!(certified_lo(a) <= b + 1e-16 && b - 1e-16 <= certified_hi(a));
            }
        }
        net.certify_spiral(&on, &wide, tol()).unwrap();
    }
}
