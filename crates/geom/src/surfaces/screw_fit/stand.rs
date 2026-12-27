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
        let (mut near, mut far) = (f64::INFINITY, 0.0_f64);
        for span in self.section_spans() {
            let step = (span.over.1 - span.over.0) / Interval::integer(PARTS);
            for i in 0..PARTS {
                let from = span.over.0 + step * Interval::integer(i);
                let r = self.stored(span.over((from, from + step)).from_axis);
                near = min_bound(near, certified_lo(r));
                far = max_bound(far, certified_hi(r));
            }
        }
        let near = near.max(0.0);
        (near.is_finite() && far.is_finite()).then_some(WallRadii { near, far })
    }

    /// The spans of the flat section, in order.
    fn section_spans(&self) -> Vec<SectionSpan> {
        let (p, knots) = (DEGREE, self.knots());
        let held = points(&knots);
        (p..knots.len() - p - 1)
            .map(|k| {
                let mid = point(bracket_mid((knots[k], knots[k + 1])));
                let at = piece_series(&held, k, &self.section[k - p..=k], mid);
                SectionSpan {
                    slope: derived(&at),
                    at,
                    over: (held[k] - mid, held[k + 1] - mid),
                    mid,
                }
            })
            .collect()
    }

    /// **How far from the axis the stored wall's points are whose section
    /// stands `r` from it**: the one place that charges what the turn's spline
    /// is off a turn, what a stored pole is off the product, and what the
    /// frame's numbers, in which the section's coordinates are, are off square.
    fn stored(&self, r: Interval) -> Interval {
        let turned = r * self.turn().square_range.sqrt();
        let off = certified_hi(point(self.net_sup) + turned * point(self.skew) * point(2.0));
        turned + Interval::from_bounds(-off, off)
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

/// **A column of a screw's wall as a helix** ([`ScrewNet::helix`]): at `v` of
/// the wall's chart, in `frame`, `at` turned by `turn·v`, at the
/// height `rise·v`.
#[derive(Clone, Copy, Debug)]
pub struct WallHelix {
    /// The screw's frame, whose axis it turns about.
    pub frame: crate::Frame<Interval>,
    /// Where it starts, across the axis.
    pub at: (Interval, Interval),
    /// The turn for each unit of `v`, in radians.
    pub turn: Interval,
    /// The rise for each unit of `v`, in metres.
    pub rise: Interval,
    /// The most that a point of the stored column is off it at the same `v`,
    /// in metres.
    pub off: f64,
}

/// How many times a part of the section that may reach a radius and does
/// not climb or fall through it all along is halved before it is given up:
/// past the last the part is a rounding of the chart's.
// work-bound: cap — the columns are not shown (`ColumnsUnshown`), and the cylinder refuses
const HALVINGS: u32 = 48;

/// How many times a span is halved, at least, about a column of it: the sine
/// that the wall crosses a cylinder at is read as the least over a part, and
/// over a whole span, where the section may turn, that is far under what it is
/// at the column.
// work-bound: unspendable — every part of so many is read, and how near its value the sine is turns on it
const PARTS_OF_A_CROSSING: u32 = 3;

/// How many parts of the section are read for its columns, at most: so many,
/// and [`PARTS_READ_A_SPAN`] more for each span. A turning point of the section takes
/// about a hundred. A stretch that keeps one radius but for the fit's
/// rounding, which rises and falls in every part of it, would take millions.
// work-bound: cap — the columns are not shown (`ColumnsUnshown`), and the cylinder refuses
const PARTS_READ: usize = 4096;
// work-bound: cap — as `PARTS_READ`, which it adds to
const PARTS_READ_A_SPAN: usize = 64;

/// Why the columns that a cylinder about a screw's axis meets its wall in are
/// not shown ([`ScrewNet::columns_at`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnsUnshown {
    /// A part of the section, all of it, stands at the radius to within the
    /// room asked for, and neither rises nor falls through it: the section
    /// runs along the cylinder there, or comes to it and turns back.
    Along,
    /// The reading ended before it told: at a number that it needs and that
    /// is not finite, or at the most parts that it reads.
    Unread,
}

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

