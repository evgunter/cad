//! **How far one curve stands off another over a trim**: a certified
//! upper bound on `sup dist(P(t), B)`, `t` over the trim `[t0, t1]` of the
//! carrier `P` and `B` the whole locus of a second carrier, for every pair
//! of kinds ([`stand_off`]). No sample is read as a bound.
//!
//! **The bound on one piece.** Take a piece `[a, b]` of the trim that
//! holds no knot of `P` inside it, and any map `φ` from it into `B`'s
//! parameters. `dist(P(t), B) ≤ |D(t)|` for `D(t) = P(t) − B(φ(t))`,
//! whatever `φ` is: a poor `φ` costs width and never soundness. Two
//! bounds on `|D|` are read and the lesser is kept:
//!
//! - **by the curves' derivatives**: `φ` is a cubic, its values at the
//!   piece's ends their feet and its slopes there the rates the foot moves
//!   at, its inner Bernstein coefficients held between the two feet. Where
//!   `D` is `C¹` with a bounded second derivative it stands off its own
//!   chord by at most `(b − a)²/8 · sup |D″|`, so
//!   `|D| ≤ max(|D(a)|, |D(b)|) + (b − a)²/8 · sup |D″|`. `D″` is enclosed
//!   over the piece, and also read at its middle, with `D‴` enclosed over
//!   the piece, as `|D″| ≤ |D″(m)| + (b − a)/2 · sup |D‴|`. Where the two
//!   curves run together, `D″(m)` and the middle of `D‴`'s enclosure are
//!   both small and what is left is that enclosure's width, itself of the
//!   order of the piece: the excess falls as its fourth power. Neither is
//!   read where `B` has a crease strictly inside `φ`'s range, where `D′`
//!   may jump, nor the middle's reading where it has any knot there, where
//!   `D″` may;
//! - **first order**: `|P(m) − B(sm)| + (b − a)/2 · sup |P′|`, `m` the
//!   piece's middle and `sm` its foot. It asks nothing of `B`, so it is
//!   what closes on a crease of `B`, or on the start of a closed one.
//!
//! **The refinement.** The piece of greatest bound is halved until that
//! bound is within a small slack of the greatest distance the same piece
//! shows at its ends and middle ([`settles`]), or the budget is spent. The bound over the trim
//! is the greatest piece's at either end: a spent budget leaves a looser
//! bound, which [`StandOff::settled`] reports, and never a sample.
//!
//! The feet are searched at `f64` and certify nothing: each only names a
//! parameter of `B`. Every term of the two bounds is outward at
//! [`Interval`], the carriers entering by the inclusion.

// The `!(a > b)` forms are deliberate, NaN-catching negations.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::collections::BinaryHeap;

use geom::{Curve3, NurbsCurve3};
use geom_core::interval::certification::Certification as _;
use geom_core::interval::{add_up, certified_hi, max_bound, norm_sup};
use geom_core::scalar_map::Included as _;
use geom_core::{Interval, Point3, Vec3};

/// The most pieces one reading cuts its trim into.
const PIECES: usize = 4096;

/// The share of the band's zero a bound inside it settles within.
const INSIDE: f64 = 1.0 / 8.0;

/// The share of the band's zero, or of the distance seen where that is
/// more, a bound past the zero settles within: finer, since the reading
/// turns on it.
const PAST: f64 = 1.0 / 64.0;

/// How far apart (metres) a spline's two ends are tried as one foot: a
/// guess about which parameter to name, charged in the bound like any foot.
const CLOSES: f64 = 1e-9;

/// How many Newton steps a foot takes from its seed.
const FOOT_STEPS: usize = 6;

/// **What [`stand_off`] read.**
#[derive(Clone, Copy, Debug)]
pub(crate) struct StandOff {
    /// The certified bound (metres), settled or not; infinite where none
    /// was certified.
    pub(crate) sup: f64,
    /// The greatest distance to `B` found at a point of the piece that
    /// carries the bound: read at a searched foot, a witness and no bound.
    pub(crate) seen: f64,
    /// Whether `sup` came within the slack of `seen`. Where it did not, a
    /// large `sup` says nothing of how far the curve stands off.
    pub(crate) settled: bool,
}

