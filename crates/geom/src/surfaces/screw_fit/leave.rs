//! **Which side of a screw's wall a curve round its axis leaves to**, and
//! how far off the wall it gets, from the flat section.
//!
//! Turned back by the screw, a point `(ρ, φ, h)` has the flat image
//! `(ρ, φ − ωh)`, and the whole wall has the section for its image, one
//! curve whatever the turns. A curve that keeps one distance from the axis,
//! a circle about it or a ruling beside it, runs along a circle there, and
//! meets the wall where the section passes that distance and nowhere else.
//!
//! - **The side is the sign of the section's climb there.** The section
//!   rises or falls all along the part that may be at the curve's radius, so
//!   it parts the circle's two sides of that part, and what leaves it to one
//!   stays there up to the next part that may be at the radius. No bend is
//!   charged: a curve that is nearly along the wall leaves it all the same.
//! - **How far off** is the whole wall's distance. Its point over the section's
//!   `q`, `k` along the axis from a point `Q`, is off `Q` by
//!   `√(k² + |q − Q'e^{−iωk}|²)` for `Q'` the image of `Q`, so the least of
//!   that over `q` and `k` is the distance from every turn of the wall at once.
//!   It is bounded below over parts of the two.
//!
//! **A straight ray out of the wall** is at no one radius, and is followed
//! instead. Near its start its slope keeps it off the wall against the most
//! that the wall bends; and from a point that is `d` off the whole wall, nothing
//! of the wall is within `d`, so it has met none of it `d` farther on.
//!
//! What is stored is a fit, and all of this is read of its section and of a true
//! turn. So both the radius that a column may be at and the distance are
//! charged the whole of what the fit is off the screw ([`super`], "The
//! certificate"), twice: its own section is as near the one that it states.

use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::{Bounds, Interval, Point3, Real, SpanLocate as _, Vec3};

use super::stand::SectionSpan;
use super::{C, ScrewNet, mul, point, sub};

/// A curve at one distance from a screw's axis, out of a point
/// ([`ScrewNet::leaves`]).
#[derive(Clone, Copy, Debug)]
pub struct RoundRun {
    /// Where it starts.
    pub from: Point3<Interval>,
    /// Its distance from the axis.
    pub radius: Interval,
    /// The turn of its flat image from the start to its other end, in
    /// radians about the axis, signed.
    pub by: Interval,
    /// The most that a point of it is off that distance, and the image of one
    /// off the circle's own place for it, in metres.
    pub stray: f64,
}

/// What a curve does past a point of a wall ([`ScrewNet::leaves`]).
#[derive(Clone, Copy, Debug)]
pub struct WallLeft {
    /// Whether it leaves to the side that the normal asked about points to.
    pub along: bool,
    /// Below how far from the wall it gets before it meets it again, in
    /// metres.
    pub off: f64,
}

/// A part of the circle that the curve runs on, as turns from the curve's
/// start, in radians, positive the way that it goes.
#[derive(Clone, Copy, Debug)]
struct Turned {
    mid: f64,
    half: f64,
}

impl Turned {
    /// The turns within `half` of `turn`.
    fn of(turn: Interval, half: f64) -> Option<Self> {
        let mid = turn.middle()?;
        let half = certified_hi(point(half) + (turn - point(mid)).abs());
        Some(Self { mid, half })
    }

    /// The same part, by whole turns as near the start as it comes.
    fn nearest(&self) -> Self {
        let turns = (self.mid / core::f64::consts::TAU).round();
        let to = point(self.mid) - Interval::tau() * point(turns);
        let mid = to.middle().unwrap_or(f64::NAN);
        let half = certified_hi(point(self.half) + (to - point(mid)).abs());
        Self { mid, half }
    }

    fn from(&self) -> f64 {
        certified_lo(point(self.mid) - point(self.half))
    }

    fn to(&self) -> f64 {
        certified_hi(point(self.mid) + point(self.half))
    }
}

