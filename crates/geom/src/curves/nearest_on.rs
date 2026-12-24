//! **The nearest point of a curve, by proof** ([`NearestOn`]): a point's
//! distance from the whole of a curve, or from a window of it, enclosed
//! from both sides, with the parameter of a point at the upper end.
//!
//! A search alone bounds a distance from above: whatever point of the curve
//! it stops at, a nearer one may lie elsewhere. Here every stretch of the
//! curve is held in a tube, and a stretch is left unread only where its tube
//! lies farther off than the best point found.
//!
//! **The tube.** The stretch over `[u₀, u₁]` lies within `δ` of the chord
//! between its ends:
//!
//! - a knot span whole or in part: `δ` is the farthest of the span's
//!   controls from the chord, whose hull holds the span at positive weights;
//! - a halved stretch, and a stretch of a conic or a spiric:
//!   `δ = (u₁ − u₀)²/8 · sup |C″|` over it, so a tube thins as the square of
//!   its length;
//! - two neighbouring stretches: the greater of their `δ`, and the distance
//!   of their common end from the chord across both, since a chord's
//!   distance from another is greatest at an end.
//!
//! **The lower bound.** A stretch stands at least the chord's distance less
//! `δ` from `p`, the bound that a cover reads a held arc's pieces by too
//! (`cover::tube_nearest`), outward at [`Interval`].
//!
//! The stretches are read nearest first, from a tree over the knot spans,
//! halved only where a reading needs it, and kept for the next point.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use geom_core::interval::{add_up, certified_hi, certified_lo, middle_of, norm_sup};
use geom_core::scalar_map::Included as _;
use geom_core::work::Counter;
use geom_core::{Interval, Point3, Real as _, Vec3};

use crate::cover::{Site, tube_nearest};
use crate::curves::{Curve3, SpanDers};

/// How many equal stretches a conic's or a spiric's turn starts as: enough
/// that no chord of one spans its own centre, few enough to read all.
const TURN_PIECES: u32 = 8;

/// How many Newton steps a foot takes from its seed: a seed in a tube a
/// reading has narrowed to doubles its digits a step, so six exhaust an
/// `f64`; a worse one is read again from a nearer stretch.
const FOOT_STEPS: usize = 6;

/// The share of the distance itself a reading may leave between its two
/// bounds, where that is more than the caller's `within`.
const SHARE: f64 = 1.0 / 128.0;

/// What a halving costs, in tubes read: the two enclosures of `C″` it
/// takes, and its halves' own tubes.
const HALVING: usize = 34;

/// **A curve's first three derivatives over a parameter range**, enclosed.
#[derive(Clone, Copy, Debug)]
pub struct RatesOver {
    /// `C′`.
    pub first: Vec3<Interval>,
    /// `C″`.
    pub second: Vec3<Interval>,
    /// `C‴`; `None` on a spiric, whose third derivative has no closed form
    /// here.
    pub third: Option<Vec3<Interval>>,
}

/// **A curve at the certified scalar, read for its derivatives over
/// ranges.**
pub struct RatedCurve {
    curve: Curve3<Interval>,
    /// A spline's own reader.
    spans: Option<SpanDers>,
}

impl RatedCurve {
    /// `curve`, included.
    #[must_use]
    pub fn of(curve: &Curve3<f64>) -> Self {
        let curve = curve.included::<Interval>();
        let spans = match &curve {
            Curve3::Nurbs(n) => Some(SpanDers::of(n.as_ref().clone())),
            _ => None,
        };
        Self { curve, spans }
    }

    /// The curve.
    #[must_use]
    pub fn curve(&self) -> &Curve3<Interval> {
        &self.curve
    }

