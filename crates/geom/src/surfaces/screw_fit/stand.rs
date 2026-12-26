//! **How far a screw's wall keeps from its axis**, from its flat section.
//!
//! Every row of the wall is the section turned, so how near the axis the
//! section comes and how far from it the section reaches are the whole
//! wall's, whatever the turns.

use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::{Bounds, Interval, Real, SpanLocate, bracket_mid, mid_param};

use super::measure::{at, derived};
use super::{DEGREE, ScrewNet, piece_series, point, points};

/// Into how many equal parts a span of the section is cut to read how near
/// the axis it comes.
// work-bound: unspendable — every part is read, and how tight the radii are turns on how many
const PARTS: u32 = 8;

/// Between which distances from the axis a screw's wall lies, in metres
/// ([`ScrewNet::radii`]).
#[derive(Clone, Copy, Debug)]
pub struct WallRadii {
    /// No point of the stored wall is nearer the axis than this.
    pub near: f64,
    /// None is farther from it than this.
    pub far: f64,
}

impl ScrewNet {
    /// **Between which distances from the axis the stored wall lies**,
    /// both certified: over the section's spans, by what the turn's spline
    /// is off a turn, what a stored pole is off the product, and what the
    /// frame's numbers are off square. `None` where a number that it needs
    /// is not finite.
    #[must_use]
    pub fn radii(&self) -> Option<WallRadii> {
        *self.radii.get_or_init(|| self.read_radii())
    }

    /// [`Self::radii`]'s answer, read off the section.
    fn read_radii(&self) -> Option<WallRadii> {
        let (p, knots) = (DEGREE, self.knots());
        let held = points(&knots);
        let (mut near, mut far) = (f64::INFINITY, 0.0_f64);
        for k in p..knots.len() - p - 1 {
            let mid = point(bracket_mid((knots[k], knots[k + 1])));
            let c = piece_series(&held, k, &self.section[k - p..=k], mid);
            let d = derived(&c);
            let step = (held[k + 1] - held[k]) / Interval::integer(PARTS);
            for i in 0..PARTS {
                let from = held[k] - mid + step * Interval::integer(i);
                let over = from + step * Interval::from_bounds(0.0, 1.0);
                // The square about the part's middle, whose slope `2·q·q'`
                // is nearly nothing where the section runs round the axis.
                let (q, slope) = (at(&c, over), at(&d, over));
                let rate = q.0 * slope.0 + q.1 * slope.1;
                let half = step * Interval::from_bounds(-1.0, 1.0);
                let m = at(&c, from + step / point(2.0));
                let r = (m.0.powi(2) + m.1.powi(2) + rate * half)
                    .max(Interval::zero())
                    .sqrt();
                near = min_bound(near, certified_lo(r));
                far = max_bound(far, certified_hi(r));
            }
        }
        // The section's coordinates are in a frame that is square only as
        // far as its numbers are.
        let turn = self.turn().square_range.sqrt();
        let (off, skew, one) = (point(self.net_sup), point(self.skew), point(1.0));
        let near = certified_lo((point(near) * turn - off) / (one + skew)).max(0.0);
        let far = certified_hi((point(far) * turn + off) / (one - skew));
        (near.is_finite() && far.is_finite()).then_some(WallRadii { near, far })
    }

    /// The most that a point of the stored wall is off the height that its
    /// row stands at, in metres.
    #[must_use]
    pub fn height_slack(&self) -> f64 {
        self.net_sup
    }

    /// Where the chart ends along the screw: the row there stands at the
    /// screw's whole rise, and a row's height is in proportion.
    #[must_use]
    pub fn chart_end(&self) -> f64 {
        let (spans, step) = self.spans();
        super::int(spans) * step
    }
}

/// How many times a part of the section that may reach a radius and does
/// not climb or fall through it all along is halved before it is given up:
/// past the last the part is a rounding of the chart's.
// work-bound: cap — the columns are not shown (`ScrewNet::columns_at`), and the cylinder refuses as one that runs along the wall
const HALVINGS: u32 = 48;

/// How many parts of the section are read for its columns, at most: so many,
/// and [`PARTS_READ_A_SPAN`] more for each span. A turning point of the section takes
/// about a hundred. A stretch that keeps one radius but for the fit's
/// rounding, which rises and falls in every part of it, would take millions.
// work-bound: cap — the columns are not shown (`ScrewNet::columns_at`), and the cylinder refuses as one that runs along the wall
const PARTS_READ: usize = 4096;
// work-bound: cap — as `PARTS_READ`, which it adds to
const PARTS_READ_A_SPAN: usize = 64;