/// Whether the bound `sup` is settled at `zero` for the distance `seen`.
fn settles(sup: f64, seen: f64, zero: f64) -> bool {
    let slack = if sup <= zero {
        zero * INSIDE
    } else {
        zero.max(seen) * PAST
    };
    sup <= seen + slack
}

/// **The certified sup of the distance of `printed` over `(t0, t1)` from
/// the locus of `built`** (module docs), settled at a band's `zero`
/// ([`settles`]).
pub(crate) fn stand_off(
    (printed, (t0, t1)): (&Curve3<f64>, (f64, f64)),
    built: &Curve3<f64>,
    zero: f64,
) -> StandOff {
    let refused = StandOff {
        sup: f64::INFINITY,
        seen: f64::NAN,
        settled: false,
    };
    // A periodic loop's locus is its base turn's.
    let whole;
    let built = match built {
        Curve3::Periodic(p) => {
            whole = Curve3::Nurbs(std::sync::Arc::new(p.whole_loop().clone()));
            &whole
        }
        other => other,
    };
    if !(t0 < t1) || !t0.is_finite() || !t1.is_finite() {
        return refused;
    }
    let pair = Pair {
        printed,
        built,
        printed_in: printed.included::<Interval>(),
        built_in: built.included::<Interval>(),
        creases: match built {
            Curve3::Nurbs(n) => n.knot_values().crease_values(),
            _ => Vec::new(),
        },
        knots: match built {
            Curve3::Nurbs(n) => n.knot_values().breakpoints().collect(),
            _ => Vec::new(),
        },
    };
    let mut cuts = vec![t0];
    if let Curve3::Nurbs(n) = printed {
        cuts.extend(n.knot_values().breakpoints().filter(|&k| t0 < k && k < t1));
    }
    cuts.push(t1);
    let mut heap: BinaryHeap<Piece> = cuts
        .windows(2)
        .map(|w| pair.piece((w[0], w[1]), None))
        .collect();
    loop {
        let Some(top) = heap.peek() else {
            return refused;
        };
        // A piece's own feet lie on one stretch of the built carrier, so at
        // the start of a closed one they can stand farther off than the
        // carrier does: a bound settles only on feet searched over it all.
        if settles(top.sup, top.seen, zero) {
            let seen = pair.seen(top);
            if settles(top.sup, seen, zero) {
                return StandOff {
                    sup: top.sup,
                    seen,
                    settled: true,
                };
            }
        }
        let ((a, b), m) = (top.over, top.mid);
        if heap.len() >= PIECES || !(a < m && m < b) {
            return StandOff {
                sup: top.sup,
                seen: pair.seen(top),
                settled: false,
            };
        }
        let [sa, sm, sb] = top.feet;
        let grown = top.seen + zero;
        heap.pop();
        heap.push(pair.piece((a, m), Some(((sa + sm) / 2.0, grown))));
        heap.push(pair.piece((m, b), Some(((sm + sb) / 2.0, grown))));
    }
}

/// One piece of the trim, its feet and its bound; ordered by the bound.
struct Piece {
    over: (f64, f64),
    mid: f64,
    /// The feet of its start, middle and end on the built carrier.
    feet: [f64; 3],
    /// The certified bound over it: never NaN.
    sup: f64,
    /// The greatest distance to those feet.
    seen: f64,
}

impl PartialEq for Piece {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Piece {}

impl PartialOrd for Piece {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Piece {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        // Equal bounds go by place, so the refinement is one order.
        self.sup
            .total_cmp(&other.sup)
            .then(other.over.0.total_cmp(&self.over.0))
    }
}

/// The two carriers, at `f64` for the feet and included for the bounds.
struct Pair<'a> {
    printed: &'a Curve3<f64>,
    built: &'a Curve3<f64>,
    printed_in: Curve3<Interval>,
    built_in: Curve3<Interval>,
    /// The parameters at which the built carrier's derivative may jump.
    creases: Vec<f64>,
    /// The parameters at which any of its derivatives may jump.
    knots: Vec<f64>,
}

