//! The reading behind a ring's side against the same reading through the
//! reader door ([`read_side`]): one side, one cause, one record.

#![allow(clippy::unwrap_used)]

use super::{Outer, Piece, RingMiss, RingPlaceRead};
use crate::chain_parity::{ChainSideStop, ChainSideUnread, Side, read_side};
use geom::Surface;
use geom_brep::Period;
use geom_core::k_stats::Bracket;
use geom_core::predicate::Band;
use geom_core::sym::{ParamSymbol, SymBudget, with_session};
use geom_core::{Decide, Interval, Point2, Point3, Real, Sign, Sym, Tol, Vec3};
use test_utils::fuzz::{Rng, replay, scaled, start};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn frame<T: Decide<Value = T>>() -> geom::Frame<T> {
    let x = T::from_f64;
    geom::Frame::new(
        Point3::new(x(0.0), x(0.0), x(0.0)),
        Vec3::new(x(0.0), x(0.0), x(1.0)),
        Vec3::new(x(1.0), x(0.0), x(0.0)),
    )
}

fn plane<T: Decide<Value = T>>() -> Surface<T> {
    Surface::Plane { frame: frame() }
}

fn torus<T: Decide<Value = T>>() -> Surface<T> {
    let x = T::from_f64;
    Surface::Torus {
        frame: frame(),
        ring: geom::RingTorus::fixture(x(3.0), x(1.0), Tol::witness()),
    }
}

fn chain<'a, T: Decide<Value = T>>(
    s: &'a Surface<T>,
    c: &[Point2<T>],
    v: Option<Period<T>>,
) -> Outer<'a, T> {
    let n = c.len();
    let pieces = (0..n)
        .map(|i| Piece::Segment(c[i], c[(i + 1) % n]))
        .collect();
    Outer::<T>::from_pieces(pieces, s, v)
}

fn kind(s: &Side) -> &'static str {
    match s {
        Side::In => "in",
        Side::Out => "out",
        Side::Near(ChainSideUnread::InBand(_)) => "in band",
        Side::Near(ChainSideUnread::Stopped(ChainSideStop::Within)) => "within",
        Side::Near(ChainSideUnread::Stopped(ChainSideStop::Work(_))) => "work",
        Side::Near(ChainSideUnread::Stopped(ChainSideStop::NoWindow)) => "no window",
        Side::Near(ChainSideUnread::Stopped(ChainSideStop::NoBracket)) => "no bracket",
    }
}

/// The side as read, and the side through the door with its record.
fn both<T: Decide<Value = T>>(o: &Outer<'_, T>, q: Point2<T>) -> (Side, Side, usize, usize) {
    let bare = Bracket::open();
    let raw = o.side(q, band());
    drop(bare.finish());
    let b = Bracket::open();
    let door = read_side(RingPlaceRead::Side, || o.side(q, band()));
    let log = b.finish();
    (raw, door, log.verdicts.len(), log.escalations.len())
}

/// **The door hands on why a reading stopped**: an outline of more pieces
/// than a reading visits, whose first shelf lies half a band above the
/// point's level and is cleared along `u`. The reading stops at its work
/// bound, on no margin; the shelf's height is a step it decided past.
#[test]
fn a_side_stopped_at_its_work_bound_keeps_its_cause_through_the_door() {
    let chart = plane::<f64>();
    let h = 2.0 + 0.5 * band().escalate();
    let mut c: Vec<_> = [(0.0, 0.0), (10.0, 0.0), (10.0, h), (5.0, h), (5.0, 9.0)]
        .map(|(u, v)| Point2::new(u, v))
        .to_vec();
    let n = 17_000;
    c.extend((0..=n).map(|k| Point2::new(5.0 * (1.0 - f64::from(k) / f64::from(n)), 9.0)));
    let o = chain(&chart, &c, None);
    let (raw, door, held, raised) = both(&o, Point2::new(1.0, 2.0));
    assert_eq!(kind(&raw), "work");
    assert_eq!(kind(&door), kind(&raw), "the door renamed the cause");
    assert_eq!((held, raised), (0, 0), "it stopped on no margin");
}