/// One span of the flat section.
struct SectionSpan {
    /// Its middle, on the chart.
    mid: Interval,
    /// Its ends, about the middle.
    over: (Interval, Interval),
    /// Its series about the middle.
    at: Vec<super::C<Interval>>,
    /// The series' derivative.
    slope: Vec<super::C<Interval>>,
}

/// What the flat section does over a part of a span.
struct SectionPart {
    /// Its distance from the axis.
    from_axis: Interval,
    /// Half the rate of that distance's square, for a unit of `u`.
    outward: Interval,
    /// How fast it runs.
    speed: Interval,
}

impl SectionSpan {
    /// The section over `(lo, hi)`, about the span's middle. The square of the
    /// distance is read about the part's middle, since its slope is nearly
    /// nothing where the section runs round the axis.
    fn over(&self, (lo, hi): (Interval, Interval)) -> SectionPart {
        let over = lo + (hi - lo) * Interval::from_bounds(0.0, 1.0);
        let half = (hi - lo) * Interval::from_bounds(-1.0, 1.0) / point(2.0);
        let (q, slope) = (at(&self.at, over), at(&self.slope, over));
        let m = at(&self.at, mid_param(lo, hi));
        let outward = q.0 * slope.0 + q.1 * slope.1;
        SectionPart {
            from_axis: (m.0.powi(2) + m.1.powi(2) + outward * point(2.0) * half)
                .max(Interval::zero())
                .sqrt(),
            outward,
            speed: (slope.0.powi(2) + slope.1.powi(2)).sqrt(),
        }
    }
}

/// Whether two places on the chart are one, to the rounding that they are
/// read with.
fn one_place(a: Interval, b: Interval) -> bool {
    (a - b)
        .ends()
        .is_some_and(|e| e.lo() <= 0.0 && 0.0 <= e.hi())
}

