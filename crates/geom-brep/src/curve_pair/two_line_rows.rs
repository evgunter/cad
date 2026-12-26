//! Two spans of one line whose overlap is short ([`meet`]), at a point and
//! over a box, against the overlap itself.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, StoresFoot};
use geom_core::sym::{ParamSymbol, with_session_retry};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Sym, SymBudget, SymRetry, SymRules, UnitVec3, Vec3};
use test_utils::fuzz;

use super::{Hit, Meetings, Sense, Span, meet};

fn bands() -> [Band; 3] {
    [1e-6, 1e-9, 1.37e-12].map(|z| Band::new(z, 10.0 * z).unwrap())
}

/// Two spans near one line, by metres along it: the first `[0, long]`, the
/// second `[lo, hi]` on a line `off` from it at its start and turned by
/// `lean`, run the other way where `flip`. The pair's direction is `turned`.
#[derive(Clone, Copy, Debug)]
struct Pair {
    long: f64,
    second: (f64, f64),
    off: f64,
    lean: f64,
    turned: f64,
    flip: bool,
}

/// What a box moves, by the parameter.
#[derive(Clone, Copy, Debug)]
enum Moves {
    /// The second span along its line.
    Second,
    /// The second span's start alone, or its stop alone.
    Start,
    Stop,
    /// Both lines along themselves.
    Both,
}

impl Pair {
    /// Whether the two share a run, `None` where they are refused, in each
    /// order. A run is read the way the two run, its own point, the one inside
    /// both, where they overlap.
    fn read<T: StoresFoot>(&self, moves: Moves, s: T, band: Band) -> [Option<bool>; 2] {
        let (k, zero) = (T::from_f64, T::zero());
        let (start, stop, both) = match moves {
            Moves::Second => (s, s, zero),
            Moves::Start => (s, zero, zero),
            Moves::Stop => (zero, s, zero),
            Moves::Both => (zero, zero, s),
        };
        let unit = |angle: f64, sign: f64| {
            let (sin, cos) = angle.sin_cos();
            let v = Vec3::new(k(sign * cos), k(sign * sin), zero);
            UnitVec3::new(
                v,
                geom_core::test_support::StandIn::Reading,
                Band::new(1e-9, 1e-8).unwrap(),
            )
            .unwrap()
        };
        let (sin, cos) = self.turned.sin_cos();
        let along = unit(self.turned, 1.0);
        let from = Point3::new(k(3.0), zero, zero) + along.get() * both;
        let first = Curve3::line(from, along);
        let sign = if self.flip { -1.0 } else { 1.0 };
        let beside = from + Vec3::new(k(-sin * self.off), k(cos * self.off), zero);
        let other = Curve3::line(beside, unit(self.turned + self.lean, sign));
        let (lo, hi) = (k(self.second.0) + start, k(self.second.1) + stop);
        let own = if self.flip {
            (zero - hi, zero - lo)
        } else {
            (lo, hi)
        };
        let (a, b) = (
            Span::new(&first, (zero, k(self.long))),
            Span::new(&other, own),
        );
        let sense = if self.flip {
            Sense::Opposite
        } else {
            Sense::Same
        };
        let runs = |met: Meetings<T>| {
            if let Some(said) = met.shared.filter(|_| met.shares_a_run()) {
                assert_eq!(said, sense, "{self:?}");
                let over = (lo.max(zero), hi.min(k(self.long)));
                let mut own = met
                    .points
                    .iter()
                    .filter(|m| matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. })));
                let (Some(m), None) = (own.next(), own.next()) else {
                    panic!("{self:?}: a run has one point of its own, {:?}", met.points);
                };
                let t = (m.point - from).dot(along.get());
                let inside = t.hi() > over.0.lo() && t.lo() < over.1.hi();
                assert!(inside, "{self:?}: {:?} off {over:?}", m.point);
            }
            met.shares_a_run()
        };
        [(&a, &b), (&b, &a)].map(|(p, q)| meet(p, q, band).ok().map(runs))
    }

    fn boxed(&self, moves: Moves, w: f64, sym: bool, band: Band) -> [Option<bool>; 2] {
        let s = Interval::from_bounds(-w, w);
        if !sym {
            return self.read(moves, s, band);
        }
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let run = || {
            let s = Sym::param_over(ParamSymbol::new(1), s, -w, w);
            self.read(moves, s, band)
        };
        with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), run).0
    }
}

