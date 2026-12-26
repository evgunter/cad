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
//! the second derivative of `d` is at most `c = 1/(r/2 − |d₀|) + κ`, with
//! `κ` a bound on the span's own curvature. So `d` lies within `c·x²/2` of
//! `d₀ + σx`, `x` the length walked, and:
//!
//! - `|σ|x − c·x²/2 − |d₀|` decided positive at some `x` that the span
//!   reaches puts a point of it off the sheet to `σ`'s side, with nothing
//!   before it past the band on the other;
//! - over a step of `x` the distance to `σ`'s side falls back nowhere by more
//!   than `(c·x − |σ|)·x`. Within the zero, that hides no departure to the
//!   other side, nor one that comes back.
//!
//! Past the chart's side the sheet is taken to go on with no more bend than
//! it has: a span that leaves the end over that side is read against the
//! end's tangent plane by the first bullet, and is not walked.
//!
//! The next foot is sought from the last one, and its normal must stand
//! within 41° of the last one's. Two sheets of one chart
//! within the band of each other there and nearly parallel are not told
//! apart, as the chart image does not tell them.

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::k_stats::one_sided;
use geom_core::{
    Arithmetic, Band, CertifiedBounds, Held, Margin, MarginTerms, Point3, Sign, SizedPass, Vec3,
};

use super::carrier_distance::{Leaves, WallRead, recorded_run};
use crate::carrier_image::{WallFoot, wall_foot};
use crate::curve_pair::SpanEnd;

/// The most steps the walk takes.
// work-bound: construction — the departure reads no side, and its caller reads the bound's direction in its place
const STEPS: usize = 64;

/// How finely the walk places its steps along the span: each stands at a
/// whole share of it, out of this many.
// work-bound: unspendable — no loop: where along the span a step may stand
const PLACES: u64 = 1 << 40;

/// How many times the span's length the chart's arm is asked over.
// work-bound: unspendable — no loop: how long an arm may be read, and so how long a step
const ARM_OVER: u32 = 1024;

/// Why a test that shows nothing is left ([`one_sided`]): it proves nothing of
/// the span, and a departure that nothing proves is the caller's to read by
/// the bound's direction. A box that some member shows it in says so.
const UNSHOWN: &str = "a step not shown proves nothing, and the walk goes on or reads no side";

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
    /// The end the walk starts from, and the other.
    ends: (T, T),
    /// Whether the walk goes up the parameter.
    forward: bool,
    band: Band,
}

/// What a step reads.
enum Step<T: geom_core::Real> {
    /// The span is decided off the sheet, on this side.
    Leaves(Leaves),
    /// It is within the band up to this place, on this foot.
    To(u64, Stand<T>),
}