impl Pair<'_> {
    /// The piece `over` of the trim. `seed` is its middle's foot as its
    /// parent guesses it, with the distance past which a foot found from a
    /// guess is checked against a search of the whole carrier; `None`
    /// searches.
    fn piece(&self, over: (f64, f64), seed: Option<(f64, f64)>) -> Piece {
        let (a, b) = over;
        let mid = geom::mid_param(a, b);
        let [pa, pm, pb] = [a, mid, b].map(|t| self.printed.eval(t));
        let sm = match seed {
            Some((near, grown)) => foot_near(self.built, pm, near, grown),
            None => foot_on(self.built, pm, 0.0),
        };
        let grown = seed.map_or(0.0, |(_, grown)| grown);
        let end = |p| beside(self.built, sm, foot_near(self.built, p, sm, grown));
        let (sa, sb) = (end(pa), end(pb));
        let apart = |t: f64, s: f64| {
            let (p, q) = (
                self.printed_in.eval(Interval::point(t)),
                self.built_in.eval(Interval::point(s)),
            );
            norm_sup(&(p - q).to_array())
        };
        let (at_a, at_m, at_b) = (apart(a, sa), apart(mid, sm), apart(b, sb));
        let half = (Interval::point(b) - Interval::point(a)) / Interval::point(2.0);
        let run = rates(&self.printed_in, over);
        let first = run.as_ref().map_or(f64::INFINITY, |run| {
            let reach = half * Interval::point(norm_sup(&run.first.to_array()));
            add_up(at_m, certified_hi(reach))
        });
        let second =
            run.and_then(|run| self.bend(&run, over, (sa, sb)))
                .map_or(f64::INFINITY, |sup| {
                    let excess = half.sqr() / Interval::point(2.0) * Interval::point(sup);
                    add_up(max_bound(at_a, at_b), certified_hi(excess))
                });
        // Each bound holds alone, so a refused one leaves the other.
        let sup = [first, second]
            .into_iter()
            .filter(|x| !x.is_nan())
            .fold(f64::INFINITY, f64::min);
        Piece {
            over,
            mid,
            feet: [sa, sm, sb],
            sup,
            seen: max_bound(max_bound(at_a, at_m), at_b),
        }
    }

    /// The greatest distance of the piece's ends and middle from the built
    /// carrier, each at the nearer of its foot in the piece and its foot
    /// searched over the whole carrier.
    fn seen(&self, piece: &Piece) -> f64 {
        let (a, b) = piece.over;
        [a, piece.mid, b]
            .into_iter()
            .zip(piece.feet)
            .map(|(t, foot)| {
                let p = self.printed.eval(t);
                let foot = nearer(self.built, p, [foot, foot_on(self.built, p, foot)]);
                self.built.eval(foot).distance(p)
            })
            .fold(0.0, max_bound)
    }

    /// The sup of `|D″|` over the piece (module docs), from the printed
    /// carrier's derivatives `run` there and the feet of its ends; `None`
    /// where the built carrier has a crease inside `φ`'s range or no
    /// enclosure over it.
    fn bend(&self, run: &Rates, (a, b): (f64, f64), (sa, sb): (f64, f64)) -> Option<f64> {
        let (lo, hi) = (sa.min(sb), sa.max(sb));
        if !(lo.is_finite() && hi.is_finite()) || self.creases.iter().any(|&c| lo < c && c < hi) {
            return None;
        }
        if lo == hi {
            return Some(norm_sup(&run.second.to_array()));
        }
        let phi = Cubic::through([(a, sa), (b, sb)], [self.rate(a, sa), self.rate(b, sb)]);
        let built = rates(&self.built_in, (lo, hi))?;
        let off = run.second - built.second * phi.first.sqr() - built.first * phi.second;
        let direct = norm_sup(&off.to_array());
        let smooth = !self.knots.iter().any(|&k| lo < k && k < hi);
        let (Some(p3), Some(b3), true) = (run.third, built.third, smooth) else {
            return Some(direct);
        };
        let turn = p3
            - b3 * phi.first.powi(3)
            - built.second * (phi.first * phi.second * Interval::point(3.0))
            - built.first * phi.third;
        let m = Interval::point(phi.mid);
        let [at, rate, bend] = phi.at_mid;
        let middle = self.printed_in.deriv2(m)
            - self.built_in.deriv2(at) * rate.sqr()
            - self.built_in.deriv(at) * bend;
        let reach = phi.half * Interval::point(norm_sup(&turn.to_array()));
        let centred = add_up(norm_sup(&middle.to_array()), certified_hi(reach));
        // Each holds alone, so a refused one leaves the other.
        Some(if centred < direct { centred } else { direct })
    }

    /// The rate `ds/dt` at which the foot `s` of the printed point at `t`
    /// moves, by its first-order equation: a guess, as the feet are.
    fn rate(&self, t: f64, s: f64) -> f64 {
        let (p, along) = self.printed.ders1(t);
        let (q, tangent) = self.built.ders1(s);
        along.dot(tangent) / (tangent.dot(tangent) - (p - q).dot(self.built.deriv2(s)))
    }
}

