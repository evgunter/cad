//! **How far one curve stands off another over a trim**: a certified
//! upper bound on `sup dist(P(t), B)`, `t` over the trim `[t0, t1]` of the
//! carrier `P` and `B` a second carrier, whole or over a window, for every
//! pair of kinds ([`stand_off`]); and a certified lower bound beside it, the
//! proof that `P` stands off at all. No sample is read as either.
//!
//! **The lower bound** is a distance some printed point is proved to have
//! from every point of `B` ([`geom::NearestOn`]). It is all that says a
//! printed curve misses: a distance to a point of `B` that a search found
//! says only that it stands no farther.
//!
//! **The upper bound on one piece.** Take a piece `[a, b]` of the trim that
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
//!   the piece, as `|D″| ≤ |D″(m)| + r · sup |D‴|`, `r` the farther end's
//!   distance from the middle. Where the two
//!   curves run together, `D″(m)` and the middle of `D‴`'s enclosure are
//!   both small and what is left is that enclosure's width, itself of the
//!   order of the piece: the excess falls as its fourth power. Neither is
//!   read where `B` has a crease strictly inside `φ`'s range, where `D′`
//!   may jump, nor the middle's reading where it has any knot there, where
//!   `D″` may;
//! - **first order**: `|P(m) − B(sm)| + r · sup |P′|`, `m` the piece's
//!   middle and `sm` its foot. It asks nothing of `B`, so it is what closes
//!   on a crease of `B`, or on the start of a closed one.
//!
//! **The refinement.** The piece of greatest bound is halved until the two
//! bounds meet ([`settled`]), the lower one is past the band's zero (a miss
//! is proved, and no more is asked), or the work allowed is spent
//! ([`PIECES`], [`TUBES`]), which leaves both bounds as they stand. An upper
//! bound the caller already holds inside the zero stands in for the pieces'
//! where it is the lesser ([`stand_off_below`]): a sharp one asks only the few
//! points that prove it sharp.
//!
//! The feet name parameters of `B` and certify nothing. Every term of the
//! bounds is outward at [`Interval`], the carriers entering by the
//! inclusion.

// The `!(a > b)` forms are deliberate, NaN-catching negations.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::collections::BinaryHeap;

use geom::{Curve3, NearestOn, RatedCurve, RatesOver};
use geom_core::Interval;
use geom_core::interval::certification::Certification as _;
use geom_core::interval::{add_up, certified_hi, max_bound, norm_sup};
use geom_core::work::{Allowed, Cap, Counted, Counter, RanOut};

/// The share of the band's zero that a bound inside the band settles
/// within, where [`CLOSER`] pieces reach it: what `CarrierBuilt.moved_by`
/// then overstates by at most. The pieces cost its inverse fourth root.
const INSIDE: f64 = 1.0 / 8.0;

/// The share of the band's zero within which a bound still past the zero is
/// given up as undecided: how near the zero a distance has to be to refuse
/// as neither inside nor past.
const PAST: f64 = 1.0 / 64.0;

/// The tubes one question may read of a curve ([`NearestOn::nearest`]): all
/// the feet of one [`stand_off`] together, or one point's alone
/// ([`tubes`]). Set by time: a few seconds of an optimised build. A
/// [`stand_off`] past it takes each foot from its guess, and only its proofs
/// are poorer.
const TUBES: Cap = Cap::new(
    &Counted {
        name: "step_import_nearest_tubes",
        unit: "tubes",
    },
    500_000,
);

/// The pieces one reading may cut its trim into to decide whether its bound
/// lies within the band's zero. Set by time too: a sound file asks the
/// inverse fourth root of its band's zero of them, and only one that nothing
/// settles asks them all, which takes about ten seconds of an optimised
/// build. A slow import is better than a sound file refused.
const PIECES: Cap = Cap::new(
    &Counted {
        name: "step_import_stand_off_pieces",
        unit: "pieces",
    },
    80_000,
);