    /// Its derivatives over `lo..hi`. `None` where a spline reads no
    /// enclosure there ([`SpanDers::over`]), and on a periodic loop, which is
    /// read on its base turn.
    pub fn over(&mut self, (lo, hi): (f64, f64)) -> Option<RatesOver> {
        let curve = &self.curve;
        let t = Interval::from_bounds(lo, hi);
        let third = match curve {
            Curve3::Nurbs(_) => {
                let [first, second, third] = self.spans.as_mut()?.over(lo, hi)?;
                return Some(RatesOver {
                    first,
                    second,
                    third: Some(third),
                });
            }
            Curve3::Periodic(_) => return None,
            Curve3::Line(_) => Some(Vec3::zero()),
            // `P + P″` is a conic's centre, so `P‴ = −P′`.
            Curve3::Circle(_) | Curve3::Ellipse(_) => Some(-curve.deriv(t)),
            Curve3::Spiric { .. } => None,
        };
        Some(RatesOver {
            first: curve.deriv(t),
            second: curve.deriv2(t),
            third,
        })
    }
}

/// **A point's distance from a curve** ([`NearestOn::nearest`]).
#[derive(Clone, Copy, Debug)]
pub struct NearestFound {
    /// The parameter of the nearest point found.
    pub t: f64,
    /// Its distance (metres), an upper bound on the point's distance.
    pub upper: f64,
    /// A certified lower bound on the distance from every point of the curve
    /// read (its window, where it has one); zero proves nothing.
    pub lower: f64,
    /// Whether the work allowed ran out before the two bounds met.
    pub ran_out: bool,
}

/// A stretch of the curve and its tube.
struct Stretch {
    over: (f64, f64),
    ends: [Point3<Interval>; 2],
    /// The tube's radius (metres); infinite where none is certified.
    radius: f64,
    /// Whether the radius is [`NearestOn::bulge`]'s, which bounds how far a
    /// point lies from the chord's own at its parameter and not from the
    /// chord alone.
    timed: bool,
    halves: Option<[usize; 2]>,
}

/// **A curve read for its nearest points** (module docs).
pub struct NearestOn {
    curve: Curve3<f64>,
    held: RatedCurve,
    /// The parameters read; `None` for a whole line.
    window: Option<(f64, f64)>,
    /// Whether the window is a closed curve's whole turn, whose parameters
    /// name points past it too.
    turn: Option<f64>,
    stretches: Vec<Stretch>,
    root: usize,
}

impl NearestOn {
    /// The whole of `curve`. A periodic loop is read on its base turn's
    /// clamped spline, whose parameters it answers.
    #[must_use]
    pub fn whole(curve: &Curve3<f64>) -> Self {
        let curve = match curve {
            Curve3::Periodic(p) => Curve3::Nurbs(std::sync::Arc::new(p.whole_loop().clone())),
            other => other.clone(),
        };
        let (window, turn) = match (&curve, curve.period()) {
            (Curve3::Nurbs(n), _) => (Some(n.domain()), None),
            // The turn's `f64` length falls short of it.
            (_, Some(p)) => (Some((0.0, p.length().next_up())), Some(p.length())),
            (_, None) => (None, None),
        };
        Self::read(curve, window, turn)
    }

    /// `curve` over `[t0, t1]` alone, held to a spline's domain.
    #[must_use]
    pub fn over(curve: &Curve3<f64>, (t0, t1): (f64, f64)) -> Self {
        let window = match curve {
            Curve3::Nurbs(n) => {
                let (lo, hi) = n.domain();
                (t0.clamp(lo, hi), t1.clamp(lo, hi))
            }
            _ => (t0, t1),
        };
        Self::read(curve.clone(), Some(window), None)
    }