/// The one column of a run of parts that rise, or fall, all along.
fn column_of(
    run: &[(Part, bool, Against)],
    (start, stop): (Interval, Interval),
    place: &impl Fn(usize, Interval) -> Interval,
    against: &impl Fn(usize, (Interval, Interval)) -> Against,
) -> Option<RadiusColumn> {
    let ((first, rising, _), (last, _, _)) = (run.first()?, run.last()?);
    let off = |span: usize, x: Interval| against(span, (x, x)).off;
    let low = one_place(place(first.span, first.over.0), start);
    let high = one_place(place(last.span, last.over.1), stop);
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
    let short = |span: usize, x: Interval| toward(off(span, x)).middle().is_some_and(|m| m < 0.0);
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

impl ScrewNet {
    /// **The columns of the wall's chart that a cylinder of `radius` about
    /// its axis meets it in**, in order along the section, each once: over
    /// every other part of the wall the distance from the axis is decided
    /// off the radius, and about each column it only rises or only falls.
    /// A part of the wall within `room` of the radius counts as one that may
    /// reach it.
    ///
    /// A column whose part runs to an end of the chart says how far the wall
    /// goes past the radius there: it is the caller's to say whether the
    /// column is that end, or none where the wall stops short.
    ///
    /// # Errors
    ///
    /// [`ColumnsUnshown`] where that is not shown.
    pub fn columns_at(&self, radius: f64, room: f64) -> Result<Vec<RadiusColumn>, ColumnsUnshown> {
        let spans = self.section_spans();
        let against = |span: usize, over: (Interval, Interval)| {
            let part = spans[span].over(over);
            Against {
                off: self.stored(part.from_axis) - point(radius),
                rate: part.outward / part.from_axis,
                speed: part.speed,
            }
        };
        let sign = |x: Interval, room: f64| {
            (certified_lo(x) > room)
                .then_some(true)
                .or((certified_hi(x) < -room).then_some(false))
        };
        // Where the reading ends at a part, by whether all of it is at the
        // radius.
        let ends_at = |read: &Against| {
            if certified_lo(read.off) >= -room && certified_hi(read.off) <= room {
                ColumnsUnshown::Along
            } else {
                ColumnsUnshown::Unread
            }
        };
        // The parts that may reach the radius, in order, each rising or
        // falling all along.
        let mut parts: Vec<(Part, bool, Against)> = Vec::new();
        let mut left = PARTS_READ + PARTS_READ_A_SPAN * spans.len();
        for (span, of) in spans.iter().enumerate() {
            let mut open = vec![(of.over, 0)];
            while let Some((over, depth)) = open.pop() {
                let read = against(span, over);
                left = left.checked_sub(1).ok_or_else(|| ends_at(&read))?;
                if sign(read.off, room).is_some() {
                    continue;
                }
                let rising = sign(read.rate, 0.0).filter(|_| depth >= PARTS_OF_A_CROSSING);
                if let Some(rising) = rising {
                    // It goes no farther than its ends do.
                    let [from, to] =
                        [over.0, over.1].map(|x| sign(against(span, (x, x)).off, room));
                    if from.is_none() || from != to {
                        parts.push((Part { span, over }, rising, read));
                    }
                } else if depth < HALVINGS {
                    let mid = mid_param(over.0, over.1).middle();
                    let mid = point(mid.ok_or(ColumnsUnshown::Unread)?);
                    // The later half waits under the earlier one.
                    open.push(((mid, over.1), depth + 1));
                    open.push(((over.0, mid), depth + 1));
                } else {
                    return Err(ends_at(&read));
                }
            }
        }
        // The chart's place of a point of a span.
        let place = |span: usize, x: Interval| spans[span].mid + x;
        let mut runs: Vec<Vec<(Part, bool, Against)>> = Vec::new();
        for part in parts {
            let follows = runs
                .last()
                .and_then(|r| r.last())
                .is_some_and(|(l, rising, _)| {
                    *rising == part.1
                        && one_place(place(l.span, l.over.1), place(part.0.span, part.0.over.0))
                });
            if follows && let Some(run) = runs.last_mut() {
                run.push(part);
            } else {
                runs.push(vec![part]);
            }
        }
        let (Some(first), Some(last)) = (spans.first(), spans.last()) else {
            return Err(ColumnsUnshown::Unread);
        };
        let ends = (first.mid + first.over.0, last.mid + last.over.1);
        runs.iter()
            .map(|run| column_of(run, ends, &place, &against).ok_or(ColumnsUnshown::Unread))
            .collect()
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
        let r = (q.0.powi(2) + q.1.powi(2)).sqrt();
        let off = (self.stored(r) - point(radius)).abs();
        (certified_lo(off).max(0.0), certified_hi(off))
    }

    /// **The column `u` of the stored wall as the helix that it is**, and how
    /// far its points are off that. `None` where `u` is off the chart or a
    /// number that it needs is not finite.
    #[must_use]
    pub fn helix(&self, u: f64) -> Option<WallHelix> {
        let (at, _) = self.section_at(u)?;
        let end = point(self.chart_end());
        let (rate, rise) = (self.of.screw.rate(), self.of.rise);
        let reach = super::size(at);
        // As the certificate has it (`certify_screw`), but for the section's
        // own fit: the helix starts on the stored section.
        let turned = super::up_mul(super::turn_strays(self.theta, self.centre), reach);
        let far = super::up(reach, certified_hi(rise.abs()));
        let told = super::up(
            super::up(turned, self.net_sup),
            super::up_mul(self.skew, far),
        );
        let off = super::up_mul(told, super::up(1.0, self.skew));
        (self.skew <= 0.5 && off.is_finite()).then(|| WallHelix {
            frame: self.of.screw.frame,
            at,
            turn: rate * rise / end,
            rise: rise / end,
            off,
        })
    }

    /// About where the flat section stands at `u`, in the axis's frame.
    #[must_use]
    pub fn section_point(&self, u: f64) -> Option<(f64, f64)> {
        let (q, _) = self.section_at(u)?;
        q.0.middle().zip(q.1.middle())
    }
}
