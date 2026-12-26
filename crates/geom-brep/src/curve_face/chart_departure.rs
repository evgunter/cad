//! **Which side of a spline chart a span leaves one of its ends to**: the
//! departure ([`super::carrier_distance::departure`]) where the surface has
//! no closed-form distance.
//!
//! The end stands on the chart. The answer is one of three:
//!
//! - **A side.** The span is walked from the end by the feet of its points
//!   on the chart ([`Walk`]). It leaves to the side that it is first
//!   decided off the chart on.
//! - **On**: the span has a chart image over its whole length whose
//!   certified bound is within the band's zero
//!   ([`crate::FittedLane::general_image`]).
//! - **Nothing**, where neither is proved. The walk stops where a foot is
//!   no square one (the span runs past the chart's side), where the chart
//!   has no certified arm (a crease, a pole), and at its budget.
//!
//! **Why a step proves its stretch.** Let `d` be the signed distance from
//! the sheet along the span, `σ` its derivative at the step's start and
//! `r` the chart's certified arm there ([`crate::NurbsLane::chart_arm`]):
//! no cell within `r` bends by more than `1/r`. Within `r/2` along the span
//! the second derivative of `d` is at most `c = 1/(r/2 − |d|) + κ`, with
//! `κ` a bound on the span's own curvature. So `d` lies within `c·x²/2` of
//! `d₀ + σx`, `x` the length walked, and:
//!
//! - `|σ|x − c·x²/2 − |d₀|` decided positive at some `x` that the span
//!   reaches puts a point of it off the sheet to `σ`'s side, with nothing
//!   before it past the band on the other;
//! - over `x ≤ |σ|/c` the distance only moves to `σ`'s side, so a step that
//!   long hides no departure to the other, nor one that comes back;
//! - a step whose `|d₀| + |σ|x + c·x²/2` is within the zero stays on.
//!
//! Past the chart's side the sheet is taken to go on with no more bend than
//! it has: a span that leaves the end over that side is read against the
//! end's tangent plane by the first bullet, and is not walked.
//!
//! The next foot is sought from the last one, and its normal must stand
//! within an eighth of a turn of the last one's. Two sheets of one chart
//! within the band of each other there and nearly parallel are not told
//! apart, as the chart image does not tell them.

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::k_stats::decide;
use geom_core::{Band, CertifiedBounds, Margin, Point3, Sign, Vec3};

use super::carrier_distance::{Leaves, WallRead};
use crate::carrier_image::{WallFoot, wall_foot};
use crate::curve_pair::SpanEnd;

/// The most steps the walk takes.
// work-bound: construction — the departure reads no side, and its caller reads the bound's direction in its place
const STEPS: usize = 64;

/// How many times the span's length the chart's arm is asked over.
const ARM_OVER: f64 = 1024.0;

/// A point's foot on the chart.
#[derive(Clone, Copy)]
struct Stand<T: geom_core::Real> {
    uv: (f64, f64),
    /// The signed distance along `normal`.
    dist: T,
    /// The unit normal, on the side the caller calls out.
    normal: Vec3<T>,
}

/// A span walked from one of its ends.
struct Walk<'a, T: geom_core::Real> {
    chart: &'a NurbsSurface<T>,
    carrier: &'a Curve3<T>,
    /// The span's other end.
    stop: T,
    /// Whether the walk goes up the parameter.
    forward: bool,
    band: Band,
}

/// What a step reads.
enum Step<T: geom_core::Real> {
    /// The span is decided off the sheet, on this side.
    Leaves(Leaves),
    /// It is within the band up to this parameter, on this foot.
    To(T, Stand<T>),
}