/// The shares of a stretch at which a curve is read for how far it is off.
// work-bound: unspendable — each is read; how close the distance stands to the most turns on it
const SHARES: [f64; 4] = [0.5, 1.0, 0.25, 0.75];

/// How many parts of the wall are read for its distance from a point, at
/// most: the nearest is halved until it says the distance to a tenth.
// work-bound: cap — the bound in hand is the answer, and it is under the distance
const PARTS_READ: usize = 2048;

/// The most steps that a ray is followed in: each is nine parts in ten of what
/// the last was off the wall by, so they grow with the slope.
// work-bound: cap — a ray that is not clear of the wall by then reads no side
const STEPS: usize = 512;

/// How many times the run of the section that may be at a radius is halved
/// toward where it is.
// work-bound: unspendable — each halving is read, and a run left longer is a curve read later
const HALVINGS: u32 = 40;

/// The angle of `z` from the positive axis, in `(−π/2, 3π/2]`: no wide
/// reading of one is cut in two but where it holds nothing.
fn angle(z: C<Interval>) -> Interval {
    let right = z.0.middle().is_some_and(|x| x >= 0.0);
    if right {
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        z.1.atan2(z.0)
    } else {
        // atan2: turn — the same, of the direction's negative, half a turn on
        (-z.1).atan2(-z.0) + Interval::tau() / Interval::integer(2)
    }
}