/// A column of a screw's wall where its flat section reaches a radius
/// ([`ScrewNet::columns_at`]).
#[derive(Clone, Copy, Debug)]
pub struct RadiusColumn {
    /// The column, on the chart.
    pub u: f64,
    /// Below the sine that the wall crosses the cylinder of that radius
    /// about its axis at, over the part of the wall about the column that
    /// may meet it.
    pub across: f64,
    /// Where that part runs to an end of the chart: whether to the high
    /// one, and how far past the radius the wall ends there, in metres
    /// (negative where it stops short of it).
    pub end: Option<(bool, f64)>,
}

/// A part of a span of the section: which span, and between which
/// parameters about the span's middle.
struct Part {
    span: usize,
    over: (Interval, Interval),
}

/// What a part of the section does against a radius.
struct Against {
    /// The wall's distance from the axis there, less the radius.
    off: Interval,
    /// How fast the distance changes, for a unit of `u`.
    rate: Interval,
    /// How fast the wall moves along the section.
    speed: Interval,
}

/// One span of the section: its middle, its series about it, and the
/// series' derivative.
type SpanSeries = (Interval, Vec<super::C<Interval>>, Vec<super::C<Interval>>);

impl ScrewNet {
    /// **The columns of the wall's chart that a cylinder of `radius` about
    /// its axis meets it in**, in order along the section, each once: over
    /// every other part of the wall the distance from the axis is decided
    /// off the radius, and about each column it only rises or only falls.
    /// `None` where that is not shown: the section touches the radius, runs
    /// along it, or as good as does ([`PARTS_READ`]), or a number that it needs
    /// is not finite. A part of the wall
    /// within `room` of the radius counts as one that may reach it.
    ///
    /// A column whose part runs to an end of the chart says how far the wall
    /// goes past the radius there: it is the caller's to say whether the
    /// column is that end, or none where the wall stops short.
    #[must_use]
    pub fn columns_at(&self, radius: f64, room: f64) -> Option<Vec<RadiusColumn>> {
        let (p, knots) = (DEGREE, self.knots());
        let held = points(&knots);
        let series: Vec<SpanSeries> = (p..knots.len() - p - 1)
            .map(|k| {
                let mid = point(bracket_mid((knots[k], knots[k + 1])));
                let c = piece_series(&held, k, &self.section[k - p..=k], mid);
                let d = derived(&c);
                (mid, c, d)
            })
            .collect();
        let turn = self.turn().square_range.sqrt();
        let (slack, skew) = (point(self.net_sup), point(self.skew));
        let wide = |x: Interval| Interval::from_bounds(-certified_hi(x), certified_hi(x));
        let against = |span: usize, (lo, hi): (Interval, Interval)| {
            let (_, c, d) = &series[span];
            let over = lo + (hi - lo) * Interval::from_bounds(0.0, 1.0);
            let half = (hi - lo) * Interval::from_bounds(-1.0, 1.0) / point(2.0);
            let (q, slope) = (at(c, over), at(d, over));
            let m = at(c, mid_param(lo, hi));
            let twice = (q.0 * slope.0 + q.1 * slope.1) * point(2.0);
            let r = (m.0.powi(2) + m.1.powi(2) + twice * half)
                .max(Interval::zero())
                .sqrt();
            Against {
                off: r * turn + wide(slack + r * turn * skew * point(2.0)) - point(radius),
                rate: twice / point(2.0) / r,
                speed: (slope.0.powi(2) + slope.1.powi(2)).sqrt(),
            }
        };
        let sign = |x: Interval, room: f64| {
            (certified_lo(x) > room)
                .then_some(true)
                .or((certified_hi(x) < -room).then_some(false))
        };
        // The parts that may reach the radius, in order, each rising or
        // falling all along.
        let mut parts: Vec<(Part, bool, Against)> = Vec::new();
        let mut left = PARTS_READ + PARTS_READ_A_SPAN * series.len();
        for (span, (mid, _, _)) in series.iter().enumerate() {
            let (lo, hi) = (held[p + span] - *mid, held[p + span + 1] - *mid);
            let mut open = vec![((lo, hi), 0)];
            while let Some((over, depth)) = open.pop() {
                left = left.checked_sub(1)?;
                let read = against(span, over);
                if sign(read.off, room).is_some() {
                    continue;
                }
                if let Some(rising) = sign(read.rate, 0.0).filter(|_| depth >= 3) {
                    parts.push((Part { span, over }, rising, read));
                } else if depth < HALVINGS {
                    let mid = point(mid_param(over.0, over.1).middle()?);
                    // The later half waits under the earlier one.
                    open.push(((mid, over.1), depth + 1));
                    open.push(((over.0, mid), depth + 1));
                } else {
                    return None;
                }
            }
        }
        // The chart's place of a point of a span.
        let place = |span: usize, x: Interval| series[span].0 + x;
        let same = |a: Interval, b: Interval| {
            (a - b)
                .ends()
                .is_some_and(|e| e.lo() <= 0.0 && 0.0 <= e.hi())
        };
        let mut runs: Vec<Vec<(Part, bool, Against)>> = Vec::new();
        for part in parts {
            let follows = runs
                .last()
                .and_then(|r| r.last())
                .is_some_and(|(l, rising, _)| {
                    *rising == part.1
                        && same(place(l.span, l.over.1), place(part.0.span, part.0.over.0))
                });
            if follows && let Some(run) = runs.last_mut() {
                run.push(part);
            } else {
                runs.push(vec![part]);
            }
        }
        let (start, stop) = (held[p], held[knots.len() - p - 1]);
        runs.iter()
            .map(|run| self.column(run, (start, stop), &place, &against))
            .collect()
    }

