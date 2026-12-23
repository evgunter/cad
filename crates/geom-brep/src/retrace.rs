//! **A carrier does not come back to where it has been**: the reading of
//! how an edge's carrier runs that every kind of description passes.
//!
//! Limb 3's tubes hold a carrier to running their one arc once
//! (`crate::ssi::onward`), and ask this first, since it is quick. A pair's
//! incidence, a chart image and a shared row prove no tube, and incidence
//! alone is true of a carrier that runs past a point, backs up and goes
//! on. What is read here is the carrier,
//! against itself: at no two parameters `s < t` does the point at `t`
//! stand beside the point at `s` with the carrier having gone more than ε
//! past it in between.
//!
//! - **Beside:** within 2 ε, and square to the run at `s`, so that `s` is
//!   where the first pass comes nearest. The 2 ε is ε twice: incidence
//!   holds a point to within ε of the curve its surfaces share, on either
//!   side of it, so two points that stand for one point of that curve are
//!   at most 2 ε apart. A hairpin whose two legs pass within 2 ε of each
//!   other reads the same from the carrier alone, and is refused as one.
//! - **Past it:** how far back the point at `t` lies, along the run at
//!   `s`, from the farthest point reached between the two.
//!
//! So a reversal, a second turn round a loop, and a run past the
//! carrier's own start are one finding. A carrier whose ends meet comes
//! back to its start, and stopping there is no finding: only what runs
//! past the start is.
//!
//! The proof is a subdivision. A stretch whose steps all lie within 45°
//! of one direction never turns back on itself, and one no wider than ε
//! falls back by no more. Two stretches farther apart than 2 ε are not
//! beside each other. A step is the difference of two consecutive
//! control points, and a rational curve's tangent is a positive
//! combination of its steps, so the steps say where a stretch runs. They
//! are read to rounding: a step whose enclosure holds zero has no
//! direction, and is no motion.

use std::collections::VecDeque;

use geom::{Curve3, NurbsCurve3};
use geom_core::interval::certification::Certification;
use geom_core::interval::{dot, norm_sq};
use geom_core::{Band, CertifiedBounds, Interval};

use crate::descent::Work;
use crate::ssi::onward::{Channels, high, low, middle};

/// How a carrier's two ends are read against each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ends {
    /// As any other two stretches.
    Read,
    /// Not at all, the last stretch that runs one way against the first:
    /// another reading holds them. A tube reads the carrier against its
    /// start (`crate::ssi::onward`), and tells two legs that meet at a node
    /// at a narrow angle from one leg run twice. A row's certificate
    /// compares the carrier parameter by parameter with a row run at one
    /// rate, so its last stretch does not lie along its first, and two
    /// ends that meet at a sharp corner are a corner of the row's.
    Held,
}

/// The halvings one carrier's reading may take.
const HALVINGS: usize = 1 << 12;

/// Whether `carrier` comes back over `params` to where it has been
/// (module docs): `Err` with how far it surely falls back at the first
/// place found, `None` where the budget ends before either answer is
/// proved. A carrier of any kind but a spline runs one way by its form,
/// its span a turn at most (the certificate's own span check).
///
/// # Errors
///
/// As above.
// bounds: lane-split — M7-8's 2026-09-02 amendment, the lane split as a BOUND: the lane's reading
// of how a carrier runs, over its enclosed net
pub(crate) fn comes_back<T: CertifiedBounds>(
    carrier: &Curve3<T>,
    params: (T, T),
    ends: Ends,
    band: Band,
) -> Result<(), Option<f64>> {
    let Curve3::Nurbs(net) = carrier else {
        return Ok(());
    };
    let spans = net_spans(net).ok_or(None)?;
    let (Some(first), Some(last)) = (spans.first(), spans.last()) else {
        return Err(None);
    };
    let (from, to) = (params.0.ends().ok_or(None)?, params.1.ends().ok_or(None)?);
    let window = (from.lo().max(first.span.0), to.hi().min(last.span.1));
    let run = Run {
        spans: &spans,
        start: window.0,
        end: window.1,
        ends,
        reach: 2.0 * band.zero(),
        eps: band.zero(),
    };
    run.read(window)
}