/// **A short span of one line is one meeting wherever it ends**: `6.8 ε`
/// long, `13.9 ε` from the other's start or its stop, or in its middle, and
/// `12.5 ε` long it is a run there. Red where a run is looked for at a point
/// halfway from the long one's end to the short one's, which can lie past it.
#[test]
fn a_short_span_of_a_line_is_read_alike_wherever_it_lies() {
    for band in bands() {
        let z = band.zero();
        for (length, run) in [(6.8, false), (12.5, true)] {
            for at in [13.9 * z, 16.0, 33.0 - (13.9 + length) * z] {
                for flip in [false, true] {
                    let pair = Pair {
                        long: 33.0,
                        second: (at, at + length * z),
                        off: 0.0,
                        lean: 0.0,
                        turned: 0.0,
                        flip,
                    };
                    let met = pair.read(Moves::Both, 0.0, band);
                    assert_eq!(met, [Some(run); 2], "{pair:?}, {band:?}");
                }
            }
        }
    }
}

/// **An overlap is measured along both lines**, the line whose far end moves
/// over a box first: `27 ε` of it at the still one's stop is a run, and all of
/// a still one `5 ε` long is none. It is one number at every member, and
/// measured from the end that moves it is as wide as the box. Red where it is
/// read along the first line alone, or a length from above is the longer of
/// the two. (The still line first can refuse over an interval, on how far the
/// overlap's ends stand off the other line, and never says otherwise.)
#[test]
fn an_overlap_beside_an_end_that_moves_is_measured_from_the_other() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let past = (33.0, (33.0 - 27e-9, 33.024), Moves::Stop, true);
    let inside = |moves| (5e-9, (-5.0, 7.0), moves, false);
    for (long, second, moves, run) in [past, inside(Moves::Start), inside(Moves::Stop)] {
        for flip in [false, true] {
            let pair = Pair {
                long,
                second,
                off: 0.0,
                lean: 0.0,
                turned: 0.0,
                flip,
            };
            assert_eq!(pair.read(moves, 0.0, band), [Some(run); 2], "{pair:?}");
            for sym in [false, true] {
                let [still, moved] = pair.boxed(moves, 1e-3, sym, band);
                assert_eq!(moved, Some(run), "{pair:?}, {moves:?}, sym {sym}");
                assert_ne!(still, Some(!run), "{pair:?}, {moves:?}, sym {sym}");
            }
        }
    }
}

/// **A length that its rounding leaves on either side of the escalation
/// refuses**, though the ends answer: a span of the escalation's own length
/// inside the other. Red where it is read as no run, and where the refusal is
/// the lower bound's own, which is final.
#[test]
fn an_overlap_at_the_escalation_refuses() {
    for band in bands() {
        for flip in [false, true] {
            let pair = Pair {
                long: 33.0,
                second: (16.0, 16.0 + band.escalate()),
                off: 0.0,
                lean: 0.0,
                turned: 0.0,
                flip,
            };
            let met = pair.read(Moves::Both, 0.0, band);
            assert_eq!(met, [None; 2], "flip {flip}, {band:?}");
            // Over an interval the refusal is not final: its length lies in
            // the band from below alone.
            let k = |x: f64| Interval::from_bounds(x, x);
            let line = Curve3::line(Point3::new(k(3.0), k(0.0), k(0.0)), UnitVec3::exact_x());
            let (lo, hi) = pair.second;
            let (long, short) = (
                Span::new(&line, (k(0.0), k(pair.long))),
                Span::new(&line, (k(lo), k(hi))),
            );
            for (p, q) in [(&long, &short), (&short, &long)] {
                let bracket = geom_core::k_stats::Bracket::open();
                let fault = meet(p, q, band).unwrap_err().fault;
                let log = bracket.finish().escalations;
                let logged = log.last().unwrap();
                assert!(!logged.source.terminal_sliver, "{logged:?}");
                let super::MeetFault::Escalated(open) = fault else {
                    panic!("{fault:?}")
                };
                assert!(!open.terminal_sliver, "{band:?}: {open:?}");
            }
        }
    }
}