/// The pieces past which a bound already within the zero is not brought
/// closer: they would change the move the ledger reports and no verdict.
const CLOSER: usize = 10_000;

/// A fresh count of [`TUBES`].
pub(crate) fn tubes() -> Counter {
    Counter::new(Allowed::fixed(TUBES))
}

/// **What [`stand_off`] read**: the greatest distance of the printed trim
/// from the built curve, from both sides (metres).
#[derive(Clone, Copy, Debug)]
pub(crate) struct StandOff {
    /// No printed point stands farther; infinite where none was certified.
    pub(crate) sup: f64,
    /// Some printed point is proved to stand this far from every point of
    /// the built curve. Zero proves nothing.
    pub(crate) proved: f64,
    /// The cap that stopped the refinement before the two bounds met; `None`
    /// where they met, a miss is proved, or the piece of greatest bound
    /// divides no further, which more work would not change.
    pub(crate) ran_out: Option<RanOut>,
}

/// Whether the two bounds have met as near as a band of `zero` asks.
pub(crate) fn settled(StandOff { sup, proved, .. }: StandOff, zero: f64) -> bool {
    sup <= proved + zero * if sup <= zero { INSIDE } else { PAST }
}

/// A curve over a parameter range.
pub(crate) type Trim<'a> = (&'a Curve3<f64>, (f64, f64));

/// **How far `printed` over its trim stands off `built`** (module docs),
/// read for a band of `zero`: the whole of `built`'s locus, or the part over
/// `window`.
pub(crate) fn stand_off(
    (printed, (t0, t1)): Trim<'_>,
    built: &Curve3<f64>,
    window: Option<(f64, f64)>,
    zero: f64,
) -> StandOff {
    let asked = Asked {
        window,
        known: f64::INFINITY,
        zero,
    };
    within_pieces((printed, (t0, t1)), built, asked, (PIECES, tubes()))
}

/// [`stand_off`] from the whole of `built`'s locus, where the caller has
/// certified that no printed point stands farther than `known` (infinite
/// where it has not). It is read only inside the zero, where the reading is
/// decided and the pieces are asked how loose it is; past the zero they
/// decide, as if it were not told.
pub(crate) fn stand_off_below(
    printed: Trim<'_>,
    built: &Curve3<f64>,
    known: f64,
    zero: f64,
) -> StandOff {
    let known = if known <= zero { known } else { f64::INFINITY };
    let asked = Asked {
        window: None,
        known,
        zero,
    };
    within_pieces(printed, built, asked, (PIECES, tubes()))
}

/// What one reading asks.
struct Asked {
    /// The part of the built curve read; `None` is its whole locus.
    window: Option<(f64, f64)>,
    /// A certified bound the caller holds, infinite where it holds none.
    known: f64,
    /// The band's zero.
    zero: f64,
}

/// [`stand_off`], its trim cut into at most `most` pieces and its feet
/// allowed `tubes`.
fn within_pieces(
    (printed, (t0, t1)): Trim<'_>,
    built: &Curve3<f64>,
    Asked {
        window,
        known,
        zero,
    }: Asked,
    (most, tubes): (Cap, Counter),
) -> StandOff {
    if !(t0 < t1) || !t0.is_finite() || !t1.is_finite() {
        return StandOff {
            sup: known,
            proved: 0.0,
            ran_out: None,
        };
    }
    let mut pair = Pair {
        printed,
        printed_in: RatedCurve::of(printed),
        built: match window {
            Some(window) => NearestOn::over(built, window),
            None => NearestOn::whole(built),
        },
        tubes,
        starved: false,
        zero,
        pieces: Counter::new(Allowed::fixed(most)),
        proved: 0.0,
    };
    let mut cuts = vec![t0];
    if let Curve3::Nurbs(n) = printed {
        cuts.extend(n.knot_values().breakpoints().filter(|&k| t0 < k && k < t1));
    }
    cuts.push(t1);
    let mut near = None;
    let stations: Vec<Station> = cuts
        .into_iter()
        .map(|t| {
            let station = pair.station(t, near);
            near = Some(station.foot);
            station
        })
        .collect();
    let mut heap: BinaryHeap<Piece> = stations
        .windows(2)
        .map(|w| pair.piece([w[0], w[1]]))
        .collect();
    loop {
        let Some(top) = heap.peek() else {
            unreachable!("a trim has a piece, and a halved one has two")
        };
        let read = StandOff {
            sup: top.sup.min(known),
            proved: pair.proved,
            ran_out: None,
        };
        let [a, m, b] = top.at;
        if settled(read, zero) || pair.proved > zero {
            return read;
        }
        let divides = a.t < m.t && m.t < b.t;
        let cut_short = !pair.pieces.admits(2);
        if cut_short
            || !divides
            || (read.sup <= zero && (pair.starved || pair.pieces.spent() >= CLOSER))
        {
            let ran_out = (cut_short && divides).then(|| pair.pieces.ran_out());
            return StandOff { ran_out, ..read };
        }
        heap.pop();
        heap.push(pair.piece([a, m]));
        heap.push(pair.piece([m, b]));
    }
}