    /// The one column of a run of parts that rise, or fall, all along.
    fn column(
        &self,
        run: &[(Part, bool, Against)],
        (start, stop): (Interval, Interval),
        place: &impl Fn(usize, Interval) -> Interval,
        against: &impl Fn(usize, (Interval, Interval)) -> Against,
    ) -> Option<RadiusColumn> {
        let ((first, rising, _), (last, _, _)) = (run.first()?, run.last()?);
        let off = |span: usize, x: Interval| against(span, (x, x)).off;
        let equal = |a: Interval, b: Interval| {
            (a - b)
                .ends()
                .is_some_and(|e| e.lo() <= 0.0 && 0.0 <= e.hi())
        };
        let low = equal(place(first.span, first.over.0), start);
        let high = equal(place(last.span, last.over.1), stop);
        // Between two decided parts the run goes from one side of the
        // radius to the other. At an end of the chart it may stop short.
        let toward = |x: Interval| if *rising { x } else { Interval::zero() - x };
        let before = toward(off(first.span, first.over.0));
        let after = toward(off(last.span, last.over.1));
        if !(low || certified_hi(before) < 0.0) || !(high || certified_lo(after) > 0.0) {
            return None;
        }
        let across = run
            .iter()
            .map(|(_, _, a)| certified_lo(a.rate.abs() / a.speed))
            .fold(f64::INFINITY, min_bound);
        // The last part that starts short of the radius holds it, and the
        // halves of it that do.
        let short =
            |span: usize, x: Interval| toward(off(span, x)).middle().is_some_and(|m| m < 0.0);
        let held = (run.iter().rev())
            .find(|(part, _, _)| short(part.span, part.over.0))
            .unwrap_or(&run[0]);
        let (mut lo, mut hi) = (held.0.over.0, held.0.over.1);
        if short(held.0.span, lo) && !short(held.0.span, hi) {
            for _ in 0..HALVINGS {
                let mid = point(mid_param(lo, hi).middle()?);
                if short(held.0.span, mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
        } else if short(held.0.span, hi) {
            lo = hi;
        }
        let u = place(held.0.span, lo)
            .middle()?
            .clamp(start.middle()?, stop.middle()?);
        let end = match (low, high) {
            (true, true) => return None,
            (true, false) => Some((false, -before.middle()?)),
            (false, true) => Some((true, after.middle()?)),
            (false, false) => None,
        };
        (across.is_finite() && across > 0.0).then_some(RadiusColumn { u, across, end })
    }

    /// **Between what distances every point of the wall's column `u` is off a
    /// cylinder of `radius` about the axis**, in metres: the least and the
    /// most. The least is nothing and the most not finite where a number that
    /// it needs is not, or `u` is off the chart.
    #[must_use]
    pub fn off_radius(&self, u: f64, radius: f64) -> (f64, f64) {
        let Some((q, _)) = self.section_at(u) else {
            return (0.0, f64::INFINITY);
        };
        let r = (q.0.powi(2) + q.1.powi(2)).sqrt() * self.turn().square_range.sqrt();
        let slack = point(self.net_sup) + r * point(self.skew) * point(2.0);
        let off = (r - point(radius)).abs();
        (
            certified_lo(off - slack).max(0.0),
            certified_hi(off + slack),
        )
    }

    /// About where the flat section stands at `u`, in the axis's frame.
    #[must_use]
    pub fn section_point(&self, u: f64) -> Option<(f64, f64)> {
        let (q, _) = self.section_at(u)?;
        q.0.middle().zip(q.1.middle())
    }
}