/// What `meet` says in either order: whether they run and how many points,
/// the length's own verdicts, and how much is left open.
type Told = [(Option<(bool, usize)>, Vec<geom_core::Sign>, usize); 2];

/// Two edges between points of the line through `(3, 0)` at `angle`, given by
/// where they stand along it, each edge as a body states it
/// ([`crate::line_through`]): its direction and its length off its two
/// vertices, with the direction that its caller holds.
fn edges_told<T: StoresFoot>(angle: f64, ends: [(T, T); 2], band: Band) -> Told {
    let (k, zero) = (T::from_f64, T::zero());
    let (sin, cos) = angle.sin_cos();
    let at = |x: T| Point3::new(k(3.0) + k(cos) * x, k(sin) * x, zero);
    let held = UnitVec3::new(
        Vec3::new(k(cos), k(sin), zero),
        geom_core::test_support::StandIn::Reading,
        Band::new(1e-9, 1e-8).unwrap(),
    )
    .unwrap();
    let [one, two] = ends.map(|(p, q)| crate::line_through(Some(held), (at(p), at(q))));
    let [c, d] = [one, two].map(|edge| (Curve3::Line(edge.line), edge.length));
    let (a, b) = (Span::new(&c.0, (zero, c.1)), Span::new(&d.0, (zero, d.1)));
    [(&a, &b), (&b, &a)].map(|(p, q)| {
        let bracket = geom_core::k_stats::Bracket::open();
        let met = meet(p, q, band);
        let log = bracket.finish();
        let length = super::EdgePairPose::RunsAlong.erased();
        let signs = log.verdicts.iter().filter(|v| v.predicate == length);
        (
            met.ok().map(|m| (m.shares_a_run(), m.points.len())),
            signs.map(|v| v.sign).collect(),
            log.escalations.len(),
        )
    })
}

/// [`edges_told`] with the parameter over `± w`, over forms.
fn edges_boxed(
    angle: f64,
    ends: impl Fn(Sym<Interval>) -> [(Sym<Interval>, Sym<Interval>); 2],
    w: f64,
    band: Band,
) -> Told {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let run = || {
        let s = Interval::from_bounds(-w, w);
        let s = Sym::param_over(ParamSymbol::new(1), s, -w, w);
        edges_told(angle, ends(s), band)
    };
    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), run).0
}

/// Whether each of two edges is turned round.
const WAYS: [(bool, bool); 4] = [(false, false), (false, true), (true, false), (true, true)];

/// `0`, `2 + s` and `5` along a line: the two edges that meet at the middle
/// one, each turned round where its flag says.
fn split<T: StoresFoot>(s: T, (one, two): (bool, bool)) -> [(T, T); 2] {
    let k = T::from_f64;
    let (from, corner, to) = (k(0.0), k(2.0) + s, k(5.0));
    let turned = |(p, q): (T, T), back: bool| if back { (q, p) } else { (p, q) };
    [turned((from, corner), one), turned((corner, to), two)]
}

/// **Two edges of one line that meet at a corner the box moves, and leave it
/// opposite ways, are one meeting with nothing open**: moved by `± 1e-7` to
/// `± 0.1`, each edge's direction and length read off its two vertices, either
/// way round, on a line at three angles. Red where the overlap's length is
/// asked there: it is nothing at every member, and over the box it need not
/// cancel.
#[test]
fn two_edges_split_at_a_corner_the_box_moves_meet_there_alone() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let meeting = (Some((false, 1)), vec![geom_core::Sign::Zero], 0);
    for ways in WAYS {
        for (angle, w) in [(0.0, 1e-7), (0.7, 1e-4), (2.1, 0.1)] {
            for told in edges_told(angle, split(0.3 * w, ways), band) {
                assert_eq!(told, meeting, "a member at {angle}, {ways:?}");
            }
            for told in edges_boxed(angle, |s| split(s, ways), w, band) {
                assert_eq!(told, meeting, "± {w} at {angle}, {ways:?}");
            }
        }
    }
}