    fn read(curve: Curve3<f64>, window: Option<(f64, f64)>, turn: Option<f64>) -> Self {
        let mut read = Self {
            held: RatedCurve::of(&curve),
            curve,
            window,
            turn,
            stretches: Vec::new(),
            root: 0,
        };
        let Some((lo, hi)) = window else {
            return read;
        };
        let mut row: Vec<usize> = match &read.curve {
            Curve3::Nurbs(n) => {
                let mut cuts = vec![lo];
                cuts.extend(n.knot_values().breakpoints().filter(|&k| lo < k && k < hi));
                cuts.push(hi);
                cuts.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()
            }
            Curve3::Line(_) => vec![(lo, hi)],
            _ => {
                let at = |k: u32| {
                    if k == TURN_PIECES {
                        hi
                    } else {
                        lo + (hi - lo) * (f64::from(k) / f64::from(TURN_PIECES))
                    }
                };
                (0..TURN_PIECES).map(|k| (at(k), at(k + 1))).collect()
            }
        }
        .into_iter()
        .map(|over| read.first(over))
        .collect();
        while row.len() > 1 {
            row = row
                .chunks(2)
                .map(|pair| match *pair {
                    [a, b] => read.joined(a, b),
                    _ => pair[0],
                })
                .collect();
        }
        read.root = row[0];
        read
    }

    /// The curve the parameters are of.
    #[must_use]
    pub fn curve(&self) -> &Curve3<f64> {
        &self.curve
    }

    /// The curve at the certified scalar, and its derivatives over ranges.
    pub fn held(&mut self) -> &mut RatedCurve {
        &mut self.held
    }

    /// **`p`'s distance from the curve, from both sides.** The bounds hold
    /// always, and meet within `within` metres or a small share of the
    /// distance, with two exceptions:
    ///
    /// - `work` runs out first ([`NearestFound::ran_out`]). It counts tubes
    ///   read, and is the caller's: one counter over many readings is one
    ///   allowance for all of them. The point answered is then the best found
    ///   so far, which may be the guess's own foot;
    /// - `within` is finer than the enclosures of the curve's own points, or
    ///   than its parameter divides: the tube left there is the bound.
    ///
    /// `near` is a guess at the foot: the point found from it is
    /// the answer where no other is nearer by more than that, so a reader
    /// stepping along one curve stays on one stretch of the other.
    pub fn nearest(
        &mut self,
        p: Point3<Interval>,
        near: Option<f64>,
        within: f64,
        work: &mut Counter,
    ) -> NearestFound {
        let at = p.map(middle_of);
        let Some((lo, _)) = self.window else {
            return self.on_line(p, at);
        };
        let mut best = self.foot_from(at, near.unwrap_or(lo));
        let slack = |d: f64| within.max(d * SHARE);
        let mut unread = f64::INFINITY;
        let mut ran_out = false;
        work.spend(1);
        let mut heap = BinaryHeap::from([Reverse(Tube(self.off(self.root, p), self.root))]);
        let lower = loop {
            let Some(Reverse(Tube(off, k))) = heap.pop() else {
                break unread;
            };
            // A point that is no number has no nearest to search for.
            if !best.1.is_finite() || off >= best.1 - slack(best.1) {
                break off.min(unread);
            }
            // The most a round costs, so no round passes what is allowed.
            if !work.admits(HALVING) {
                ran_out = true;
                break off.min(unread);
            }
            let halves = match self.stretches[k].halves {
                Some(halves) => {
                    work.spend(halves.len());
                    halves
                }
                None => {
                    let seed = self.seed(k, at);
                    if self.curve.eval(seed).distance(at) < best.1 {
                        let foot = self.foot_from(at, seed);
                        if foot.1 < best.1 {
                            best = foot;
                        }
                    }
                    work.spend(HALVING);
                    let halves = (!self.fine(k)).then(|| self.halved(k)).flatten();
                    match halves {
                        Some(halves) => halves,
                        // No halving tells more: the tube is the bound.
                        None => {
                            unread = unread.min(off);
                            continue;
                        }
                    }
                }
            };
            for half in halves {
                let off = self.off(half, p);
                if off < best.1 {
                    heap.push(Reverse(Tube(off, half)));
                } else {
                    unread = unread.min(off);
                }
            }
        };
        // A closed curve's parameter is named beside the guess.
        if let (Some(turn), Some(near)) = (self.turn, near) {
            best.0 += ((near - best.0) / turn).round() * turn;
        }
        NearestFound {
            t: best.0,
            upper: self.apart(p, best.0),
            lower,
            ran_out,
        }
    }