/// A printed point and its nearest on the built curve.
#[derive(Clone, Copy)]
struct Station {
    t: f64,
    foot: f64,
    /// Its distance from the foot, from above.
    off: f64,
}

/// One piece of the trim and its bound; ordered by the bound.
struct Piece {
    /// Its start, middle and end.
    at: [Station; 3],
    /// The certified bound over it: never NaN.
    sup: f64,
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
            .then(other.at[0].t.total_cmp(&self.at[0].t))
    }
}

/// The two carriers and what has been read of them.
struct Pair<'a> {
    printed: &'a Curve3<f64>,
    printed_in: RatedCurve,
    built: NearestOn,
    /// What the feet on `built` have read, all together.
    tubes: Counter,
    /// Whether a foot ran out of them.
    starved: bool,
    zero: f64,
    /// The pieces read; one past what is allowed is bounded by nothing.
    pieces: Counter,
    /// The greatest distance proved of a printed point so far.
    proved: f64,
}

impl Pair<'_> {
    /// The printed point at `t`, read against the built curve from the guess
    /// `near`.
    fn station(&mut self, t: f64, near: Option<f64>) -> Station {
        let p = self.printed_in.curve().eval(Interval::point(t));
        let mut found = self.built.nearest(p, near, self.within(), &mut self.tubes);
        // A miss is proved by the finer reading alone.
        if found.upper > self.zero && found.lower <= self.zero {
            let within = self.zero * PAST / 2.0;
            found = self
                .built
                .nearest(p, Some(found.t), within, &mut self.tubes);
        }
        self.starved |= found.ran_out;
        self.proved = self.proved.max(found.lower);
        Station {
            t,
            foot: found.t,
            off: found.upper,
        }
    }

    /// How closely a distance inside the band is read: to half the slack a
    /// bound there settles within.
    fn within(&self) -> f64 {
        self.zero * INSIDE / 2.0
    }

    /// The piece between two stations.
    fn piece(&mut self, [a, b]: [Station; 2]) -> Piece {
        let allowed = self.pieces.admits(1);
        self.pieces.spend(1);
        let t = geom::mid_param(a.t, b.t);
        let m = self.station(t, Some(geom::mid_param(a.foot, b.foot)));
        // The derivatives are read over one stretch of the built curve: each
        // end's foot is the one found from the middle's, where that is as
        // near as the nearest.
        let (from, to) = (self.beside(a, m.foot), self.beside(b, m.foot));
        let half = farther(a.t, t, b.t);
        let run = match allowed {
            true => self.printed_in.over((a.t, b.t)),
            false => None,
        };
        let first = run.as_ref().map_or(f64::INFINITY, |run| {
            let reach = half * Interval::point(norm_sup(&run.first.to_array()));
            add_up(m.off, certified_hi(reach))
        });
        let second = run
            .and_then(|run| self.bend(&run, (a.t, b.t), (from.foot, to.foot)))
            .map_or(f64::INFINITY, |sup| {
                let span = Interval::point(b.t) - Interval::point(a.t);
                let excess = span.sqr() / Interval::point(8.0) * Interval::point(sup);
                add_up(max_bound(from.off, to.off), certified_hi(excess))
            });
        // Each bound holds alone, so a refused one leaves the other.
        let sup = [first, second]
            .into_iter()
            .filter(|x| !x.is_nan())
            .fold(f64::INFINITY, f64::min);
        Piece { at: [a, m, b], sup }
    }

    /// `station` at the foot found beside the parameter `near`, where that
    /// is no farther than its nearest by more than a reading resolves: its
    /// own Newton foot, or the other end of a closed spline whose end its
    /// foot is.
    fn beside(&self, station: Station, near: f64) -> Station {
        let p = self.printed_in.curve().eval(Interval::point(station.t));
        let (foot, _) = self.built.foot_from(self.printed.eval(station.t), near);
        let other = match self.built.curve() {
            Curve3::Nurbs(n) => {
                let (lo, hi) = n.domain();
                match station.foot {
                    t if t == lo => hi,
                    t if t == hi => lo,
                    t => t,
                }
            }
            _ => station.foot,
        };
        let mut best = station;
        for foot in [foot, other] {
            let off = self.built.apart(p, foot);
            if off <= station.off + self.within() && (foot - near).abs() < (best.foot - near).abs()
            {
                best = Station {
                    foot,
                    off,
                    ..station
                };
            }
        }
        best
    }

    /// The sup of `|D″|` over the piece (module docs), from the printed
    /// carrier's derivatives `run` there and the feet of its ends; `None`
    /// where the built carrier has a crease inside `φ`'s range or no
    /// enclosure over it.
    fn bend(&mut self, run: &RatesOver, (a, b): (f64, f64), (sa, sb): (f64, f64)) -> Option<f64> {
        let (lo, hi) = (sa.min(sb), sa.max(sb));
        let inside = |k: f64| lo < k && k < hi;
        let spline = match self.built.curve() {
            Curve3::Nurbs(n) => Some(n.knot_values()),
            _ => None,
        };
        let smooth = !spline.is_some_and(|k| k.breakpoints().any(inside));
        let creased = spline.is_some_and(|k| k.crease_values().into_iter().any(inside));
        if creased || !(lo.is_finite() && hi.is_finite()) {
            return None;
        }
        if lo == hi {
            return Some(norm_sup(&run.second.to_array()));
        }
        let phi = Cubic::through([(a, sa), (b, sb)], [self.rate(a, sa), self.rate(b, sb)]);
        let built = self.built.held().over((lo, hi))?;
        let off = run.second - built.second * phi.first.sqr() - built.first * phi.second;
        let direct = norm_sup(&off.to_array());

        let (Some(p3), Some(b3), true) = (run.third, built.third, smooth) else {
            return Some(direct);
        };
        let turn = p3
            - b3 * phi.first.powi(3)
            - built.second * (phi.first * phi.second * Interval::point(3.0))
            - built.first * phi.third;
        let m = Interval::point(phi.mid);
        let [at, rate, bend] = phi.at_mid;
        let held = self.built.held().curve();
        let middle = self.printed_in.curve().deriv2(m)
            - held.deriv2(at) * rate.sqr()
            - held.deriv(at) * bend;
        let reach = farther(a, phi.mid, b) * Interval::point(norm_sup(&turn.to_array()));
        let centred = add_up(norm_sup(&middle.to_array()), certified_hi(reach));
        // Each holds alone, so a refused one leaves the other.
        Some(if centred < direct { centred } else { direct })
    }

    /// The rate `ds/dt` at which the foot `s` of the printed point at `t`
    /// moves, by its first-order equation: a guess, as the feet are.
    fn rate(&self, t: f64, s: f64) -> f64 {
        let built = self.built.curve();
        let (p, along) = self.printed.ders1(t);
        let (q, tangent) = built.ders1(s);
        along.dot(tangent) / (tangent.dot(tangent) - (p - q).dot(built.deriv2(s)))
    }
}