/// The spans of `net`. `None` where a row does not read.
// bounds: lane-split — M7-8's 2026-09-02 amendment, the lane split as a BOUND: a carrier's
// enclosed net, read into its Bernstein rows
pub(crate) fn net_spans<T: CertifiedBounds>(net: &NurbsCurve3<T>) -> Option<Vec<Channels<3>>> {
    Channels::of(
        net.knots_f64_interim(),
        &net.certified_coords(),
        net.weights_f64_interim(),
    )
}

type Point = [Interval; 3];

fn point(x: f64) -> Interval {
    <Interval as Certification>::point(x)
}

fn less(a: &Point, b: &Point) -> Point {
    core::array::from_fn(|k| a[k] - b[k])
}

/// The box of `points`, not empty.
fn hull(points: &[Point]) -> Point {
    points[1..].iter().fold(points[0], |h, p| {
        core::array::from_fn(|k| Interval::hull(h[k], p[k]))
    })
}

/// The directions `points` step in, each a unit vector. `None` where a
/// step does not read.
fn steps(points: &[Point]) -> Option<Vec<Point>> {
    let mut out = Vec::new();
    for w in points.windows(2) {
        let d = less(&w[1], &w[0]);
        if !d.iter().all(|c| c.is_certified()) {
            return None;
        }
        if d.iter().all(|c| low(*c) <= 0.0 && high(*c) >= 0.0) {
            continue;
        }
        let mid = d.map(middle);
        let length = mid.iter().map(|m| m.powi(2)).sum::<f64>().sqrt();
        out.push(mid.map(|m| point(m / length)));
    }
    Some(out)
}

/// Whether `points` step one way ([`one_way`]).
fn runs_one_way(points: &[Point]) -> bool {
    steps(points).is_some_and(|s| one_way(&s).is_some())
}

/// The least cosine between any of `steps` and their middle direction,
/// where all lie within 45° of it: no two are more than a right angle
/// apart, so the stretch never turns back on itself.
fn one_way(steps: &[Point]) -> Option<f64> {
    if steps.is_empty() {
        return Some(1.0);
    }
    let sum = steps.iter().fold([point(0.0); 3], |s, d| {
        core::array::from_fn(|k| s[k] + d[k])
    });
    let length = Certification::sqrt(norm_sq(&sum));
    if low(length) <= 0.0 {
        return None;
    }
    let least = steps
        .iter()
        .map(|d| low(dot(d, &sum) / length))
        .fold(1.0, f64::min);
    (least >= core::f64::consts::FRAC_1_SQRT_2).then_some(least)
}

/// The values of `points` along `d`: the least and the greatest.
fn along(points: &[Point], d: &Point) -> (f64, f64) {
    points
        .iter()
        .map(|p| dot(p, d))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(low(v)), hi.max(high(v)))
        })
}

/// What is left to read of a carrier: a stretch against itself, or a
/// later stretch against an earlier.
enum Reading {
    Alone((f64, f64)),
    Pair((f64, f64), (f64, f64)),
}

/// A carrier's reading: its spans, its ends' parameters, and ε.
struct Run<'a> {
    spans: &'a [Channels<3>],
    start: f64,
    end: f64,
    ends: Ends,
    /// How far apart two points that stand for one can be.
    reach: f64,
    eps: f64,
}