    /// The distance of `p` from the curve's point at `t`, from above.
    #[must_use]
    pub fn apart(&self, p: Point3<Interval>, t: f64) -> f64 {
        norm_sup(&(p - self.held.curve().eval(point(t))).to_array())
    }

    /// `p`'s foot by Newton from `seed`, held to the window, and its
    /// distance: the nearest iterate, a point of the curve and no more.
    #[must_use]
    pub fn foot_from(&self, p: Point3<f64>, seed: f64) -> (f64, f64) {
        let held = |t: f64| match (self.window, self.turn) {
            (Some((lo, hi)), None) => t.clamp(lo, hi),
            _ => t,
        };
        let mut at = held(seed);
        let mut best = (at, f64::INFINITY);
        for _ in 0..=FOOT_STEPS {
            let (q, d1) = self.curve.ders1(at);
            let off = q - p;
            let far = off.norm();
            if far < best.1 {
                best = (at, far);
            }
            let speed = d1.dot(d1);
            let slope = speed + off.dot(self.curve.deriv2(at));
            // Past a centre of curvature Newton climbs: the first-order step.
            let next = held(at - off.dot(d1) / if slope > 0.0 { slope } else { speed });
            if next.is_nan() || next == at {
                break;
            }
            at = next;
        }
        best
    }

    /// The whole line's: its one foot, and the distance's two ends.
    fn on_line(&self, p: Point3<Interval>, at: Point3<f64>) -> NearestFound {
        let (Curve3::Line(line), Curve3::Line(held)) = (&self.curve, self.held.curve()) else {
            unreachable!("a line alone has no window");
        };
        let off = held.distance(p);
        NearestFound {
            t: line.param(at),
            upper: certified_hi(off),
            lower: certified_lo(off).max(0.0),
            ran_out: false,
        }
    }

    /// A first stretch: part of one knot span, or a piece of a turn.
    fn first(&mut self, over: (f64, f64)) -> usize {
        let ends = [over.0, over.1].map(|t| self.held.curve().eval(point(t)));
        let radius = match (&self.curve, self.held.curve()) {
            (Curve3::Line(_), _) => 0.0,
            (Curve3::Nurbs(n), Curve3::Nurbs(held)) => {
                // The span that starts at the stretch's start, or holds it:
                // a middle may round up to the next span's start.
                match n.span_at(over.0) {
                    Some(span) => held.control()[span.window()]
                        .iter()
                        .map(|&c| off_chord(c, ends))
                        .fold(0.0, geom_core::interval::max_bound),
                    None => f64::INFINITY,
                }
            }
            _ => self.bulge(over),
        };
        self.push(over, ends, (radius, false), None)
    }

    /// The stretch across two neighbours.
    fn joined(&mut self, a: usize, b: usize) -> usize {
        let (x, y) = (&self.stretches[a], &self.stretches[b]);
        let ends = [x.ends[0], y.ends[1]];
        let radius = add_up(x.radius.max(y.radius), off_chord(x.ends[1], ends));
        let over = (x.over.0, y.over.1);
        self.push(over, ends, (radius, false), Some([a, b]))
    }

    /// Whether a stretch's tube is no thicker than the enclosures of its own
    /// ends: its halves' would be as wide, and the point it was seeded at is
    /// as near as any of it.
    fn fine(&self, k: usize) -> bool {
        let Stretch {
            ends,
            radius,
            timed,
            ..
        } = &self.stretches[k];
        let wide = |x: Interval| certified_hi(x) - certified_lo(x);
        *timed
            && ends
                .iter()
                .flat_map(|e| e.to_array())
                .any(|x| *radius <= wide(x))
    }