/// **A corner a kilometre out is a corner at the least zero**: two edges of a
/// kilometre each that meet at one stored vertex are one meeting, though the
/// rounding of their lengths is wider than the band. Red where the overlap's
/// length is asked there.
#[test]
fn two_long_edges_meet_at_their_corner_alone() {
    let band = Band::new(1.37e-12, 1.37e-11).unwrap();
    for angle in [0.3, 0.7, 1.1, 2.1, 4.0] {
        for (one, two) in WAYS {
            let turned = |(p, q): (f64, f64), back: bool| if back { (q, p) } else { (p, q) };
            let ends = [turned((1e3, 2e3), one), turned((2e3, 3e3), two)];
            for told in edges_told(angle, ends, band) {
                let meeting = (Some((false, 1)), vec![geom_core::Sign::Zero], 0);
                assert_eq!(told, meeting, "at {angle}, {:?}", (one, two));
            }
        }
    }
}

/// **Two edges that leave one corner the same way run along the shorter**:
/// the second folded back on the first, over a box of the corner. A metre of
/// fold is past the band on sight. One of `30 ε` over `± 12 ε` of the corner is
/// left to its length: a run where the longer edge starts at the corner, and
/// from its far end the box can hide the length, which refuses. Red where a corner says that there is no run whichever
/// way the two leave it.
#[test]
fn an_edge_folded_back_at_a_corner_runs_along_the_other() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    fn fold<T: StoresFoot>(s: T, back: f64, (one, two): (bool, bool)) -> [(T, T); 2] {
        let k = T::from_f64;
        let corner = k(2.0) + s;
        let turned = |(p, q): (T, T), back: bool| if back { (q, p) } else { (p, q) };
        [
            turned((k(0.0), corner), one),
            turned((corner, k(2.0 - back)), two),
        ]
    }
    for ways in WAYS {
        for (angle, w, back) in [(0.7, 1e-4, 1.0), (0.0, 12e-9, 30e-9), (2.1, 12e-9, 30e-9)] {
            for s in [-w, 0.3 * w] {
                for (told, ..) in edges_told(angle, fold(s, back, ways), band) {
                    let run = told.map(|(run, _)| run);
                    assert_eq!(run, Some(true), "{s} at {angle}, {ways:?}");
                }
            }
            let boxed = edges_boxed(angle, |s| fold(s, back, ways), w, band);
            for (told, ..) in boxed {
                let run = told.map(|(run, _)| run);
                assert_ne!(run, Some(false), "± {w} at {angle}, {ways:?}");
                if back > 0.5 || ways.0 {
                    assert_eq!(run, Some(true), "± {w} at {angle}, {ways:?}");
                }
            }
        }
    }
}

/// **Two edges whose ends stand `5 ε` past each other and are not one corner
/// are never said to run, nor to stand clear**: the ends are in the gap of
/// each other, at a point and over a box of both.
#[test]
fn two_edges_a_little_past_each_other_are_no_corner() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    fn past<T: StoresFoot>(s: T) -> [(T, T); 2] {
        let k = T::from_f64;
        let corner = k(2.0) + s;
        [(k(0.0), corner + k(5e-9)), (corner, k(5.0))]
    }
    for (told, ..) in edges_told(0.7, past(0.0), band) {
        assert_eq!(told, None, "a member");
    }
    for w in [1e-7, 1e-4] {
        for (told, ..) in edges_boxed(0.7, past, w, band) {
            assert_eq!(told, None, "± {w}");
        }
    }
}