impl ScrewNet {
    /// **Where `run` goes from its start, a point of the wall**: the side it
    /// leaves the wall to past its meeting there, against `outward`, one of
    /// the wall's two normals at the start, and how far off it gets up to its
    /// next meeting or its other end (module docs). `near` is how far from the
    /// wall a point still counts as on it: a meeting a little way along `run`
    /// is the start's own where all between is within that.
    ///
    /// `None` where that is not shown: the section runs along the radius or
    /// ends there, the start stands at no part of it that is at the radius,
    /// the next one is at hand, or a number is not finite.
    #[must_use]
    pub fn leaves(&self, run: &RoundRun, outward: Vec3<Interval>, near: f64) -> Option<WallLeft> {
        let off = certified_hi(point(self.hull_sup()?) * Interval::integer(2));
        let (radius, frame, rate) = (run.radius, &self.of.screw.frame, self.of.screw.rate());
        let ends = radius.ends()?;
        let middle = radius.middle()?;
        let wide = max_bound(
            certified_hi(point(ends.hi()) - point(middle)),
            certified_hi(point(middle) - point(ends.lo())),
        );
        let strays = certified_hi(point(run.stray) + point(wide));
        let stray = certified_hi(point(strays) + point(off));
        // Wide enough to hold the stretch that is on the wall, below.
        let columns = self.columns_at(middle, max_bound(stray, near)).ok()?;
        // The start's image, and the turn from it to a point of the section.
        let (x, y, h) = frame.local(run.from);
        let (sin, cos) = (rate * h).sin_cos();
        let start = (x * cos + y * sin, y * cos - x * sin);
        let long = (start.0.powi(2) + start.1.powi(2)).sqrt();
        let start = (start.0 / long, start.1 / long);
        let forward = match (certified_lo(run.by) > 0.0, certified_hi(run.by) < 0.0) {
            (true, _) => true,
            (_, true) => false,
            _ => return None,
        };
        let way = |z: C<Interval>| {
            let turned = angle(mul(z, (start.0, -start.1)));
            if forward { turned } else { -turned }
        };
        // What the frame's numbers are off square turns an image by.
        let skewed = Interval::integer(2) + h.abs() * (rate.abs() + Interval::one() / radius);
        let blur = point(stray) / radius + point(self.skew) * skewed;
        let spans = self.section_spans();
        let whole = Interval::tau();
        // Each at its nearest to the start, either way round.
        let held = columns
            .iter()
            .map(|c| {
                let (q, _) = self.section_at(c.u)?;
                let over = self.at_radius((c.over, c.u), middle, stray);
                let half = winds(&spans, over, point(middle) - point(stray))? + blur;
                Some(Turned::of(way(q), certified_hi(half))?.nearest())
            })
            .collect::<Option<Vec<_>>>()?;
        let (own, at) = held
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.mid.abs().total_cmp(&b.1.mid.abs()))?;
        let column = columns[own];
        if column.end.is_some() {
            return None;
        }
        let past = max_bound(at.to(), 0.0);
        // All that is before it is on the wall too, and so the start's meeting
        // is this one: near the part's own point, as where the section runs
        // straight out from the axis; or, where it winds, each point of the
        // curve near the section's at the same angle.
        let within = (point(past) - point(at.from())) * radius + point(stray);
        let on = self.at_radius((column.over, column.u), middle, near);
        if certified_hi(within) > near && !self.covers(on, (middle - near, past), way)? {
            return None;
        }
        // The next part that may be at the radius, the own one a turn on. One
        // that is behind the start's and reaches past it is not parted from it.
        let mut next = f64::INFINITY;
        for (k, t) in held.iter().enumerate() {
            let behind = k == own || t.mid <= at.mid;
            if behind && t.to() > past {
                return None;
            }
            let from = if behind {
                certified_lo(point(t.from()) + whole)
            } else {
                t.from()
            };
            next = min_bound(next, from);
        }
        let stop = certified_lo(run.by.abs());
        let to = next.min(stop);
        if past.partial_cmp(&to) != Some(core::cmp::Ordering::Less) {
            return None;
        }
        let along = self.leans_ahead((column.u, column.rising), (x, y), outward)?;
        let mut most = 0.0_f64;
        for share in SHARES {
            if share == 1.0 && next <= stop {
                continue;
            }
            let by = point(past) + (point(to) - point(past)) * point(share);
            let (s, c) = by.sin_cos();
            let on = mul(start, (c, if forward { s } else { -s }));
            let image = (on.0 * radius, on.1 * radius);
            let clear = point(off_wall(&spans, image, rate)) - point(strays);
            let clear = clear * (Interval::one() - point(self.skew));
            most = most.max(certified_lo(clear - point(off)));
        }
        Some(WallLeft {
            along: along == forward,
            off: most,
        })
    }

    /// **Where a straight ray goes from `from`, a point of the wall**, as
    /// [`Self::leaves`] says it of a curve round the axis: to which side of it,
    /// and how far off it is shown to get, which is no farther than `enough`
    /// asks. `dir` is a unit vector, and the ray runs for `reach`.
    ///
    /// The start may be `near` off the wall, and so the ray is shown to be past
    /// it on the side that it slopes to only where its slope, less the bend,
    /// takes it farther than that. `None` where it does not, or where the ray
    /// comes back to the wall or ends before it is `enough` off.
    #[must_use]
    pub fn ray_leaves(
        &self,
        (from, dir): (Point3<Interval>, Vec3<Interval>),
        reach: f64,
        outward: Vec3<Interval>,
        (near, enough): (f64, f64),
    ) -> Option<WallLeft> {
        let off = point(self.hull_sup()?) * Interval::integer(2);
        let bend = point(self.bend()?);
        let slope = dir.dot(outward) / (dir.norm() * outward.norm());
        let along = if certified_lo(slope) > 0.0 {
            true
        } else if certified_hi(slope) < 0.0 {
            false
        } else {
            return None;
        };
        // `s·l − k·l²` is what it keeps off by within a bend of `k`, and most at
        // `s/2k`, where the charge of a bend reads it too.
        let steep = point(certified_lo(slope.abs()));
        let peak = if certified_lo(bend) > 0.0 {
            certified_lo(steep / (bend * Interval::integer(2)))
        } else {
            reach
        };
        let mut at = peak.min(reach);
        let keeps = certified_lo(steep * point(at) - bend * point(at).powi(2) - off);
        if keeps.partial_cmp(&near) != Some(core::cmp::Ordering::Greater) {
            return None;
        }
        let kept = certified_lo(point(keeps) - point(near));
        if kept > enough {
            return Some(WallLeft { along, off: kept });
        }
        let (frame, rate) = (&self.of.screw.frame, self.of.screw.rate());
        let spans = self.section_spans();
        for _ in 0..STEPS {
            let (x, y, h) = frame.local(from + dir * point(at));
            let (sin, cos) = (rate * h).sin_cos();
            let image = (x * cos + y * sin, y * cos - x * sin);
            let clear = point(off_wall(&spans, image, rate));
            let clear = certified_lo(clear * (Interval::one() - point(self.skew)) - off);
            if clear > enough {
                return Some(WallLeft { along, off: clear });
            }
            if clear.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) || at >= reach {
                return None;
            }
            at = (at + 0.9 * clear).min(reach);
        }
        None
    }

    /// Whether the section has a point at each turn from none to `past`, as
    /// `way` reads turns, on `over`, where it is `least` from the axis or more.
    /// It turns without a break between two of its points, so it has one at
    /// each angle between theirs.
    fn covers(
        &self,
        over: (f64, f64),
        (least, past): (f64, f64),
        way: impl Fn(C<Interval>) -> Interval,
    ) -> Option<bool> {
        let turn = |u: f64| Some(Turned::of(way(self.section_at(u)?.0), 0.0)?.nearest());
        let (one, other) = (turn(over.0)?, turn(over.1)?);
        let (low, high) = if one.mid <= other.mid {
            (one, other)
        } else {
            (other, one)
        };
        // It winds less than half a turn there, so the angles that it has are
        // those between the two and not the ones round the other way.
        let wound = winds(&self.section_spans(), over, point(least))?;
        let short = certified_hi(wound) < core::f64::consts::FRAC_PI_2;
        Some(short && low.to() <= 0.0 && past <= high.from())
    }

    /// The part of `over`, where the section only rises or only falls, that
    /// may be within `room` of `radius`, about `at`, which is.
    fn at_radius(&self, (over, at): ((f64, f64), f64), radius: f64, room: f64) -> (f64, f64) {
        let clear = |u: f64| self.off_radius(u, radius).0 > room;
        let toward = |mut out: f64| {
            // An end of the chart may be within the room itself.
            if !clear(out) {
                return out;
            }
            let mut at = at;
            for _ in 0..HALVINGS {
                let mid = geom_core::mid_param(out, at);
                if clear(mid) {
                    out = mid;
                } else {
                    at = mid;
                }
            }
            out
        };
        (toward(over.0), toward(over.1))
    }

    /// Whether `outward`, a normal of the wall at the point `at` of its column
    /// `u`, where its section rises with `u` or falls, points to the side that
    /// a turn about the axis leaves to.
    ///
    /// With `q' = r' + i·rα'` the section's derivative, outward and round, the
    /// chart's normal is `(rα', −r', rr'ω)`, outward, round and along the axis
    /// ([`super::super::screw`]), and it points the way of a turn where `r'` is
    /// negative.
    fn leans_ahead(
        &self,
        (u, rising): (f64, bool),
        at: C<Interval>,
        outward: Vec3<Interval>,
    ) -> Option<bool> {
        let (q, d) = self.section_at(u)?;
        let r = (q.0.powi(2) + q.1.powi(2)).sqrt();
        let (out, round) = mul(d, (q.0 / r, -q.1 / r));
        let normal = Vec3::new(round, -out, r * out * self.of.screw.rate());
        let frame = &self.of.screw.frame;
        let (x, y) = (outward.dot(frame.u_ref()), outward.dot(frame.v_ref()));
        let far = (at.0.powi(2) + at.1.powi(2)).sqrt();
        let (x, y) = mul((x, y), (at.0 / far, -at.1 / far));
        let leans = Vec3::new(x, y, outward.dot(frame.axis())).dot(normal);
        // The two normals are one line to within what the fit is off.
        let most = normal.norm() * outward.norm() / Interval::integer(2);
        let with = (certified_lo(leans - most) > 0.0)
            .then_some(true)
            .or((certified_hi(leans + most) < 0.0).then_some(false))?;
        Some(with != rising)
    }
}