impl Run<'_> {
    /// The control points of the carrier over `part`, in order.
    fn points(&self, part: (f64, f64)) -> Result<Vec<Point>, Option<f64>> {
        let mut out = Vec::new();
        for (s, part) in crate::ssi::onward::parts(self.spans, part) {
            out.extend(s.points(part).ok_or(None)?);
        }
        if out.is_empty() { Err(None) } else { Ok(out) }
    }

    /// Two halves of `part`: at the middle knot it holds, or else at its
    /// middle.
    fn halves(&self, part: (f64, f64), work: &mut Work) -> Result<[(f64, f64); 2], Option<f64>> {
        let inside: Vec<f64> = self
            .spans
            .iter()
            .map(|s| s.span.0)
            .filter(|t| part.0 < *t && *t < part.1)
            .collect();
        let mid = inside
            .get(inside.len() / 2)
            .copied()
            .unwrap_or_else(|| geom::mid_param(part.0, part.1));
        if !(part.0 < mid && mid < part.1 && work.admits(1)) {
            return Err(None);
        }
        work.spend(1);
        Ok([(part.0, mid), (mid, part.1)])
    }

    /// Whether the carrier over `part` goes one way or stays within ε.
    fn stays(&self, points: &[Point]) -> bool {
        runs_one_way(points) || {
            let h = hull(points);
            let wide = Certification::sqrt(norm_sq(&h.map(|c| point(high(c)) - point(low(c)))));
            high(wide) <= self.eps
        }
    }

    /// The reading of the carrier over `window`: breadth first, so that a
    /// fall that is surely past ε is found beside a pair whose fall is ε to
    /// the last bit, which no halving decides.
    fn read(&self, window: (f64, f64)) -> Result<(), Option<f64>> {
        let mut work = Work::new(HALVINGS);
        let mut open = VecDeque::from([Reading::Alone(window)]);
        while let Some(next) = open.pop_front() {
            match next {
                Reading::Alone(part) => {
                    if !self.stays(&self.points(part)?) {
                        let [a, b] = self.halves(part, &mut work)?;
                        open.extend([Reading::Alone(a), Reading::Alone(b), Reading::Pair(a, b)]);
                    }
                }
                Reading::Pair(p, q) => open.extend(self.apart(p, q, &mut work)?),
            }
        }
        Ok(())
    }

    /// Whether `q` stands farther from `p` than the reach across `p`'s
    /// run: read square to its chord, where two legs side by side have no
    /// width, toward the middle of `q`.
    fn clear(&self, p: &[Point], q: &[Point]) -> bool {
        let mid = |x: &Point| x.map(middle);
        let sub = |a: [f64; 3], b: [f64; 3]| core::array::from_fn::<f64, 3, _>(|k| a[k] - b[k]);
        let dots = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| a[k] * b[k]).sum::<f64>();
        let from = mid(&p[0]);
        let chord = sub(mid(&p[p.len() - 1]), from);
        let off = sub(mid(&q[q.len() / 2]), from);
        let share = dots(off, chord) / dots(chord, chord);
        let across: [f64; 3] = core::array::from_fn(|k| off[k] - share * chord[k]);
        let length = dots(across, across).sqrt();
        if !(length.is_finite() && length > 0.0) {
            return false;
        }
        // Any direction separates; this one is a unit vector to rounding,
        // so its own length is divided out.
        let d = across.map(|c| point(c / length));
        let gap = point(along(q, &d).0) - point(along(p, &d).1);
        low(gap / Certification::sqrt(norm_sq(&d))) > self.reach
    }

    /// The reading of the later stretch `q` against the earlier `p`: what
    /// is left to read of the two, nothing where they are read.
    fn apart(
        &self,
        p: (f64, f64),
        q: (f64, f64),
        work: &mut Work,
    ) -> Result<Vec<Reading>, Option<f64>> {
        let (ps, qs) = (self.points(p)?, self.points(q)?);
        let (ph, qh) = (hull(&ps), hull(&qs));
        let between = Certification::sqrt(norm_sq(&less(&qh, &ph)));
        if low(between) > self.reach || self.clear(&ps, &qs) {
            return Ok(Vec::new());
        }
        let whole = self.points((p.0, q.1))?;
        if self.stays(&whole) {
            return Ok(Vec::new());
        }
        let heads = steps(&ps).ok_or(None)?;
        let cone = one_way(&heads).filter(|_| !heads.is_empty());
        if let Some(cosine) = cone {
            // Square to no direction the first pass runs in: not beside.
            let off = less(&qh, &ph);
            let reads: Vec<Interval> = heads.iter().map(|d| dot(&off, d)).collect();
            if reads.iter().all(|r| low(*r) > 0.0) || reads.iter().all(|r| high(*r) < 0.0) {
                return Ok(Vec::new());
            }
            // The first pass runs in a positive combination of `heads`, no
            // shorter than the cosine, so along it `q` falls back by no
            // more than the most along any of them over that.
            let mut fall = 0.0_f64;
            let mut past = 0.0_f64;
            let origin = self.at(self.start)?;
            for d in &heads {
                let q = along(&qs, d);
                let over = |from: f64, to: f64| high((point(to) - point(from)) / point(cosine));
                fall = fall.max(over(q.0, along(&whole, d).1));
                past = past.max(over(along(&[origin], d).0, q.1));
            }
            if fall <= self.eps {
                return Ok(Vec::new());
            }
            // The first pass runs on from the start, which `q` does not
            // pass: the carrier's ends meet.
            let leads = runs_one_way(&self.points((self.start, p.1))?);
            if leads && past <= self.eps {
                return Ok(Vec::new());
            }
            let closes =
                self.ends == Ends::Held && leads && runs_one_way(&self.points((q.0, self.end))?);
            if closes {
                return Ok(Vec::new());
            }
            if let Some(by) = self.surely(p, q, &heads, leads)? {
                return Err(Some(by));
            }
        }
        // The wider of the two is halved.
        let wide = |h: &Point| high(norm_sq(&h.map(|c| point(high(c)) - point(low(c)))));
        if wide(&ph) >= wide(&qh) {
            let [a, b] = self.halves(p, work)?;
            Ok(vec![Reading::Pair(a, q), Reading::Pair(b, q)])
        } else {
            let [a, b] = self.halves(q, work)?;
            Ok(vec![Reading::Pair(p, a), Reading::Pair(p, b)])
        }
    }

    /// How far the carrier surely falls back at one point of `q`, the one
    /// square to the run at the middle of `p`; `None` where that point
    /// proves nothing. `heads` are the directions `p` steps in, and
    /// `leads` says that the carrier runs one way from its start to the
    /// end of `p`, where only what runs past the start is a finding.
    fn surely(
        &self,
        p: (f64, f64),
        q: (f64, f64),
        heads: &[Point],
        leads: bool,
    ) -> Result<Option<f64>, Option<f64>> {
        let s = geom::mid_param(p.0, p.1);
        let here = self.at(s)?;
        let sum = heads.iter().fold([point(0.0); 3], |a, d| {
            core::array::from_fn(|k| a[k] + d[k])
        });
        let ahead = |t: f64| -> Result<f64, Option<f64>> {
            Ok(middle(dot(&less(&self.at(t)?, &here), &sum)))
        };
        // Where `q` crosses the plane square to `p` at its middle, by
        // halving. Any `t` this lands on is read below as what it is.
        let (mut near, mut far) = q;
        if (ahead(near)? > 0.0) == (ahead(far)? > 0.0) {
            return Ok(None);
        }
        let sign = ahead(near)? > 0.0;
        loop {
            let mid = geom::mid_param(near, far);
            if !(near < mid && mid < far) {
                break;
            }
            if (ahead(mid)? > 0.0) == sign {
                near = mid;
            } else {
                far = mid;
            }
        }
        let there = self.at(near)?;
        if high(Certification::sqrt(norm_sq(&less(&there, &here)))) > self.reach {
            return Ok(None);
        }
        let reached = self.reached(s, near)?;
        let origin = self.at(self.start)?;
        let (mut by, mut past) = (f64::INFINITY, f64::INFINITY);
        for d in heads {
            let t = dot(&there, d);
            let top = reached.iter().map(|r| low(dot(r, d) - t));
            by = by.min(top.fold(f64::NEG_INFINITY, f64::max));
            past = past.min(low(t - dot(&origin, d)));
        }
        Ok((by > self.eps && (!leads || past > self.eps)).then_some(by))
    }

    /// Points the carrier stands at between `from` and `to`: both, the
    /// middle, and every knot.
    fn reached(&self, from: f64, to: f64) -> Result<Vec<Point>, Option<f64>> {
        let knots = self.spans.iter().map(|s| s.span.0);
        [from, geom::mid_param(from, to), to]
            .into_iter()
            .chain(knots.filter(|t| from < *t && *t < to))
            .map(|t| self.at(t))
            .collect()
    }

    /// The carrier's point at `t`.
    fn at(&self, t: f64) -> Result<Point, Option<f64>> {
        let s = self
            .spans
            .iter()
            .find(|s| s.span.0 <= t && t <= s.span.1)
            .ok_or(None)?;
        s.at(t).ok_or(None)
    }
}