/// **A decision in band that nothing decided past stands beside the
/// answer**, and names a stop undecided: a reading that meets one outside
/// its own steps ([`crate::chain_parity::Pending`]). Red where the door's
/// reading drops every escalation of a reading that answers.
#[test]
fn an_escalation_nothing_decided_past_stands_beside_the_answer() {
    let stray = || {
        let margin = geom_core::Margin::of(0.5 * (band().zero() + band().escalate()));
        crate::validate::decide(geom_core::test_support::StandIn::Reading, margin, band())
            .unwrap_err()
    };
    let read = |side: Side| {
        let b = Bracket::open();
        let door = read_side(RingPlaceRead::Side, || {
            stray();
            side
        });
        let log = b.finish();
        let raised: Vec<_> = log.escalations.iter().map(|e| e.source.predicate).collect();
        (kind(&door), log.verdicts.len(), raised)
    };
    assert_eq!(
        read(Side::In),
        (
            "in",
            1,
            vec![Some(geom_core::test_support::StandIn::Reading.erased())]
        )
    );
    assert_eq!(
        read(Side::Out),
        (
            "out",
            1,
            vec![Some(geom_core::test_support::StandIn::Reading.erased())]
        )
    );
    let stopped = Side::Near(ChainSideUnread::Stopped(ChainSideStop::Within));
    assert_eq!(
        read(stopped),
        ("in band", 0, vec![Some(RingPlaceRead::Side.erased())])
    );
}

/// Star outline round `o`, each corner a bracket.
fn star(r: &mut Rng, wide: bool) -> Vec<[(f64, f64); 2]> {
    let n = 3 + r.below(5);
    let e = band().escalate();
    let near = [0.0, 0.0, 0.3 * e, 0.9 * e, 1.1 * e, 3.0 * e];
    (0..n)
        .map(|_| {
            [0, 1].map(|_| {
                let c = 0.5 * r.below(12) as f64
                    + if r.below(2) == 0 { 1.0 } else { -1.0 } * near[r.below(6)];
                let w = if wide {
                    [0.0, 1e-13, 0.2 * e, 2.0 * e, 1e-4, 0.1][r.below(6)]
                } else {
                    0.0
                };
                (c, c + w)
            })
        })
        .collect()
}

fn member(r: &mut Rng, (a, b): (f64, f64)) -> f64 {
    match r.below(4) {
        0 => a,
        1 => b,
        _ => (a + r.unit() * (b - a)).clamp(a, b),
    }
}

