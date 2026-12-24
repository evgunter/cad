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
//! - **second order**: `φ` is the quadratic of Bernstein coefficients
//!   `(sa, c, sb)`, with `sa` and `sb` the feet of the piece's ends and `c`
//!   chosen so that its middle's foot is passed through, held between the
//!   two. Where `D` is `C¹` with a bounded second derivative, it stands off
//!   its own chord by at most `(b − a)²/8 · sup |D″|`, so
//!   `|D| ≤ max(|D(a)|, |D(b)|) + (b − a)²/8 · sup |D″|`, where
//!   `D″ = P″ − B″(φ)·φ′² − B′(φ)·φ″` is enclosed over the piece. Where the
//!   two curves run together the middles of `D″`'s terms cancel and what is
//!   left is the enclosures' width, itself of the order of the piece, so
//!   the excess falls as the cube of the piece. Not read where `B` has a
//!   crease strictly inside `φ`'s range, where `D′` may jump;
//! - **first order**: `|P(m) − B(sm)| + (b − a)/2 · sup |P′|`, `m` the
//!   piece's middle and `sm` its foot. It asks nothing of `B`, so it is
//!   what closes on a crease of `B`, or on the start of a closed one.
//!
//! **The refinement.** The piece of greatest bound is halved until that
//! bound is within the slack of the greatest distance the same piece shows
//! at its ends and middle, or the budget is spent. The bound over the trim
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

/// The share of a distance its bound may exceed it by, where that is more
/// than the caller's resolution.
const RELATIVE: f64 = 1.0 / 64.0;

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

/// The slack a bound settles within, for the distance `seen`.
fn slack(seen: f64, resolution: f64) -> f64 {
    resolution.max(seen * RELATIVE)
}

/// **The certified sup of the distance of `printed` over `(t0, t1)` from
/// the locus of `built`** (module docs), settled within `resolution` or
/// [`RELATIVE`] of what it bounds.
pub(crate) fn stand_off(
    (printed, (t0, t1)): (&Curve3<f64>, (f64, f64)),
    built: &Curve3<f64>,
    resolution: f64,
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
        let read = |settled| StandOff {
            sup: top.sup,
            seen: top.seen,
            settled,
        };
        if top.sup <= top.seen + slack(top.seen, resolution) {
            return read(true);
        }
        let ((a, b), m) = (top.over, top.mid);
        if heap.len() >= PIECES || !(a < m && m < b) {
            return read(false);
        }
        let [sa, sm, sb] = top.feet;
        let grown = slack(top.seen, resolution) + top.seen;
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
        let first = run.map_or(f64::INFINITY, |(speed, _)| {
            let reach = half * Interval::point(norm_sup(&speed.to_array()));
            add_up(at_m, certified_hi(reach))
        });
        let second = run
            .and_then(|(_, bend)| self.bend(bend, over, [sa, sm, sb]))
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

    /// The sup of `|D″|` over the piece (module docs), from the printed
    /// carrier's second derivative `bend` there; `None` where the built
    /// carrier has a crease inside `φ`'s range or no enclosure over it.
    fn bend(&self, bend: Vec3<Interval>, (a, b): (f64, f64), feet: [f64; 3]) -> Option<f64> {
        let [sa, sm, sb] = feet;
        let (lo, hi) = (sa.min(sb), sa.max(sb));
        if !(lo.is_finite() && hi.is_finite()) || self.creases.iter().any(|&c| lo < c && c < hi) {
            return None;
        }
        if lo == hi {
            return Some(norm_sup(&bend.to_array()));
        }
        let c = (2.0 * sm - (sa + sb) / 2.0).clamp(lo, hi);
        let iv = Interval::point;
        let span = iv(b) - iv(a);
        let two = iv(2.0);
        // φ′ runs between its Bernstein coefficients, and φ″ is constant.
        let (up, down) = ((iv(c) - iv(sa)) * two / span, (iv(sb) - iv(c)) * two / span);
        let (rate, turn) = (Interval::hull(up, down), (down - up) / span);
        let (along, curved) = rates(&self.built_in, (lo, hi))?;
        let off = bend - curved * rate.sqr() - along * turn;
        Some(norm_sup(&off.to_array()))
    }
}