/// The cubic `φ` over a piece (module docs): its derivatives enclosed over
/// the piece, and its value and first two at the middle parameter `mid`.
struct Cubic {
    first: Interval,
    second: Interval,
    third: Interval,
    mid: f64,
    half: Interval,
    at_mid: [Interval; 3],
}

impl Cubic {
    /// The cubic through two `(parameter, foot)` ends at the given slopes,
    /// its Bernstein coefficients held between the two feet. The
    /// coefficients are `f64`, and everything read of the cubic they name
    /// is outward.
    fn through([(a, sa), (b, sb)]: [(f64, f64); 2], [ra, rb]: [f64; 2]) -> Self {
        let iv = Interval::point;
        let (lo, hi) = (sa.min(sb), sa.max(sb));
        let held = |x: f64, or: f64| if x.is_nan() { or } else { x.clamp(lo, hi) };
        let arm = (b - a) / 3.0;
        let s = [sa, held(sa + ra * arm, sa), held(sb - rb * arm, sb), sb].map(iv);
        let span = iv(b) - iv(a);
        let d1 = [s[1] - s[0], s[2] - s[1], s[3] - s[2]].map(|d| d * iv(3.0) / span);
        let d2 = [d1[1] - d1[0], d1[2] - d1[1]].map(|d| d * iv(2.0) / span);
        // At the parameter `mid`, by de Casteljau.
        let mid = geom::mid_param(a, b);
        let w = (iv(mid) - iv(a)) / span;
        let step = |x: Interval, y: Interval| x + (y - x) * w;
        let [p, q, r] = [step(s[0], s[1]), step(s[1], s[2]), step(s[2], s[3])];
        let at = step(step(p, q), step(q, r));
        let rate = step(step(d1[0], d1[1]), step(d1[1], d1[2]));
        Self {
            first: Interval::hull(Interval::hull(d1[0], d1[1]), d1[2]),
            second: Interval::hull(d2[0], d2[1]),
            third: (d2[1] - d2[0]) / span,
            mid,
            half: Interval::hull(iv(mid) - iv(a), iv(b) - iv(mid)),
            at_mid: [at, rate, step(d2[0], d2[1])],
        }
    }
}

/// A carrier's derivatives over a parameter range, enclosed.
struct Rates {
    first: Vec3<Interval>,
    second: Vec3<Interval>,
    /// `None` on a spiric, whose third derivative has no closed form here.
    third: Option<Vec3<Interval>>,
}

