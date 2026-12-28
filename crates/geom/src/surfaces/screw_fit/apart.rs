//! **Whether the stored walls of one screw meet**, near where their
//! sections do: along a strut that two of them share, and within one wall
//! between two points a little apart in its chart.
//!
//! How near the walls that the screw sweeps stand is read off their curves
//! (`topo::screw_turns`), and says nothing of two stored walls nearer than
//! they stray from those. What is read here is the stored nets themselves,
//! and nothing is conceded: two stored points are shown not to be one.
//!
//! # Two equal points stand at one place of the turn
//!
//! In the screw's frame a stored wall is `A(u, s) = (q(u)·e(s), ζ·s) + δ`:
//! the flat section `q` times the turn's spline `e`, the height linear in `s`,
//! and what the stored poles are off that product. `σ` is above `|δ_u|` and
//! `σ_s` above `|δ_s|` ([`ScrewNet`]'s slack), so the height of a column grows
//! by at least `ζ − σ_s` for each unit of `s`, whatever the turn: that is read,
//! and not assumed. No two whole turns stand at one height.
//!
//! **One wall.** Let `A(u, s) = A(u', s')` with `t = |u − u'|`. Going from
//! one to the other along `u` and then along `s`,
//!
//! ```text
//! ±t·(q̄·e(s) + δ̄) + (A(u', s) − A(u', s')) = 0
//! ```
//!
//! with `q̄` a mean of `q'` between `u` and `u'`. Along the axis that says
//! `|s − s'| ≤ tσ/(ζ − σ_s)`. Across it the second term is at most
//! `κ·|s − s'|`, for `κ` above how fast a column runs round the axis. So
//! `t·|q̄|·min|e| ≤ tσ·(1 + κ/(ζ − σ_s))`. Where a direction `w` has
//! `w·q' ≥ α` all the way from `u` to `u'`, the mean has it too, and
//!
//! ```text
//! α > σ·E,    E = (1 + κ/(ζ − σ_s)) / min|e|
//! ```
//!
//! leaves only `t = 0`, and then `s = s'`.
//!
//! **Two walls** that hold one strut, the same poles in both nets, so
//! that `A(0, s) = B(0, s) = K(s)`, where both sections are run from the strut.
//! Let `A(u, s) = B(u', s')`. By way of `K(s)` and `K(s')`,
//!
//! ```text
//! u·(ā·e(s) + δ̄) − u'·(b̄·e(s') + δ̄') + K(s) − K(s') = 0
//! ```
//!
//! The heights give `|s − s'| ≤ (uσ_A + u'σ_B)/(ζ − σ_s)`, and `e(s')` is
//! `e(s)·(1 + η)` for `|η| ≤ μ·|s − s'|` and `μ` above `|e'|/min|e|`. Where
//! `w·q_A' ≥ α` and `w·q_B' ≤ −β` over both stretches, along `w` what is
//! left is
//!
//! ```text
//! uα + u'β ≤ (uσ_A + u'σ_B)·( E + μ·far/(ζ − σ_s) )
//! ```
//!
//! for `far` above `u'·|b̄|`. So `α` and `β` above `σ_A` and `σ_B` times
//! that factor leave `u = u' = 0`, and then `s = s'`: a point of the strut. The
//! line through the joint square to `w`, turned by the screw, parts the two
//! walls, over the whole of it and in one read.

use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Interval, Real, SpanLocate, bracket_mid};

use super::measure::{at, derived};
use super::{C, DEGREE, ScrewNet, piece_series, point, points, scale, size, sub};

/// Into how many equal parts a span of the section is cut to read which way
/// it runs.
// work-bound: unspendable — every part is always read; the number is how close the ways' bounds stand
const PARTS: u32 = 8;

/// An end of a wall's section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionEnd {
    /// `u = 0`.
    Start,
    /// `u = 1`.
    Stop,
}

/// A part of the section, with an enclosure of the section's derivative over
/// it.
struct Way {
    over: (f64, f64),
    along: C<Interval>,
}