/// **No box says that two tilted lines share no run where a member says that
/// they do**: a span `10.01 ε` long, tilted across the middle of one of `30 ε`
/// and within the zero of it, over a box of its end. Along itself it is past
/// the escalation at some members, and along the other at none. Two things keep
/// the box from saying so: the charge on the length from above, and the
/// overlap's two ends, further apart than one meeting may hold. Red where both
/// are left out, and with either in place it is green.
#[test]
fn a_tilted_spans_two_lengths_part_no_box_from_its_members() {
    for band in bands() {
        let z = band.zero();
        for lean in [0.0633, -0.0633] {
            for flip in [false, true] {
                let pair = Pair {
                    long: 30.0 * z,
                    second: (10.0 * z, 20.01 * z),
                    off: -15.0 * z * lean,
                    lean,
                    turned: 0.0,
                    flip,
                };
                let runs = pair.read(Moves::Stop, 0.01 * z, band);
                assert_eq!(runs, [Some(true); 2], "{pair:?}, {band:?}");
                for sym in [false, true] {
                    for said in pair.boxed(Moves::Stop, 0.01 * z, sym, band) {
                        assert_ne!(said, Some(false), "{pair:?}, {band:?}, sym {sym}");
                    }
                }
            }
        }
    }
}

/// **What a box says of two lines is every member's answer**, however wide:
/// spans drawn with their ends within a few bands of each other, their lines
/// a part of the zero off each other, a third of them as short as the
/// escalation and tilted as far as that lets them, over boxes from a hundredth
/// of the zero to `± 0.7`. Red where a length is claimed off the larger or the smaller of
/// its two readings the wrong way round.
#[test]
fn what_a_box_says_of_two_lines_is_every_members_answer() {
    let mut rng = fuzz::start("what_a_box_says_of_two_lines_is_every_members_answer");
    let band = Band::new(1e-9, 1e-8).unwrap();
    let z = band.zero();
    for draw in 0..fuzz::scaled(300) {
        let tilted = draw % 3 == 0;
        let long = if tilted {
            rng.range(9.5, 12.5) * z
        } else {
            [0.02, 1.0, 5.0, 33.0][rng.below(4)]
        };
        let length = match rng.below(2) {
            _ if tilted => rng.range(9.5, 12.5) * z,
            0 => rng.range(0.5, 40.0) * z,
            _ => rng.log_uniform(1e-3, 50.0),
        };
        let gap = rng.range(-30.0, 30.0) * z * if tilted { 0.05 } else { 1.0 };
        let lo = [long - length + gap, gap, long + gap, gap - length][rng.below(4)];
        let across = [0.0, 0.0, 0.5, -0.5, 0.9];
        let (off, end) = (across[rng.below(5)] * z, across[rng.below(5)] * z);
        let pair = Pair {
            long,
            second: (lo, lo + length),
            off,
            lean: (end - off) / long.max(length),
            turned: [0.0, 0.7, 2.1][rng.below(3)],
            flip: rng.below(2) == 0,
        };
        let moves = [Moves::Second, Moves::Start, Moves::Stop, Moves::Both][rng.below(4)];
        let w = match rng.below(3) {
            0 => rng.range(0.1, 0.7),
            _ if tilted => rng.log_uniform(0.001 * z, 0.3 * z),
            _ => rng.log_uniform(0.01 * z, 1e-2),
        };
        // A span keeps its ends in order.
        let w = match moves {
            Moves::Start | Moves::Stop => w.min(0.4 * length),
            Moves::Second | Moves::Both => w,
        };
        let said = pair.boxed(moves, w, draw % 6 == 0, band);
        for i in -4..=4 {
            let s = w * f64::from(i) / 4.0;
            for (said, member) in said.iter().zip(pair.read(moves, s, band)) {
                if let (Some(said), Some(member)) = (said, member) {
                    assert_eq!(
                        *said,
                        member,
                        "{pair:?}, {moves:?} by {w:e}, at {s:e}; {}",
                        fuzz::replay()
                    );
                }
            }
        }
    }
}