/// The most that the section winds round the axis, in radians, over `(lo, hi)`
/// of the chart, where it is no nearer the axis than `least`.
fn winds(spans: &[SectionSpan], (lo, hi): (f64, f64), least: Interval) -> Option<Interval> {
    let fastest = (spans.iter())
        .filter_map(|span| span.between((lo, hi)))
        .map(|part| certified_hi(part.speed))
        .fold(0.0, max_bound);
    let long = point(fastest) * (point(hi) - point(lo));
    (certified_lo(least) > 0.0).then(|| long / least)
}

/// Below how far the wall over the section, turned at `rate` and without an
/// end, is from a point whose flat image is `q` (module docs).
fn off_wall(spans: &[SectionSpan], q: C<Interval>, rate: Interval) -> f64 {
    /// The wall over a part of a span, where it is `rise` along the axis from
    /// the point; and between what it is off.
    struct Near {
        span: usize,
        over: (Interval, Interval),
        rise: (f64, f64),
        least: f64,
        most: f64,
        /// Whether the part of the span holds it open more than the rise.
        by_span: bool,
    }
    let long = |z: C<Interval>| (z.0.powi(2) + z.1.powi(2)).sqrt();
    let round = long(q) * rate.abs();
    let read = |span: usize, over: (Interval, Interval), rise: (f64, f64)| {
        let (mid, reach) = spans[span].ball(over);
        let at = geom_core::mid_param(rise.0, rise.1);
        let half = (point(rise.1) - point(at)).max(point(at) - point(rise.0));
        let (sin, cos) = (rate * point(at)).sin_cos();
        let d = long(sub(mid, mul(q, (cos, -sin))));
        let none = Interval::zero();
        let apart = (d - point(reach) - round * half).max(none);
        let along = (point(at).abs() - half).max(none);
        Near {
            span,
            over,
            rise,
            least: certified_lo((along.powi(2) + apart.powi(2)).sqrt()),
            most: certified_hi((point(at).powi(2) + d.powi(2)).sqrt()),
            by_span: reach > certified_hi(half * (Interval::one() + round)),
        }
    };
    let whole = |rise: (f64, f64)| -> Vec<Near> {
        let parts = spans.iter().enumerate();
        parts.map(|(k, span)| read(k, span.ends(), rise)).collect()
    };
    let at_most = |parts: &[Near]| parts.iter().map(|p| p.most).fold(f64::INFINITY, f64::min);
    // Nothing farther along the axis than some point of the wall is off is
    // nearer than that point.
    let mut most = at_most(&whole((0.0, 0.0)));
    if !most.is_finite() {
        return 0.0;
    }
    let mut open = whole((-most, most));
    for _ in 0..PARTS_READ {
        let least = |k: &usize| open[*k].least;
        let Some(k) = (0..open.len()).min_by(|a, b| least(a).total_cmp(&least(b))) else {
            break;
        };
        if open[k].least >= 0.9 * most {
            break;
        }
        let part = open.swap_remove(k);
        let halves = if part.by_span {
            let mid = geom_core::mid_param(part.over.0, part.over.1);
            [(part.over.0, mid), (mid, part.over.1)].map(|over| read(part.span, over, part.rise))
        } else {
            let mid = geom_core::mid_param(part.rise.0, part.rise.1);
            [(part.rise.0, mid), (mid, part.rise.1)].map(|rise| read(part.span, part.over, rise))
        };
        for part in halves {
            most = most.min(part.most);
            // One that is farther than some point is, is not the nearest.
            if part.least <= most {
                open.push(part);
            }
        }
    }
    let least = open.iter().map(|p| p.least).fold(most, min_bound);
    if least.is_finite() {
        least.max(0.0)
    } else {
        0.0
    }
}