// bounds: within-band — PR 7898 (2026-11-30), the within-band reader's bound: the chart's certified
// arm and its feet are read on certifying scalars alone
impl<T: geom_core::Certifies + CertifiedBounds> Walk<'_, T> {
    /// The place's parameter.
    fn at(&self, place: u64) -> T {
        if place == PLACES {
            return self.ends.1;
        }
        T::station(self.ends.0, self.ends.1, place, PLACES)
    }

    /// The sign of `margin`, where it is one that `by` holds.
    fn shows<N: geom_core::Names, A: MarginTerms>(
        &self,
        name: N,
        margin: Margin<T, A>,
        by: SizedPass,
    ) -> Option<Sign> {
        one_sided(name, margin, self.band, UNSHOWN).answers(by)
    }

    fn reads(&self, value: T, by: SizedPass) -> bool {
        (self.shows(WallRead::Sheet, Margin::of(value), by)).is_some()
    }

    /// The foot of `q` that `run` found, where it is square to the chart
    /// (a foot pressed against a side that `q` stands past is not) and its
    /// normal stands within 41° of `toward`, or of its
    /// opposite, `lever` long.
    fn stand(
        &self,
        q: Point3<T>,
        run: geom::SurfaceProjectionRun<T>,
        (toward, lever): (Vec3<T>, T),
    ) -> Option<Stand<T>> {
        let foot = wall_foot(self.band, WallFoot::Image)(run)?;
        if !foot
            .along
            .iter()
            .all(|a| self.reads(*a.value(), SizedPass::Zero))
        {
            return None;
        }
        let jet = self.chart.ders_at(foot.u, foot.v);
        let normal = jet.du.cross(jet.dv).normalize();
        let beside = normal.dot(toward).abs() - T::from_f64(0.75);
        if !self.reads(beside * lever, SizedPass::Positive) {
            return None;
        }
        let normal = normal.turned_toward(toward);
        Some(Stand {
            uv: (foot.u, foot.v),
            dist: (q - jet.point).dot(normal),
            normal,
        })
    }

    /// **The end's feet on the sheet whose normal there is `outward`.** One, but
    /// on the seam of a closed chart, where the chart has the same point on
    /// each of its sides: a corner on a smooth seam stands on both, and one on
    /// a creased seam on the side that the face asked about comes up to it by.
    /// None where the normal tells no foot of the end's from another sheet's.
    fn sheets(&self, outward: Vec3<T>) -> Vec<Stand<T>> {
        let (from, stop) = self.ends;
        let q = self.carrier.eval(from);
        let chord = (self.carrier.eval(geom::mid_param(from, stop)) - q).norm();
        let run = self.chart.project(q);
        let Some(foot) = wall_foot(self.band, WallFoot::Image)(run) else {
            return Vec::new();
        };
        let (u, v) = (
            self.chart.knots_u_f64_interim(),
            self.chart.knots_v_f64_interim(),
        );
        // A place at one side of its channel, and the one across from it.
        let across = |at: f64, (lo, hi): (f64, f64)| {
            let other = (at == lo).then_some(hi).or((at == hi).then_some(lo));
            [Some(at), other].into_iter().flatten()
        };
        let places = across(foot.u, u.domain())
            .flat_map(|u| across(foot.v, v.domain()).map(move |v| (u, v)));
        let lane = crate::NurbsLane::<T>::certified();
        let Ok(arm) = lane.chart_arm(self.chart, q, chord) else {
            return Vec::new();
        };
        // Two feet within the zero of the end are on normals no farther apart
        // than the sheet bends over that, which its arm levers to the zero.
        let lever = Arithmetic::min(Held::bound(arm), Held::read(chord));
        let own = |at: &Stand<T>| {
            let turned = Held::read(at.normal.cross(outward).norm()) * lever;
            !self.reads(at.dist, SizedPass::NonZero)
                && (self.shows(WallRead::Sheet, Margin::held(turned), SizedPass::Zero)).is_some()
        };
        places
            .filter_map(|(u, v)| {
                let run = self.chart.project_from_seed(q, u, v);
                self.stand(q, run, (outward, chord))
            })
            .filter(own)
            .collect()
    }

    /// The walk on from its first `step`, to the side that it leaves to.
    fn on<N: geom_core::Names>(&self, name: N, mut step: Step<T>) -> Option<Leaves> {
        for _ in 1..STEPS {
            match step {
                Step::Leaves(leaves) => return Some(leaves),
                Step::To(place, at) if place < PLACES => step = self.step(name, place, &at)?,
                Step::To(..) => return None,
            }
        }
        None
    }

    /// How far the bound reaches from `t`, and the bound `c` (module docs):
    /// half the chart's arm, and the most `d` bends within it. Each is a
    /// bound, and enters no number of the span's.
    fn bend(&self, t: T, stands: T) -> Option<(Held<T>, Held<T>)> {
        // An arm is no longer than it is asked over, and a flat chart's holds
        // far past the span.
        let far =
            geom::carrier_speed::length_hi(self.carrier, t, self.ends.1) * T::integer(ARM_OVER);
        let arm = crate::NurbsLane::<T>::certified()
            .chart_arm(self.chart, self.carrier.eval(t), far)
            .ok()?;
        let half = Held::bound(0.5 * arm);
        let own = geom::carrier_speed::curvature_hi_over(self.carrier, (t, self.ends.1));
        let room = half - Held::read(stands);
        (geom_core::is_finite_length(own) && self.clears(room))
            .then(|| (half, Held::read(T::one()) / room + Held::read(own)))
    }

    /// Whether a length held from below is past the band.
    fn clears(&self, length: Held<T>) -> bool {
        let margin = Margin::held(length).lower_bound();
        (self.shows(WallRead::Sheet, margin, SizedPass::Positive)).is_some()
    }

    /// The side a height puts the span on.
    fn side<N: geom_core::Names>(&self, name: N, height: T) -> Option<Leaves> {
        match self.shows(name, Margin::of(height), SizedPass::NonZero)? {
            Sign::Positive => Some(Leaves::Above),
            Sign::Negative => Some(Leaves::Below),
            Sign::Zero => None,
        }
    }

    /// One step along the span from `place`, whose foot is `at`.
    fn step<N: geom_core::Names>(&self, name: N, place: u64, at: &Stand<T>) -> Option<Step<T>> {
        let t = self.at(place);
        let along = self.carrier.deriv(t);
        let slope = at.normal.dot(along) / along.norm();
        let slope = if self.forward { slope } else { -slope };
        let (rise, stands) = (slope.abs(), at.dist.abs());
        let (reach, bend) = self.bend(t, stands)?;
        let half = Held::read(T::from_f64(0.5));
        // The span is at least its chord long.
        let chord = (self.carrier.eval(self.ends.1) - self.carrier.eval(t)).norm();
        let slant = Held::read(rise);
        let x = Arithmetic::min(Arithmetic::min(slant / bend, reach), Held::read(chord));
        if self.clears(slant * x - bend * Arithmetic::powi(x, 2) * half - Held::read(stands)) {
            // It rises so within the chord.
            return self.side(name, slope * chord).map(Step::Leaves);
        }
        let speed = geom::carrier_speed::speed_sup_between(self.carrier, t, self.ends.1).get();
        let next = self.next(place, (rise, speed), (reach, bend))?;
        let long = Held::read(speed * (self.at(next) - t).abs());
        let fall = (bend * long - slant) * long;
        let fall = Arithmetic::max(fall, Held::read(T::zero()));
        let held = Margin::held(fall).upper_bound();
        let holds = self.shows(WallRead::Sheet, held, SizedPass::Zero);
        if !self.clears(reach - long) || holds.is_none() {
            return None;
        }
        let q = self.carrier.eval(self.at(next));
        let run = self.chart.project_from_seed(q, at.uv.0, at.uv.1);
        let there = self.stand(q, run, (at.normal, chord))?;
        let side = self.side(name, there.dist);
        Some(side.map_or(Step::To(next, there), Step::Leaves))
    }

    /// Where the step from `place` ends: the longest whose fall
    /// `(c·x − rise)·x` is half the zero, and no more than half the reach.
    /// It is where to look, and the step is proved over it apart.
    fn next(&self, place: u64, (rise, speed): (T, T), bounds: (Held<T>, Held<T>)) -> Option<u64> {
        let mid = |x: T| x.middle();
        let (rise, speed) = (mid(rise)?, mid(speed)?);
        let span = mid((self.ends.1 - self.ends.0).abs())?;
        let middle = |x: Held<T>| x.ends().map(|e| geom::mid_param(e.lo(), e.hi()));
        let (reach, bend) = (middle(bounds.0)?, middle(bounds.1)?);
        let fall = 0.5 * self.band.zero();
        let x = (rise + (rise.powi(2) + 4.0 * bend * fall).sqrt()) / (2.0 * bend);
        let share = x.min(0.5 * reach) / (speed * span);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let on = (share.clamp(0.0, 1.0) * PLACES as f64) as u64;
        (on > 0).then(|| (place + on).min(PLACES))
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
    let walk = Walk {
        chart: surface.spline_chart()?,
        carrier,
        ends: if forward {
            params
        } else {
            (params.1, params.0)
        },
        forward,
        band,
    };
    let read = || {
        let sheets = walk.sheets(outward);
        let first = (sheets.iter())
            .filter_map(|at| walk.step(name, 0, at))
            .collect::<Vec<_>>();
        let leaves = first.iter().find_map(|step| match step {
            Step::Leaves(leaves) => Some(*leaves),
            Step::To(..) => None,
        });
        if leaves.is_some() || sheets.is_empty() {
            return leaves;
        }
        if lies(carrier, params, surface, band) {
            return Some(Leaves::On);
        }
        first.into_iter().find_map(|step| walk.on(name, step))
    };
    // An undecided step stays on the record only where nothing answers past it.
    recorded_run(read, Option::is_none)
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