/// What a net's own errors make of a length along the section
/// (module docs).
struct Slack {
    /// `E`.
    each: Interval,
    /// `μ/(ζ − σ_s)`.
    turned: Interval,
}

impl ScrewNet {
    /// The section's parts in order, each with which way it runs there.
    fn ways(&self) -> Vec<Way> {
        let (p, knots) = (DEGREE, self.knots());
        let held = points(&knots);
        let mut out = Vec::new();
        for k in p..knots.len() - p - 1 {
            let mid = bracket_mid((knots[k], knots[k + 1]));
            let slope = derived(&piece_series(
                &held,
                k,
                &self.section[k - p..=k],
                point(mid),
            ));
            let step = (held[k + 1] - held[k]) / Interval::integer(PARTS);
            // A cut need not be exact: both parts beside it hold one number.
            let cut = |i: u32| match i {
                0 => knots[k],
                PARTS => knots[k + 1],
                _ => certified_lo(held[k] + step * Interval::integer(i)),
            };
            for i in 0..PARTS {
                let over = (cut(i), cut(i + 1));
                let x = Interval::from_bounds(over.0, over.1) - point(mid);
                out.push(Way {
                    over,
                    along: at(&slope, x),
                });
            }
        }
        out
    }

    /// [`Slack`], for columns no farther from the axis than `far`. `None`
    /// where the height of a column is not shown to grow with the turn, or the
    /// turn's spline to keep clear of the axis.
    fn errs(&self, far: f64) -> Option<Slack> {
        let turn = self.turn();
        let short = point(certified_lo(turn.square_range.sqrt()));
        let rises = point(certified_lo(self.climb().abs())) - point(self.slack.1);
        let clear = |x: Interval| certified_lo(x) > 0.0;
        if !(clear(short) && clear(rises)) {
            return None;
        }
        // `|e'| = |ē·e'|/|e|`.
        let swift = point(size(turn.turning_range)) / short;
        let round = point(far) * swift + point(self.slack.1);
        Some(Slack {
            each: (Interval::one() + round / rises) / short,
            turned: swift / short / rises,
        })
    }

    /// The most that the section stands from the axis: its poles' hull holds
    /// it.
    fn farthest(&self) -> f64 {
        super::max_size(&self.section)
    }

    /// **Whether no two points of the stored wall are one**, of those whose
    /// `u` are within `within` of each other, at any heights (module docs).
    /// `false` where that is not shown.
    #[must_use]
    pub fn one_to_one_within(&self, within: f64) -> bool {
        let Some(errs) = self.errs(self.farthest()) else {
            return false;
        };
        let asked = errs.each * point(self.slack.0);
        let ways = self.ways();
        // Two such points are both between a part's start and `within` past
        // its end, for the part that holds the lower.
        (0..ways.len()).all(|i| {
            let end = certified_hi(point(ways[i].over.1) + point(within));
            let held: Vec<_> = ways[i..]
                .iter()
                .take_while(|way| way.over.0 <= end)
                .map(|way| way.along)
                .collect();
            let Some(w) = direction(mean(&held)) else {
                return false;
            };
            runs(&held, w).is_some_and(|least| exceeds(least, asked))
        })
    }

    /// Whether every number that the net was read from is one number and no
    /// range: two that are equal are then the same.
    #[must_use]
    pub fn is_stated_in_points(&self) -> bool {
        let one = |x: Interval| x.point_value().is_some();
        let v = |v: geom_core::Vec3<Interval>| one(v.x) && one(v.y) && one(v.z);
        let (s, f) = (&self.of, &self.of.screw.frame);
        let o = f.origin();
        one(o.x)
            && one(o.y)
            && one(o.z)
            && v(f.axis())
            && v(f.u_ref())
            && v(f.v_ref())
            && one(s.screw.climb)
            && one(s.rise)
            && one(s.span.0)
            && one(s.span.1)
    }