// bounds: within-band — PR 7898 (2026-11-30), the within-band reader's bound: the chart's certified
// arm and its feet are read on certifying scalars alone
impl<T: geom_core::Certifies + CertifiedBounds> Walk<'_, T> {
    fn reads(&self, value: T, sign: Sign) -> bool {
        decide(WallRead::Sheet, Margin::of(value), self.band) == Ok(sign)
    }

    /// The foot of `q` that `run` found, where it is square to the chart
    /// (a foot pressed against a side that `q` stands past is not) and its
    /// normal stands within an eighth of a turn of `toward`, or of its
    /// opposite, `lever` long.
    fn stand(
        &self,
        q: Point3<T>,
        run: geom::SurfaceProjectionRun<T>,
        (toward, lever): (Vec3<T>, T),
    ) -> Option<Stand<T>> {
        let foot = wall_foot(self.band, WallFoot::Image)(run)?;
        if !foot.along.iter().all(|a| self.reads(*a.value(), Sign::Zero)) {
            return None;
        }
        let jet = self
            .chart
            .ders(T::from_f64(foot.u), T::from_f64(foot.v));
        let normal = jet.du.cross(jet.dv).normalize();
        let beside = normal.dot(toward).abs() - T::from_f64(core::f64::consts::FRAC_1_SQRT_2);
        if !self.reads(beside * lever, Sign::Positive) {
            return None;
        }
        let normal = normal.turned_toward(toward);
        Some(Stand {
            uv: (foot.u, foot.v),
            dist: (q - jet.point).dot(normal),
            normal,
        })
    }

    /// How far the bound below reaches from `t`, and the bound `c` (module
    /// docs): half the chart's arm, and the most `d` bends within it.
    fn bend(&self, t: T, at: &Stand<T>) -> Option<(T, T)> {
        // An arm is no longer than it is asked over, and a flat chart's holds
        // far past the span.
        let far = geom::carrier_speed::length_hi(self.carrier, t, self.stop)
            * T::from_f64(ARM_OVER);
        let arm = crate::NurbsLane::<T>::certified()
            .chart_arm(self.chart, self.carrier.eval(t), far)
            .ok()?;
        let half = T::from_f64(arm) * T::from_f64(0.5);
        let own = geom::carrier_speed::curvature_hi_over(self.carrier, (t, self.stop));
        let room = half - at.dist.abs();
        (geom_core::is_finite_length(own) && self.reads(room, Sign::Positive))
            .then(|| (half, T::one() / room + own))
    }

    /// One step along the span from `t`, whose foot is `at`.
    fn step<N: geom_core::Names>(&self, name: N, t: T, at: &Stand<T>) -> Option<Step<T>> {
        let half = T::from_f64(0.5);
        let side = |height| match decide(name, Margin::of(height), self.band) {
            Ok(Sign::Positive) => Some(Leaves::Above),
            Ok(Sign::Negative) => Some(Leaves::Below),
            Ok(Sign::Zero) | Err(_) => None,
        };
        let (reach, bend) = self.bend(t, at)?;
        let along = self.carrier.deriv(t);
        let slope = at.normal.dot(along) / along.norm();
        let slope = if self.forward { slope } else { -slope };
        let (rise, stands) = (slope.abs(), at.dist.abs());
        // The span is at least its chord long.
        let chord = (self.carrier.eval(self.stop) - self.carrier.eval(t)).norm();
        let x = (rise / bend).min(reach).min(chord);
        if self.reads(rise * x - bend * x.powi(2) * half - stands, Sign::Positive) {
            return side(slope * x).map(Step::Leaves);
        }
        let (one_way, level) = (rise / bend, (self.band.zero_width().at::<T>() / bend).sqrt());
        let x = if one_way.middle()? >= level.middle()? {
            one_way
        } else if self.reads(
            stands + rise * level + bend * level.powi(2) * half,
            Sign::Zero,
        ) {
            level
        } else {
            return None;
        };
        let speed = geom::carrier_speed::speed_sup_between(self.carrier, t, self.stop).get();
        let left = self.stop - t;
        let by = (x.min(reach) / speed).min(left.abs());
        // Where the walk stands is structure.
        let next = T::from_f64((if self.forward { t + by } else { t - by }).middle()?);
        let q = self.carrier.eval(next);
        let run = self.chart.project_from_seed(q, at.uv.0, at.uv.1);
        let there = self.stand(q, run, (at.normal, reach))?;
        Some(side(there.dist).map_or(Step::To(next, there), Step::Leaves))
    }
}

/// **Which side of `surface`'s spline chart the span of `carrier` over
/// `params` leaves its end `from` to** (module docs), `outward` the normal
/// at that end that names [`Leaves::Above`]. `name` is the caller's reading.
/// `None` where nothing is proved, and on a surface with no spline chart.
// bounds: within-band — PR 7898 (2026-11-30), the within-band reader's bound: the walk's and the
// chart image's certificates are read on certifying scalars alone
pub(crate) fn departure<N: geom_core::Names, T: geom_core::Certifies + CertifiedBounds>(
    name: N,
    carrier: &Curve3<T>,
    (params, from): ((T, T), SpanEnd),
    surface: &Surface<T>,
    outward: Vec3<T>,
    band: Band,
) -> Option<Leaves> {
    let forward = from == SpanEnd::Start;
    let (mut t, stop) = if forward {
        params
    } else {
        (params.1, params.0)
    };
    let walk = Walk {
        chart: surface.spline_chart()?,
        carrier,
        stop,
        forward,
        band,
    };
    let q = carrier.eval(t);
    let lever = (carrier.eval(geom::mid_param(t, stop)) - q).norm();
    let mut at = walk.stand(q, walk.chart.project(q), (outward, lever))?;
    if matches!(
        decide(WallRead::Sheet, Margin::of(at.dist), band),
        Ok(Sign::Positive | Sign::Negative)
    ) {
        return None;
    }
    for step in 0..STEPS {
        match walk.step(name, t, &at) {
            Some(Step::Leaves(leaves)) => return Some(leaves),
            _ if step == 0 && lies(carrier, params, surface, band) => return Some(Leaves::On),
            Some(Step::To(next, there)) => (t, at) = (next, there),
            None => return None,
        }
        if t.middle() == stop.middle() {
            return None;
        }
    }
    None
}

/// Whether the span's chart image certifies all of it within the band's
/// zero of the chart.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: the fitted door's one constructor
fn lies<T: geom_core::Certifies + CertifiedBounds>(
    carrier: &Curve3<T>,
    params: (T, T),
    surface: &Surface<T>,
    band: Band,
) -> bool {
    crate::FittedLane::<T>::certified()
        .general_image(carrier, params, surface, band)
        .is_ok()
}