/// How far a point of `[a, b]` can lie from its middle `m`, which rounding
/// puts nearer one end.
fn farther(a: f64, m: f64, b: f64) -> Interval {
    let iv = Interval::point;
    iv(max_bound(
        certified_hi(iv(m) - iv(a)),
        certified_hi(iv(b) - iv(m)),
    ))
}

/// The cubic `φ` over a piece (module docs): its derivatives enclosed over
/// the piece, and its value and first two at the middle parameter `mid`.
struct Cubic {
    first: Interval,
    second: Interval,
    third: Interval,
    mid: f64,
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
            at_mid: [at, rate, step(d2[0], d2[1])],
        }
    }
}

/// The bound against the distance read densely off the printed carrier:
/// never below it, and within its slack of it, on every pair of kinds.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    test_utils::gated_to![
        "crates/step-import/src/stand_off.rs",
        "crates/geom/src/curves/nearest_on.rs",
    ];

    use super::*;
    use core::f64::consts::{PI, TAU};
    use geom::NurbsCurve3;
    use geom_core::spline::KnotVector;
    use geom_core::{Point3, Size, Vec3};

    const FINE: f64 = 1e-5;

    fn few(pieces: usize) -> Cap {
        const FEW: Counted = Counted {
            name: "few",
            unit: "pieces",
        };
        Cap::new(&FEW, pieces)
    }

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

    /// A reading at `zero` of the whole built curve, no bound of it known.
    fn asked(zero: f64) -> Asked {
        Asked {
            window: None,
            known: f64::INFINITY,
            zero,
        }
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
                NearestOn::whole(built).foot_from(p, near).1
            })
            .fold(0.0, f64::max)
    }

    fn held(what: &str, printed: (&Curve3<f64>, (f64, f64)), built: &Curve3<f64>) -> f64 {
        let read = stand_off(printed, built, None, FINE);
        let truth = dense(printed, built);
        assert!(
            read.proved > FINE || settled(read, FINE),
            "{what}: settled: {read:?}"
        );
        assert!(
            read.sup >= truth * (1.0 - 1e-9) - 1e-15,
            "{what}: sound: {:e} < {truth:e}",
            read.sup
        );
        assert!(
            read.proved <= truth * 1.01 + 1e-15,
            "{what}: a proof past the truth: {:e} > {truth:e}",
            read.proved
        );
        if read.proved <= FINE {
            assert!(
                read.sup <= truth + FINE,
                "{what}: tight: {:e} vs {truth:e}",
                read.sup
            );
        }
        // Past the band the proof is the answer, and no bound is refined.
        read.proved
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
            let proved = held(what, (&printed, trim), on);
            assert!(proved > FINE, "{what}: the bulge is proved: {proved:e}");
            let still = cubic(|t| on.eval(t), trim, 32);
            held(what, (&still, trim), on);
            let sup = stand_off((&still, trim), on, None, FINE).sup;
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
            let across = stand_off((&ellipse, (-0.3, past)), &loops, None, zero);
            assert!(across.sup <= 5e-7 + zero * INSIDE, "{past}: {across:?}");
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
        let own = stand_off((&bent, (0.25, 1.75)), &bent, None, FINE);
        assert!(own.sup <= FINE * INSIDE, "{own:?}");
        // The arc's nearer side is `min(x, y)` off, farthest at its middle:
        // a band past that settles, and one short of it reads the miss.
        let truth = core::f64::consts::FRAC_1_SQRT_2;
        let arc = |zero| stand_off((&conics()[0].1, (0.0, PI / 2.0)), &bent, None, zero);
        let (inside, past) = (arc(1.0), arc(0.5));
        assert!(
            inside.sup >= truth && inside.sup <= truth + INSIDE,
            "{inside:?}"
        );
        assert!(past.proved > 0.5 && past.proved <= truth, "{past:?}");
    }

    /// **A piece an ulp wide is bounded from its farther end**: a unit
    /// segment over one ulp against a corner at its start, whose rounded
    /// middle is an end. Red if the reach is half the piece.
    #[test]
    fn a_piece_an_ulp_wide_reads_its_farther_end() {
        let (lo, hi) = (1.0, 1.0_f64.next_up());
        let polyline = |knots: Vec<f64>, control: Vec<Point3<f64>>| {
            let weights = vec![1.0; control.len()];
            let knots = KnotVector::clamped(knots, 1).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(
                NurbsCurve3::new(knots, control, weights).unwrap(),
            ))
        };
        let origin = Point3::new(0.0, 0.0, 0.0);
        let segment = polyline(
            vec![lo, lo, hi, hi],
            vec![origin, Point3::new(1.0, 0.0, 0.0)],
        );
        let corner = polyline(
            vec![0.0, 0.0, 1.0, 2.0, 2.0],
            vec![
                Point3::new(0.0, 1.0, 0.0),
                origin,
                Point3::new(0.0, 0.0, 1.0),
            ],
        );
        let read = stand_off((&segment, (lo, hi)), &corner, None, 2.0);
        assert!(read.sup >= 1.0, "{read:?}");
    }

    /// A cubic on even simple knots whose controls walk at random, and a
    /// copy with each control moved by at most `by` along each axis: at one
    /// parameter the two stand at most `√3·by` apart.
    fn walk_and_copy(
        unit: &mut impl FnMut() -> f64,
        by: f64,
    ) -> (Curve3<f64>, Curve3<f64>, (f64, f64)) {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let spans = 2 + ((unit() * 8.0) as u32).min(7);
        let mut knots = vec![0.0; 4];
        knots.extend((1..spans).map(f64::from));
        knots.extend([f64::from(spans); 4]);
        let step = |unit: &mut dyn FnMut() -> f64, reach: f64| {
            let mut axis = || -reach + 2.0 * reach * unit();
            Vec3::new(axis(), axis(), axis())
        };
        let mut at = Point3::new(0.0, 0.0, 0.0);
        let control: Vec<_> = (0..spans + 3)
            .map(|_| {
                at = at + step(unit, 0.5);
                at
            })
            .collect();
        // A draw a control, unused: the pinned seeds' stream has one here.
        let weights = vec![1.0; control.len()];
        control.iter().for_each(|_| {
            unit();
        });
        let moved: Vec<_> = control.iter().map(|&q| q + step(unit, by)).collect();
        let curve = |control| {
            let knots = KnotVector::clamped(knots.clone(), 3).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(
                NurbsCurve3::new(knots, control, weights.clone()).unwrap(),
            ))
        };
        (curve(control), curve(moved), (0.0, f64::from(spans)))
    }

    /// **A copy a tenth of the band off is never read past it**, however the
    /// curve doubles back beside itself: a foot on another stretch settles
    /// nothing.
    fn reads_the_copy(what: &str, mut unit: impl FnMut() -> f64) {
        let (by, zero) = (1e-7, 1e-6);
        let (printed, built, trim) = walk_and_copy(&mut unit, by);
        let read = stand_off((&printed, trim), &built, None, zero);
        let gap = by * 3.0_f64.sqrt();
        assert!(
            read.sup <= gap + zero * INSIDE && read.proved <= gap,
            "{what}: {read:?}"
        );
    }

    #[test]
    fn copies_of_curves_that_double_back_are_read_on_their_own_stretch() {
        // The stream of the review that found them.
        for seed in [43_u64, 151] {
            let mut state = seed * 31337 + 3;
            reads_the_copy(&format!("seed {seed}"), || {
                state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = state;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                #[allow(clippy::cast_precision_loss)]
                let unit = ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64;
                unit
            });
        }
    }

    /// A random spline and a copy with each control moved by at most `by`
    /// along each axis: degree 1 to 9, weights over a decade, knots repeated,
    /// and spans one ulp wide where `ulps`. The controls walk by `step`.
    fn spline_and_copy(
        rng: &mut test_utils::fuzz::Rng,
        (degree, spans): (usize, usize),
        (step, by): (f64, f64),
        ulps: bool,
    ) -> (Curve3<f64>, Curve3<f64>, (f64, f64)) {
        let mut end = [1.0, 1.0_f64.next_up(), -7.0][rng.below(3)];
        let start = end;
        let mut knots = vec![end; degree + 1];
        for span in 1..=spans {
            end = if ulps && rng.unit() < 0.3 {
                end.next_up()
            } else {
                end + rng.range(0.3, 1.0)
            };
            let copies = if span == spans {
                degree + 1
            } else {
                1 + rng.below(degree)
            };
            knots.extend(vec![end; copies]);
        }
        let count = knots.len() - degree - 1;
        let mut near = |reach: f64| {
            let mut axis = || rng.range(-reach, reach);
            Vec3::new(axis(), axis(), axis())
        };
        let mut at = Point3::new(0.0, 0.0, 0.0);
        let control: Vec<_> = (0..count)
            .map(|_| {
                at = at + near(step);
                at
            })
            .collect();
        let moved: Vec<_> = control.iter().map(|&q| q + near(by)).collect();
        let weights: Vec<_> = (0..count).map(|_| 10.0_f64.powf(near(0.5).x)).collect();
        let curve = |control| {
            let knots = KnotVector::clamped(knots.clone(), degree).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(
                NurbsCurve3::new(knots, control, weights.clone()).unwrap(),
            ))
        };
        (curve(control), curve(moved), (start, end))
    }

    /// **A copy is read on its own stretch, whatever spline it is of** (a
    /// fuzzer: any draw is a counterexample): a tenth of the band off at a
    /// parameter, it is never proved farther, and it settles within the band,
    /// at a coarse one and at the run's least. A span an ulp wide is proved
    /// nothing false of, and may stay unsettled, so few pieces are asked.
    #[test]
    fn fuzz_a_copy_is_read_on_its_own_stretch() {
        let mut rng = test_utils::fuzz::start("stand_off copies");
        for k in 0..test_utils::fuzz::scaled(8) {
            let zero = [1e-6, test_utils::least_eps()][k % 2];
            let ulps = k % 4 > 1;
            // Smaller where the band is finer, for the pieces it asks.
            let step = [0.5, 0.003][k % 2];
            let (degree, spans) = (1 + rng.below(9), 1 + rng.below(4));
            let by = zero / 10.0;
            let (printed, built, trim) =
                spline_and_copy(&mut rng, (degree, spans), (step, by), ulps);
            let most = if ulps { few(500) } else { PIECES };
            let read = within_pieces((&printed, trim), &built, asked(zero), (most, tubes()));
            // What rounding moves a point of either by.
            let gap = by * 3.0_f64.sqrt() + 1e-14;
            assert!(
                read.proved <= gap && (ulps || read.sup <= zero),
                "copy {k}, degree {degree}, band {zero:e}: {read:?}: {}",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **A sharp bound the caller holds inside the zero is proved sharp in a
    /// few pieces, and one past it changes nothing**: an arc moved `0.9` of
    /// the zero in its plane, which the pieces alone take over a hundred to
    /// read. Red if the pieces' own bound has to settle too.
    #[test]
    fn a_sharp_bound_inside_the_zero_is_read_in_few_pieces() {
        let zero = 1e-9;
        let by = 0.9 * zero;
        let circle = |x: f64| {
            Curve3::circle(
                Point3::new(x, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(0.25),
                Vec3::unit_x(),
            )
        };
        let (printed, built) = (circle(by), circle(0.0));
        let trim = (&printed, (0.0, 1.0));
        let told = |known, most| {
            let asked = Asked {
                known,
                ..asked(zero)
            };
            within_pieces(trim, &built, asked, (most, tubes()))
        };
        let sharp = told(by * 1.000_001, few(64));
        assert!(
            settled(sharp, zero) && sharp.ran_out.is_none() && sharp.sup >= by,
            "{sharp:?}"
        );
        let alone = told(f64::INFINITY, few(64));
        assert!(!settled(alone, zero), "alone it asks more: {alone:?}");
        // A bound past the zero is not read: the miss is proved as it is alone.
        let missed = circle(3.0 * zero);
        let past = stand_off_below((&missed, (0.0, 1.0)), &built, 4.0 * zero, zero);
        let none = stand_off((&missed, (0.0, 1.0)), &built, None, zero);
        assert!(none.proved > zero, "{none:?}");
        assert_eq!((past.sup, past.proved), (none.sup, none.proved));
    }

    /// **A sound copy at the run's least band is settled**: a metre-scale
    /// degree-5 rational curve, which asks more pieces than a coarser band
    /// does. Red if [`PIECES`] is [`CLOSER`], which leaves it unsettled.
    #[test]
    fn a_copy_at_the_least_band_is_settled() {
        let mut rng = test_utils::fuzz::pinned("stand_off least band", 7);
        let zero = test_utils::least_eps();
        let (printed, built, trim) = spline_and_copy(&mut rng, (5, 3), (0.5, zero / 10.0), false);
        let read = stand_off((&printed, trim), &built, None, zero);
        assert!(read.sup <= zero && read.proved <= zero / 5.0, "{read:?}");
    }

    /// **A piece that divides no further is the reason, whatever ran out on
    /// the way**: a copy a metre off the origin, over two units in the last
    /// place of its parameter and at a band finer than its points are
    /// enclosed to, its feet allowed no search. Red if the cap that starved
    /// them is told, which more of would settle nothing.
    #[test]
    fn a_trim_that_divides_no_further_is_told_as_that_and_no_cap() {
        let mut rng = test_utils::fuzz::pinned("stand_off undivided", 3);
        let (printed, built, _) = spline_and_copy(&mut rng, (3, 2), (0.5, 0.0), false);
        let Curve3::Nurbs(n) = &built else {
            unreachable!("a spline and its copy")
        };
        let (lo, hi) = n.domain();
        let from = geom::mid_param(lo, hi);
        let trim = (from, from.next_up().next_up());
        let none = Counter::new(Allowed::fixed(few(1)));
        let read = within_pieces((&printed, trim), &built, asked(1e-30), (PIECES, none));
        assert!(!settled(read, 1e-30) && read.proved == 0.0, "{read:?}");
        assert_eq!(read.ran_out, None, "{read:?}");
    }

    /// **A spent budget leaves both bounds standing, never a sample**: a few
    /// pieces of a copy at a band that asks for many. A trim with no extent
    /// is bounded by nothing.
    #[test]
    fn a_reading_the_budget_does_not_settle_still_bounds() {
        let ellipse = conics()[1].1.clone();
        let printed = cubic(|t| ellipse.eval(t), (0.0, 3.0), 16);
        let truth = dense((&printed, (0.0, 3.0)), &ellipse);
        let zero = truth * 1.5;
        let read = within_pieces(
            (&printed, (0.0, 3.0)),
            &ellipse,
            asked(zero),
            (few(24), tubes()),
        );
        assert!(!settled(read, zero), "the budget is spent: {read:?}");
        let out = read.ran_out.map(|out| (out.cap().name(), out.allowed()));
        assert_eq!(out, Some(("few", 24)), "the cap that stopped it: {read:?}");
        assert!(
            read.sup >= truth && read.sup.is_finite() && read.proved <= truth * 1.01,
            "{read:?} for {truth:e}"
        );
        let refused = stand_off((&printed, (0.0, f64::NAN)), &ellipse, None, FINE);
        assert!(
            refused.sup.is_infinite() && refused.proved == 0.0,
            "{refused:?}"
        );
    }
}