    /// The two halves of a stretch; `None` where its middle is an end.
    fn halved(&mut self, k: usize) -> Option<[usize; 2]> {
        let (a, b) = self.stretches[k].over;
        let m = crate::mid_param(a, b);
        if !(a < m && m < b) {
            return None;
        }
        let [from, to] = self.stretches[k].ends;
        let mid = self.held.curve().eval(point(m));
        let halves = [((a, m), [from, mid]), ((m, b), [mid, to])].map(|(over, ends)| {
            let radius = match self.curve {
                Curve3::Line(_) => 0.0,
                _ => self.bulge(over),
            };
            self.push(over, ends, (radius, true), None)
        });
        self.stretches[k].halves = Some(halves);
        Some(halves)
    }

    /// `(b − a)²/8 · sup |C″|` over a stretch inside one knot span.
    fn bulge(&mut self, (a, b): (f64, f64)) -> f64 {
        let Some(rates) = self.held.over((a, b)) else {
            return f64::INFINITY;
        };
        let span = point(b) - point(a);
        let sup = point(norm_sup(&rates.second.to_array()));
        let bulge = certified_hi(span.powi(2) * sup / point(8.0));
        if bulge.is_nan() { f64::INFINITY } else { bulge }
    }

    fn push(
        &mut self,
        over: (f64, f64),
        ends: [Point3<Interval>; 2],
        (radius, timed): (f64, bool),
        halves: Option<[usize; 2]>,
    ) -> usize {
        self.stretches.push(Stretch {
            over,
            ends,
            radius: if radius.is_nan() {
                f64::INFINITY
            } else {
                radius
            },
            timed,
            halves,
        });
        self.stretches.len() - 1
    }

    /// The parameter of a stretch at the share of its chord nearest `p`.
    fn seed(&self, k: usize, p: Point3<f64>) -> f64 {
        let Stretch { over, ends, .. } = &self.stretches[k];
        over.0 + (over.1 - over.0) * share(p, ends.map(|e| e.map(middle_of)))
    }

    /// The least distance of a stretch's tube from `p`, from below: zero
    /// inside it, and where nothing is certified.
    fn off(&self, k: usize, p: Point3<Interval>) -> f64 {
        let Stretch { ends, radius, .. } = &self.stretches[k];
        if radius.is_infinite() {
            return 0.0;
        }
        let [a, b] = *ends;
        let near = certified_lo(tube_nearest((a, b), point(*radius), &Site::Point(p)));
        if near > 0.0 {
            return near;
        }
        // A chord no longer than its ends are known to has no foot to read:
        // no point of it is farther from an end than its length.
        let from_end = (p - a).norm() - (b - a).norm() - point(*radius);
        certified_lo(from_end).max(0.0)
    }
}

/// A stretch by its tube's least distance, the least first; equal ones by
/// their place, so the readings are one order.
struct Tube(f64, usize);

impl Ord for Tube {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0).then(self.1.cmp(&other.1))
    }
}
impl PartialOrd for Tube {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Tube {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Tube {}

/// The exact `x`.
fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// Where along the chord `[a, b]` its point nearest `p` lies, `0` to `1`.
fn share(p: Point3<f64>, [a, b]: [Point3<f64>; 2]) -> f64 {
    let along = b - a;
    let share = (p - a).dot(along) / along.dot(along);
    if share.is_nan() {
        0.0
    } else {
        share.clamp(0.0, 1.0)
    }
}

/// The distance of `p` from the chord between `ends`, from above: from the
/// chord's point nearest it as `f64` finds that.
fn off_chord(p: Point3<Interval>, ends: [Point3<Interval>; 2]) -> f64 {
    let at = share(p.map(middle_of), ends.map(|e| e.map(middle_of)));
    let on = ends[0] + (ends[1] - ends[0]) * point(at);
    norm_sup(&(p - on).to_array())
}