    /// The curve and the screw that the wall is of, as enclosures.
    #[must_use]
    pub fn stated(&self) -> &super::SweptByScrew<Interval> {
        &self.of
    }

    /// **How far along each section the stored walls are shown to meet on the
    /// strut alone** (module docs), each from its own end that `ends` names,
    /// the longest of the few lengths tried, in the charts' `u`. The caller has
    /// read that the two nets hold one column of poles there, and that both
    /// are stated in points. `None` where none is shown, as for two sections
    /// that leave the joint one way.
    #[must_use]
    pub fn parted_from_strut(
        &self,
        other: &Self,
        ends: (SectionEnd, SectionEnd),
    ) -> Option<(f64, f64)> {
        if !self.one_turn_with(other) {
            return None;
        }
        let run = |net: &Self, end| {
            let mut ways = net.ways();
            if end == SectionEnd::Stop {
                ways.reverse();
                for way in &mut ways {
                    way.along = scale(way.along, Interval::integer(-1));
                }
            }
            ways
        };
        let (a, b) = (run(self, ends.0), run(other, ends.1));
        let joint = match ends.0 {
            SectionEnd::Start => self.section[0],
            SectionEnd::Stop => self.section[self.section.len() - 1],
        };
        let errs = self.errs(size(joint))?;
        let mut share = 1;
        loop {
            let (m, n) = (a.len().div_ceil(share), b.len().div_ceil(share));
            let (x, y): (Vec<_>, Vec<_>) = (
                a[..m].iter().map(|way| way.along).collect(),
                b[..n].iter().map(|way| way.along).collect(),
            );
            let length = |ways: &[Way]| match (ways.first(), ways.last()) {
                (Some(first), Some(last)) => {
                    let ends = [first.over.0, first.over.1, last.over.0, last.over.1];
                    ends.into_iter().fold(0.0, f64::max) - ends.into_iter().fold(1.0, f64::min)
                }
                _ => 0.0,
            };
            let lengths = (length(&a[..m]), length(&b[..n]));
            let shown = || {
                let (one, two) = (direction(mean(&x))?, direction(mean(&y))?);
                let w = direction(sub(one, two))?;
                let back = scale(w, Interval::integer(-1));
                let (alpha, beta) = (runs(&x, w)?, runs(&y, back)?);
                let far = super::max_size(&y);
                let each =
                    errs.each + errs.turned * point(far) * point(certified_hi(point(lengths.1)));
                (exceeds(alpha, each * point(self.slack.0))
                    && exceeds(beta, each * point(other.slack.0)))
                .then_some(())
            };
            if shown().is_some() {
                return Some(lengths);
            }
            if m == 1 && n == 1 {
                return None;
            }
            share *= 2;
        }
    }
}

/// The middle of what `ways` hold, as a point: a guide to a direction, and
/// no bound.
fn mean(ways: &[C<Interval>]) -> C<Interval> {
    ways.iter().fold(super::zero(), |sum, way| {
        let mid = |x: Interval| point(x.middle().unwrap_or(f64::NAN));
        super::add(sum, (mid(way.0), mid(way.1)))
    })
}

/// `z` of length one or a little less, or `None` where it has no direction to
/// speak of.
fn direction(z: C<Interval>) -> Option<C<Interval>> {
    let long = size(z);
    (long > 0.0 && long.is_finite()).then(|| scale(z, Interval::one() / point(long)))
}

/// The least that any of `ways` runs along `w`: what each mean of them does
/// at least. `None` where a number is not finite.
fn runs(ways: &[C<Interval>], w: C<Interval>) -> Option<f64> {
    let least = ways
        .iter()
        .map(|way| certified_lo(way.0 * w.0 + way.1 * w.1))
        .fold(f64::INFINITY, geom_core::interval::min_bound);
    least.is_finite().then_some(least)
}

fn exceeds(least: f64, asked: Interval) -> bool {
    least > 0.0 && least > certified_hi(asked)
}