/// Distance of `q` from the closed polygon, and its parity.
fn oracle(c: &[Point2<f64>], q: Point2<f64>) -> (f64, bool) {
    let (mut near, mut odd) = (f64::INFINITY, false);
    for i in 0..c.len() {
        let (a, b) = (c[i], c[(i + 1) % c.len()]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l = dx * dx + dy * dy;
        let t = if l > 0.0 {
            (((q.x - a.x) * dx + (q.y - a.y) * dy) / l).clamp(0.0, 1.0)
        } else {
            0.0
        };
        near = near.min((a.x + t * dx - q.x).hypot(a.y + t * dy - q.y));
        if (a.y >= q.y) != (b.y >= q.y) && a.x + (q.y - a.y) / dy * dx > q.x {
            odd = !odd;
        }
    }
    (near, odd)
}

/// **The door against the bare reading**, and every settled box side
/// against point members: self-crossing outlines on half-integers moved by
/// parts of the band, points in and beside it.
#[test]
fn the_door_moves_no_side_and_no_cause_on_a_random_search() {
    let mut r = start("ring_record");
    let e = band().escalate();
    for case in 0..scaled(2_000) {
        let boxed = case % 2 == 1;
        let c = star(&mut r, boxed);
        // A point on a level or an edge's line, or beside it by the band.
        let pick = c[r.below(c.len())];
        let q = [0, 1].map(|k| {
            let base = if r.below(3) == 0 {
                pick[k].0
            } else {
                0.5 * r.below(12) as f64
            };
            let x = base + [0.0, 0.5 * e, 1.5 * e, -0.5 * e][r.below(4)];
            let w = if boxed {
                [0.0, 1e-13, 2.0 * e, 1e-3][r.below(4)]
            } else {
                0.0
            };
            (x, x + w)
        });
        if boxed {
            let i = |(a, b): (f64, f64)| Interval::from_bounds(a, b);
            let chart = plane::<Interval>();
            let p: Vec<_> = c.iter().map(|k| Point2::new(i(k[0]), i(k[1]))).collect();
            let o = chain(&chart, &p, None);
            let at = Point2::new(i(q[0]), i(q[1]));
            let (raw, door, held, raised) = both(&o, at);
            assert_eq!(kind(&door), kind(&raw), "case {case}; {}", replay());
            let want = match door {
                Side::Near(ChainSideUnread::InBand(_)) => {
                    assert_eq!((held, raised), (0, 1));
                    continue;
                }
                Side::Near(_) => {
                    assert_eq!((held, raised), (0, 0));
                    continue;
                }
                Side::In => true,
                Side::Out => false,
            };
            assert_eq!((held, raised), (1, 0));
            for _ in 0..8 {
                let m: Vec<_> = c
                    .iter()
                    .map(|k| Point2::new(member(&mut r, k[0]), member(&mut r, k[1])))
                    .collect();
                let at = Point2::new(member(&mut r, q[0]), member(&mut r, q[1]));
                let (near, odd) = oracle(&m, at);
                assert!(
                    odd == want && near >= band().zero(),
                    "case {case}: box {want}, member {odd}, {near} off; {}",
                    replay()
                );
            }
        } else {
            let chart = plane::<f64>();
            let p: Vec<_> = c.iter().map(|k| Point2::new(k[0].0, k[1].0)).collect();
            let o = chain(&chart, &p, None);
            let (raw, door, _, _) = both(&o, Point2::new(q[0].0, q[1].0));
            assert_eq!(kind(&door), kind(&raw), "case {case}; {}", replay());
        }
    }
}

type Rec = Vec<(geom_core::Predicate, Sign)>;

fn placed<T: Decide<Value = T>>(
    s: &Surface<T>,
    c: &[Point2<T>],
    at: Point2<T>,
    turn: T,
) -> (Result<(i32, i32), &'static str>, Rec, usize) {
    let p = Period::new(turn);
    let o = chain(s, c, Some(p));
    let b = Bracket::open();
    let got = o
        .place(at, [Some(p), Some(p)], band())
        .map(|x| (x.deck.u, x.deck.v))
        .map_err(|m| match m {
            RingMiss::NoShift => "none",
            RingMiss::Shifts => "two",
            RingMiss::Copies => "copies",
            RingMiss::Undecided(_) => "undecided",
        });
    let log = b.finish();
    (
        got,
        log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        log.escalations.len(),
    )
}

/// **How many shifts a box asks against its members**: a strip that winds
/// past one period (its far edge moves with the parameter), and one within
/// a period.
#[test]
#[ignore = "red: a box asks more shifts than its members (work/boxfinish/a-box-asks-more-shifts-of-a-ring-than-its-members-where-an-outline-spans-past-a-period.md)"]
fn a_box_asks_the_shifts_its_members_ask() {
    use core::f64::consts::TAU;
    let read = |len: f64, x0: f64, w: f64| {
        let strip = |hi: f64| [(0.0, 0.0), (hi, 1.0), (hi, 1.6), (0.0, 0.6)];
        let (fs, is) = (torus::<f64>(), torus::<Interval>());
        let f = |hi: f64| {
            let c = strip(hi).map(|(u, v)| Point2::new(u, v));
            placed(&fs, &c, Point2::new(x0, 0.3 + x0 / hi), TAU)
        };
        let i = Interval::from_f64;
        let hi = Interval::from_bounds(len - w, len + w);
        let c = [
            Point2::new(i(0.0), i(0.0)),
            Point2::new(hi, i(1.0)),
            Point2::new(hi, i(1.6)),
            Point2::new(i(0.0), i(0.6)),
        ];
        let at = Point2::new(i(x0), i(0.3 + x0 / len));
        (
            f(len - w / 2.0),
            f(len + w / 2.0),
            placed(&is, &c, at, Interval::tau()),
        )
    };
    // The ring's copy one period on reaches the strip's far end inside the box.
    let past = read(TAU + 0.5, 0.5, 1e-3);
    let within = read(5.0, 0.5, 1e-3);
    assert_eq!(within.0, within.2);
    assert_eq!((past.0.0, past.1.0), (past.2.0, past.2.0), "one deck");
    assert_eq!(
        (past.0.1.len(), past.1.1.len()),
        (past.2.1.len(), past.2.1.len()),
        "one count"
    );
}

/// **Two points of one ring astride a full-period outline's seam edge**:
/// the record is one, the decks are two. Such a ring crosses the outline,
/// which no face's loops do (`curved_outline_ring`'s doc).
#[test]
fn a_ring_across_the_outlines_seam_edge_has_two_decks_and_one_record() {
    use core::f64::consts::TAU;
    let s = torus::<f64>();
    let c = [(0.0, 0.0), (TAU, 0.0), (TAU, 2.0), (0.0, 2.0)].map(|(u, v)| Point2::new(u, v));
    let a = placed(&s, &c, Point2::new(TAU - 0.1, 1.0), TAU);
    let b = placed(&s, &c, Point2::new(TAU + 0.1, 1.0), TAU);
    assert_eq!(a.1, b.1);
    assert_ne!(a.0, b.0);
}

/// **No two loops that do not cross hold each other**: strips and
/// quadrilaterals on a torus's cover, one inside the other (touching at a
/// corner or sharing an edge at times), each moved by whole periods; at
/// `f64` and over a box.
#[test]
fn no_two_nested_loops_hold_each_other() {
    use core::f64::consts::TAU;
    let mut r = start("ring_record_nested");
    for case in 0..scaled(1000) {
        let plain = case == 0;
        let len = if plain {
            4.0
        } else {
            [1.0, 4.0, TAU, 9.0, 15.0][r.below(5)]
        };
        let h = if plain { 1.5 } else { 0.2 + 1.5 * r.unit() };
        // One turn climbs past the strip's own height, so it is embedded.
        let slope = if len >= TAU {
            (h + 0.1) / TAU
        } else {
            r.unit() - 0.5
        };
        let to = |s: f64, t: f64| [s * len, t * h + s * len * slope];
        let outer = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let (a, b) = (0.4 * r.unit(), 0.6 + 0.4 * r.unit());
        let inner = match if plain { 4 } else { r.below(4) } {
            4 => [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
            0 => [[a, a], [b, a], [b, b], [a, b]],
            1 => [[0.0, 0.5], [b, a], [b, b], [a, b]],
            2 => [[0.0, 0.0], [b, 0.0], [b, b], [0.0, b]],
            _ => [[a, 0.5], [b, 0.5], [b, 0.5], [a, 0.5]],
        };
        let shift = [0, 1].map(|_| TAU * (r.below(3) as f64 - 1.0));
        let w = [0.0, 1e-12, 1e-4][r.below(3)];
        let mk = |k: &[[f64; 2]; 4], d: [f64; 2]| {
            k.map(|[s, t]| {
                let [u, v] = to(s, t);
                let i = |x: f64| Interval::from_bounds(x - w, x + w);
                Point2::new(i(u + d[0]), i(v + d[1]))
            })
        };
        let (o, n) = (mk(&outer, [0.0; 2]), mk(&inner, shift));
        let s = torus::<Interval>();
        // Each loop asked by several of the other's points, as F59 may pick.
        let mid = |c: &[Point2<Interval>; 4], k: usize| {
            let half = Interval::from_f64(0.5);
            let (a, b) = (c[k], c[(k + 1) % 4]);
            Point2::new((a.x + b.x) * half, (a.y + b.y) * half)
        };
        let holds = |x: &[Point2<Interval>; 4], y: &[Point2<Interval>; 4]| {
            (0..4).any(|k| placed(&s, x, mid(y, k), Interval::tau()).0.is_ok())
        };
        let (on, no) = (holds(&o, &n), holds(&n, &o));
        assert!(
            !(on && no),
            "case {case}: each holds the other; {}",
            replay()
        );
        // The first pair, one plainly inside the other, is held one way,
        // so the row compares holds and not only misses.
        assert!(case > 0 || (on && !no), "the plain pair: {on} {no}");
    }
}

/// **A side read at `Sym<Interval>` is every member's, and its cause is
/// the reading's**: the outline and the point moving with one parameter.
#[test]
fn a_side_through_its_expression_is_every_members() {
    let mut r = start("ring_record_sym");
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    for case in 0..scaled(150) {
        let n = 3 + r.below(4);
        let e = band().escalate();
        let k = |r: &mut Rng| {
            [
                0.5 * r.below(12) as f64 + [0.0, 0.5 * e, 2.0 * e][r.below(3)],
                [0.0, 0.0, 1.0, -1.0, 2.0][r.below(5)],
            ]
        };
        let c: Vec<[[f64; 2]; 2]> = (0..n).map(|_| [k(&mut r), k(&mut r)]).collect();
        let q = [k(&mut r), k(&mut r)];
        let hi = [1e-9, 1e-3, 0.3, 1.0][r.below(4)];
        let (raw, door) = with_session(budget, || {
            let h = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("h")),
                Interval::from_bounds(0.0, hi),
                0.0,
                hi,
            );
            let at = |k: [f64; 2]| Sym::<Interval>::from_f64(k[0]) + Sym::from_f64(k[1]) * h;
            let chart = plane();
            let p: Vec<_> = c.iter().map(|x| Point2::new(at(x[0]), at(x[1]))).collect();
            let o = chain(&chart, &p, None);
            let (raw, door, _, _) = both(&o, Point2::new(at(q[0]), at(q[1])));
            (kind(&raw), kind(&door))
        })
        .0;
        assert_eq!(door, raw, "case {case}; {}", replay());
        if door != "in" && door != "out" {
            continue;
        }
        for j in 0..=8 {
            let h = hi * f64::from(j) / 8.0;
            let at = |k: [f64; 2]| k[0] + k[1] * h;
            let p: Vec<_> = c.iter().map(|x| Point2::new(at(x[0]), at(x[1]))).collect();
            let (near, odd) = oracle(&p, Point2::new(at(q[0]), at(q[1])));
            assert!(
                near > band().zero() && odd == (door == "in"),
                "case {case}: {door}, h {h}, {near}; {}",
                replay()
            );
        }
    }
}