/// The first and second derivatives of `curve` over `lo..hi`, enclosed.
/// `None` where a spline reads no enclosure there.
fn rates(
    curve: &Curve3<Interval>,
    (lo, hi): (f64, f64),
) -> Option<(Vec3<Interval>, Vec3<Interval>)> {
    match curve {
        Curve3::Nurbs(n) => Some((n.span_deriv(lo, hi)?, n.span_deriv2(lo, hi)?)),
        Curve3::Periodic(_) => None,
        Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
            let t = Interval::from_bounds(lo, hi);
            Some((curve.deriv(t), curve.deriv2(t)))
        }
    }
}

/// Of two parameters of `built`, the one whose point is nearer `p`.
fn nearer(built: &Curve3<f64>, p: Point3<f64>, [x, y]: [f64; 2]) -> f64 {
    if built.eval(y).distance(p) < built.eval(x).distance(p) {
        y
    } else {
        x
    }
}

/// `p`'s foot on `built`, searched over the whole of it.
fn foot_on(built: &Curve3<f64>, p: Point3<f64>, near: f64) -> f64 {
    let seed = match built {
        Curve3::Nurbs(n) => n.project(p).best.map(|f| f.t),
        _ => built.param_near(p, near),
    };
    foot_from(built, p, seed.unwrap_or(near))
}

/// `p`'s foot on `built` from the guess `near`, checked against
/// [`foot_on`]'s where it stands farther than `grown`.
fn foot_near(built: &Curve3<f64>, p: Point3<f64>, near: f64, grown: f64) -> f64 {
    let foot = foot_from(built, p, near);
    if built.eval(foot).distance(p) <= grown {
        return foot;
    }
    nearer(built, p, [foot, foot_on(built, p, near)])
}

/// `foot`, or, where it is one end of a spline that closes on itself, the
/// other end if that is nearer the parameter `near`: the two name one point.
fn beside(built: &Curve3<f64>, near: f64, foot: f64) -> f64 {
    let Curve3::Nurbs(n) = built else {
        return foot;
    };
    let (lo, hi) = n.domain();
    let other = if foot == lo {
        hi
    } else if foot == hi {
        lo
    } else {
        return foot;
    };
    let closes = n.eval(lo).distance(n.eval(hi)) <= CLOSES;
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

    const FINE: f64 = 1e-9;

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

    /// The farthest of 2001 points of the trim from `built`, each at the
    /// nearest of its searched foot and 4001 stations.
    fn dense((printed, (t0, t1)): (&Curve3<f64>, (f64, f64)), built: &Curve3<f64>) -> f64 {
        let (lo, hi) = match built {
            Curve3::Nurbs(n) => n.domain(),
            _ => (0.0, TAU),
        };
        let stations: Vec<f64> = (0..=4000)
            .map(|k| lo + (hi - lo) * f64::from(k) / 4000.0)
            .collect();
        (0..=2000)
            .map(|k| printed.eval(t0 + (t1 - t0) * f64::from(k) / 2000.0))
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
            read.sup >= truth * (1.0 - 1e-9),
            "{what}: sound: {:e} < {truth:e}",
            read.sup
        );
        assert!(
            read.sup <= truth * (1.0 + 2.0 * RELATIVE) + 2.0 * FINE,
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
        let bulge = |t: f64| 2e-5 * (4.0 * (t - trim.0)).sin().powi(2);
        let mut built = conics().to_vec();
        built.push(("spline", cubic(|t| built[1].1.eval(t), (0.0, 4.0), 100)));
        for (what, on) in &built {
            let up = |t: f64| on.eval(t) + Vec3::new(0.0, 0.0, bulge(t));
            let printed = cubic(up, trim, 64);
            let sup = held(what, (&printed, trim), on);
            assert!(sup > 1e-5, "{what}: the bulge shows: {sup:e}");
            let still = cubic(|t| on.eval(t), trim, 64);
            let sup = held(what, (&still, trim), on);
            assert!(sup < 2e-7, "{what}: no bulge: {sup:e}");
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
        let across = held("seam", (&ellipse, (-1.0, 1.0)), &loops);
        assert!(across < 1e-6, "the spline's own error: {across:e}");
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
        held("corner", (&bent, (0.25, 1.75)), &bent);
        held("arc", (&conics()[0].1, (0.0, PI / 2.0)), &bent);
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