/// [`Rates`] of `curve` over `lo..hi`. `None` where a spline reads no
/// enclosure there.
fn rates(curve: &Curve3<Interval>, (lo, hi): (f64, f64)) -> Option<Rates> {
    let t = Interval::from_bounds(lo, hi);
    let third = match curve {
        Curve3::Nurbs(n) => {
            let [first, second, third] = n.span_ders3(lo, hi)?;
            return Some(Rates {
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
    Some(Rates {
        first: curve.deriv(t),
        second: curve.deriv2(t),
        third,
    })
}

/// Of two parameters of `built`, the one whose point is nearer `p`.
fn nearer(built: &Curve3<f64>, p: Point3<f64>, [x, y]: [f64; 2]) -> f64 {
    if built.eval(y).distance(p) < built.eval(x).distance(p) {
        y
    } else {
        x
    }
}

/// `p`'s foot on `built`, searched over the whole of it: on a spline, from
/// the projection's own seeds and from each end, since a closed one's two
/// ends are one point and a search from either never crosses it.
fn foot_on(built: &Curve3<f64>, p: Point3<f64>, near: f64) -> f64 {
    let Curve3::Nurbs(n) = built else {
        return foot_from(built, p, built.param_near(p, near).unwrap_or(near));
    };
    let (lo, hi) = n.domain();
    [Some(hi), n.project(p).best.map(|f| f.t)]
        .into_iter()
        .flatten()
        .fold(foot_from(built, p, lo), |best, seed| {
            nearer(built, p, [best, foot_from(built, p, seed)])
        })
}

/// `p`'s foot on `built` from the guess `near`: a search held at an end of
/// a spline is taken up from the other end, which on a closed one is the
/// same point, and one that stops farther than `grown` is checked against
/// [`foot_on`].
fn foot_near(built: &Curve3<f64>, p: Point3<f64>, near: f64, grown: f64) -> f64 {
    let mut foot = foot_from(built, p, near);
    if let Some(other) = other_end(built, foot) {
        foot = nearer(built, p, [foot, foot_from(built, p, other)]);
    }
    if built.eval(foot).distance(p) <= grown {
        return foot;
    }
    nearer(built, p, [foot, foot_on(built, p, near)])
}

/// The other end of a spline's domain, where `t` is one end of it.
fn other_end(built: &Curve3<f64>, t: f64) -> Option<f64> {
    let Curve3::Nurbs(n) = built else {
        return None;
    };
    let (lo, hi) = n.domain();
    if t == lo {
        Some(hi)
    } else if t == hi {
        Some(lo)
    } else {
        None
    }
}

/// `foot`, or, where it is one end of a spline that closes on itself, the
/// other end if that is nearer the parameter `near`: the two name one point.
fn beside(built: &Curve3<f64>, near: f64, foot: f64) -> f64 {
    let Some(other) = other_end(built, foot) else {
        return foot;
    };
    let closes = built.eval(foot).distance(built.eval(other)) <= CLOSES;
    if closes && (other - near).abs() < (foot - near).abs() {
        other
    } else {
        foot
    }
}

/// `p`'s foot on `built` by Newton from `seed`, held to a spline's domain:
/// the nearest iterate.
fn foot_from(built: &Curve3<f64>, p: Point3<f64>, seed: f64) -> f64 {
    let held = |t: f64| match built {
        Curve3::Nurbs(n) => clamped(n, t),
        _ => t,
    };
    let mut at = held(seed);
    let mut best = at;
    for _ in 0..FOOT_STEPS {
        let (q, d1) = built.ders1(at);
        let off = q - p;
        let slope = d1.dot(d1) + off.dot(built.deriv2(at));
        // Past a centre of curvature Newton climbs: the first-order step.
        let slope = if slope > 0.0 { slope } else { d1.dot(d1) };
        let next = held(at - off.dot(d1) / slope);
        if !next.is_finite() || next == at {
            break;
        }
        at = next;
        best = nearer(built, p, [best, at]);
    }
    best
}

/// `t` held to the spline's domain.
fn clamped(n: &NurbsCurve3<f64>, t: f64) -> f64 {
    let (lo, hi) = n.domain();
    t.clamp(lo, hi)
}

/// The bound against the distance read densely off the printed carrier:
/// never below it, and within its slack of it, on every pair of kinds.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use core::f64::consts::{PI, TAU};
    use geom_core::Size;
    use geom_core::spline::KnotVector;

    const FINE: f64 = 1e-5;

    fn conics() -> [(&'static str, Curve3<f64>); 3] {
        let (c, x, z) = (
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let size = Size::fixture;
        [
            ("circle", Curve3::circle(c, z, size(1.0), x)),
            (
                "ellipse",
                Curve3::ellipse(c, z, size(2.0), size(1.0), x).unwrap(),
            ),
            (
                "spiric",
                Curve3::Spiric {
                    frame: geom::Frame::new(c, z, x),
                    ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                    offset: 0.5,
                },
            ),
        ]
    }

    /// The cubic through `at(t)` with its derivative at `spans + 1` even
    /// stations of `[t0, t1]`, `C¹` on double knots.
    fn cubic(at: impl Fn(f64) -> Point3<f64>, (t0, t1): (f64, f64), spans: u32) -> Curve3<f64> {
        let h = (t1 - t0) / f64::from(spans);
        let slope = |t: f64| (at(t + 1e-5) - at(t - 1e-5)) * (1.0 / 2e-5);
        let (mut control, mut knots) = (Vec::new(), vec![t0; 4]);
        for k in 0..=spans {
            let t = t0 + h * f64::from(k);
            let arm = slope(t) * (h / 3.0);
            if k > 0 {
                control.push(at(t) - arm);
            } else {
                control.push(at(t));
            }
            if k < spans {
                control.push(at(t) + arm);
            } else {
                control.push(at(t));
            }
            if k > 0 && k < spans {
                knots.extend([t; 2]);
            }
        }
        knots.extend([t1; 4]);
        let weights = vec![1.0; control.len()];
        Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(KnotVector::clamped(knots, 3).unwrap(), control, weights).unwrap(),
        ))
    }

    /// The farthest of 101 points of the trim from `built`, each at its foot
    /// from the nearest of 41 stations.
    fn dense((printed, (t0, t1)): (&Curve3<f64>, (f64, f64)), built: &Curve3<f64>) -> f64 {
        let (lo, hi) = match built {
            Curve3::Nurbs(n) => n.domain(),
            _ => (0.0, TAU),
        };
        let stations: Vec<f64> = (0..=40)
            .map(|k| lo + (hi - lo) * f64::from(k) / 40.0)
            .collect();
        (0..=100)
            .map(|k| printed.eval(t0 + (t1 - t0) * f64::from(k) / 100.0))
            .map(|p| {
                let near = stations
                    .iter()
                    .copied()
                    .min_by(|a, b| {
                        let far = |s: f64| built.eval(s).distance(p);
                        far(*a).total_cmp(&far(*b))
                    })
                    .unwrap();
                built.eval(foot_from(built, p, near)).distance(p)
            })
            .fold(0.0, f64::max)
    }

    fn held(what: &str, printed: (&Curve3<f64>, (f64, f64)), built: &Curve3<f64>) -> f64 {
        let read = stand_off(printed, built, FINE);
        let truth = dense(printed, built);
        assert!(read.settled, "{what}: settled: {read:?}");
        assert!(
            read.sup >= truth * (1.0 - 1e-9) - 1e-15,
            "{what}: sound: {:e} < {truth:e}",
            read.sup
        );
        assert!(
            read.sup <= truth * (1.0 + 2.0 * PAST) + FINE,
            "{what}: tight: {:e} vs {truth:e}",
            read.sup
        );
        read.sup
    }

    /// **A bulge that vanishes at the ends, the quarters and the middle of
    /// the trim is measured**, on every kind of built carrier, whichever
    /// spline it is printed as.
    #[test]
    fn a_bulge_between_the_stations_is_measured_on_every_kind() {
        let trim = (0.3, 0.3 + PI);
        let bulge = |t: f64| 1e-4 * (4.0 * (t - trim.0)).sin().powi(2);
        let mut built = conics().to_vec();
        built.push(("spline", cubic(|t| built[1].1.eval(t), (0.0, 4.0), 100)));
        for (what, on) in &built {
            let up = |t: f64| on.eval(t) + Vec3::new(0.0, 0.0, bulge(t));
            let printed = cubic(up, trim, 32);
            let sup = held(what, (&printed, trim), on);
            assert!(sup > 5e-5, "{what}: the bulge shows: {sup:e}");
            let still = cubic(|t| on.eval(t), trim, 32);
            let sup = held(what, (&still, trim), on);
            assert!(sup < 3e-6, "{what}: no bulge: {sup:e}");
        }
    }

    /// **The parameter decides nothing**: a re-timed copy, a copy run back
    /// and a trim across the start of a closed built spline read zero to
    /// the resolution.
    #[test]
    fn a_retimed_reversed_or_seam_crossing_copy_reads_nothing_between() {
        let ellipse = conics()[1].1.clone();
        let loops = cubic(|t| ellipse.eval(t), (0.0, TAU), 64);
        for (what, at, trim) in [
            ("back", (|t: f64| 4.0 - t) as fn(f64) -> f64, (1.0, 3.0)),
            ("timed", |t| t + 0.3 * (t * t), (0.2, 1.5)),
        ] {
            let copy = cubic(|t| ellipse.eval(at(t)), trim, 64);
            held(what, (&copy, trim), &ellipse);
        }
        // Trims that end a little past the start of the loop, where a
        // search held to one side of it stops at the start, `past` off.
        let zero = 1e-5;
        for past in [6e-6, 4e-5, 1.0] {
            let across = stand_off((&ellipse, (-0.3, past)), &loops, zero);
            assert!(
                across.settled && across.sup <= 5e-7 + zero * INSIDE,
                "{past}: {across:?}"
            );
        }
    }

    /// **A crease of the built carrier closes by the first-order bound**:
    /// an arc over a corner, and the corner itself.
    #[test]
    fn a_crease_of_the_built_carrier_is_settled() {
        let bent = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 2.0], 1).unwrap(),
            vec![
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            vec![1.0; 3],
        )
        .unwrap();
        let bent = Curve3::Nurbs(std::sync::Arc::new(bent));
        let own = stand_off((&bent, (0.25, 1.75)), &bent, FINE);
        assert!(own.settled && own.sup <= FINE * INSIDE, "{own:?}");
        // The arc's nearer side is `min(x, y)` off, farthest at its middle.
        let arc = stand_off((&conics()[0].1, (0.0, PI / 2.0)), &bent, FINE);
        let truth = core::f64::consts::FRAC_1_SQRT_2;
        assert!(
            arc.settled && arc.sup >= truth && arc.sup <= truth * (1.0 + 2.0 * PAST),
            "{arc:?}"
        );
    }

    /// **A spent budget is a looser bound that says so, never a sample.**
    #[test]
    fn a_reading_the_budget_does_not_settle_still_bounds() {
        let ellipse = conics()[1].1.clone();
        let printed = cubic(|t| ellipse.eval(t), (0.0, 3.0), 16);
        let read = stand_off((&printed, (0.0, 3.0)), &ellipse, 1e-18);
        let truth = dense((&printed, (0.0, 3.0)), &ellipse);
        assert!(read.sup >= truth && read.sup.is_finite(), "{read:?}");
        let refused = stand_off((&printed, (0.0, f64::NAN)), &ellipse, FINE);
        assert!(!refused.settled && refused.sup.is_infinite(), "{refused:?}");
    }
}
