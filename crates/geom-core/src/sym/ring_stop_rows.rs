//! **Work that the ring's bound did not stop is the same work at a wider
//! bound** ([`form::Lost::stopped`]), on drawn expressions.
//!
//! The retry ladder's ring attempt asks nothing, and builds nothing again,
//! where no stop is noted ([`rungs`], [`Pass::Wider`]). The notes are made by
//! hand, where the bound is read and by each memo that answers for work it
//! stopped, and one that is missing shows only as a proof that is not found.
//! So the claim itself is read here: every form of the first attempt with no
//! stop at it or under it is built from nothing at 1024 bits, under the same
//! terms, and is the same form.
use test_utils::fuzz::{self, Rng};

use super::*;
use crate::Interval;

type S = Sym<Interval>;

/// `x`, `y` and `z` over a box about a half.
fn vars() -> [S; 3] {
    ["x", "y", "z"].map(|name| {
        let (lo, hi) = (0.5 - 1e-3, 0.5 + 1e-3);
        let symbol = ParamSymbol::new(test_utils::symbol_id(name));
        S::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi)
    })
}

/// A literal: a few that repeat, so that forms meet, and some of a full
/// mantissa.
fn literal(rng: &mut Rng) -> S {
    let repeated = [0.5, 2.0, 0.3, 1.0 / 3.0, 1.7, 2f64.powi(-300)];
    let at = rng.below(2 * repeated.len());
    S::from_f64(repeated.get(at).copied().unwrap_or(0.2 + rng.unit()))
}

/// An expression over `made`, the values drawn before it.
fn draw(rng: &mut Rng, made: &[S], depth: usize) -> S {
    if depth == 0 || rng.below(9) == 0 {
        return if rng.below(3) == 0 {
            literal(rng)
        } else {
            made[rng.below(made.len())]
        };
    }
    let (a, b) = (draw(rng, made, depth - 1), draw(rng, made, depth - 1));
    match rng.below(20) {
        0..=2 => a + b,
        3..=4 => a - b,
        5..=9 => a * b,
        10 => a / (S::from_f64(1.5) + b * b),
        11 => (a * a + b * b).sqrt(),
        12 => a.atan().sin(),
        13 => a.atan().cos(),
        14 => (a + b).sin_cos().1,
        // A posed reading: a node over its plain formula's.
        15 | 16 => S::difference_dot([a, b, literal(rng)], [b, a, a], [a, literal(rng), b]),
        // The sine that a form keeps as an atom, and folds where it is read.
        17 => a * S::sin_of_a_twelfth() + b,
        18 => literal(rng).abs().sqrt() * a,
        _ => a.abs().max(b),
    }
}

/// The forms of the first attempt's walk of `kind` with no stop noted that a
/// ring of 1024 bits builds otherwise, and how many were read.
fn otherwise_at_a_wider_ring(sess: &mut Session, kind: WalkKind) -> (Vec<SymOp>, usize) {
    let forms = match kind {
        WalkKind::Door => sess.node.node_forms.forms_door.clone(),
        _ => sess.over_brackets.forms_early.clone(),
    };
    let mut memo = IdMap::default();
    let (mut other, mut read) = (Vec::new(), 0);
    for (id, first) in forms {
        if sess.lost_at(kind, id).stopped {
            continue;
        }
        read += 1;
        let wide =
            rational::with_coeff_bound(1024, || form_in(sess, &mut memo, id, kind, Pass::Anew));
        if wide != first {
            other.push(sess.node_of(id).unwrap().op);
        }
    }
    (other, read)
}

/// **A form with no stop noted is the same at 1024 bits**, on the early walk
/// and on the door's. Red, on every seed tried, with the note dropped where a
/// coefficient is refused, at an alignment, on a hit of the closed forms'
/// memo, on the way to a node's parents, to a registered twin or to a posed
/// reading. The notes of the gcd's memo and of the per-node reduction's have
/// rows of their own beside the memos.
#[test]
fn a_form_the_bound_did_not_stop_is_the_same_at_a_wider_ring() {
    let mut rng = fuzz::start("ring stops: a form with none is the same at a wider ring");
    let mut read = 0;
    for case in 0..fuzz::scaled(300) {
        let budget = SymBudget {
            max_terms: [512, 256, 64][rng.below(3)],
            max_degree: 128,
        };
        let ((), _) = with_session_retry(budget, SymRules::shipped(), SymRetry::none(), || {
            let mut made: Vec<S> = vars().to_vec();
            for _ in 0..3 {
                let next = draw(&mut rng, &made, 2);
                made.push(next);
            }
            // One value under two nodes, registered: the door's walk reads it.
            let (a, b) = (made[rng.below(made.len())], made[rng.below(made.len())]);
            let (one, other) = (a * b, b * a);
            let asks = [draw(&mut rng, &made, 3), one - draw(&mut rng, &made, 2)];
            SESSION.with(|s| {
                let mut s = s.borrow_mut();
                let sess = s.as_mut().unwrap();
                sess.witness = Some(crate::Witness::Exact);
                sess.record_identity(one.node(), other.node());
            });
            for ask in asks {
                let _ = discharge_in(ask.node(), Path::Decision);
            }
            SESSION.with(|s| {
                let mut s = s.borrow_mut();
                let sess = s.as_mut().unwrap();
                for kind in [WalkKind::Early, WalkKind::Door] {
                    let (other, n) = otherwise_at_a_wider_ring(sess, kind);
                    read += n;
                    assert!(
                        other.is_empty(),
                        "case {case}, {kind:?} at {} terms: {other:?} come out otherwise, and \
                         no stop is noted; {}",
                        budget.max_terms,
                        fuzz::replay()
                    );
                }
            });
        });
    }
    println!("{read} forms read");
}

/// **What an ask comes to at the wider ring turns on the ask alone**
/// ([`RING_WORK`]): the same in a session of its own, after another ask and
/// asked again, on drawn expressions, with a registered identity for the
/// door's walk. Red with a memo of the walk, of a gcd, of the closed forms or
/// of the per-node reduction that keeps silent about what its answer cost, and
/// on some seeds with the stop of a root's fold noted on its node, which
/// [`a_part_that_stops_at_its_fold_costs_a_later_ask_nothing`] holds.
#[test]
fn an_ask_comes_to_the_same_work_in_any_order() {
    let mut rng = fuzz::start("ring work: an ask comes to the same in any order");
    let ring = SymRetry {
        bits: Some(1024),
        ..SymRetry::none()
    };
    let budget = SymBudget {
        max_terms: 1024,
        max_degree: 128,
    };
    let mut dear = 0;
    for case in 0..fuzz::scaled(40) {
        let seed = rng.next_u64();
        let works = |order: &[usize]| {
            // The same draws each time: the asks are the same nodes.
            let mut rng = Rng::from_seed(seed);
            with_session_retry(budget, SymRules::shipped(), ring, || {
                let mut made: Vec<S> = vars()[..2].to_vec();
                let third = || S::from_f64(1.0 / 3.0);
                made.push(third() / S::from_f64(0.7));
                for _ in 0..4 {
                    let next = draw(&mut rng, &made, 2);
                    made.push(next);
                }
                let (a, b) = (made[rng.below(made.len())], made[rng.below(made.len())]);
                let (one, other) = (a * b, b * a);
                SESSION.with(|s| {
                    let mut s = s.borrow_mut();
                    s.as_mut()
                        .unwrap()
                        .record_identity(one.node(), other.node());
                });
                let asks = [draw(&mut rng, &made, 3), one - draw(&mut rng, &made, 3)];
                let ask = |i: &usize| {
                    let before = form::Mark::now();
                    let id = asks[*i].node();
                    let _ = discharge_in(id, Path::Decision);
                    // Past the bound it stops counting where it stands, and
                    // is not counted again.
                    let past = SESSION.with(|s| {
                        let s = s.borrow();
                        let forms = &s.as_ref().unwrap().node.node_forms;
                        forms.ring_past.contains_key(&id)
                    });
                    if past {
                        RING_WORK + 1
                    } else {
                        before.since().spent
                    }
                };
                order.iter().map(ask).collect::<Vec<_>>()
            })
            .0
        };
        let (a, b) = (works(&[0])[0], works(&[1])[0]);
        dear += usize::from(a > 0) + usize::from(b > 0);
        for order in [&[0, 1, 0], &[1, 0, 1]] {
            let alone: Vec<u64> = order.iter().map(|i| [a, b][*i]).collect();
            assert_eq!(works(order), alone, "case {case}; {}", fuzz::replay());
        }
    }
    println!("{dear} asks came to work at the wider ring");
}

/// `(sin(π/6)·A·x + B·x)·p`, `p` a polynomial: built within 256 bits, and the
/// fold of the sine, where the form is read, is past them.
fn stopped_at_its_fold(v: &[S; 3]) -> S {
    let one = S::from_f64(1.0);
    let q = |a: f64, b: f64| one / (S::from_f64(a) * S::from_f64(b));
    let l = |a: f64| one / S::from_f64(a);
    let p = (0..6).fold(l(1.21), |acc, i| {
        acc * v[1] + l(1.3 + 0.1 * f64::from(i)) * v[2]
    });
    (S::sin_of_a_twelfth() * (q(1.1, 1.3) * v[0]) + q(0.7, 0.9) * v[0]) * (p - p * S::from_f64(0.5))
}

/// A form raised to `n` two ways, a zero that the ring alone proves: its
/// coefficients are thirds, or dyadic, each a unit of the ring's work.
fn two_ways(v: &[S; 3], (n, k, dyadic): (usize, f64, bool)) -> S {
    let third = S::from_f64(1.0 / 3.0);
    let q = |c: f64| {
        let c = S::from_f64(c);
        if dyadic { c } else { c / third }
    };
    let form = || q(0.7 + k) + q(0.9) * v[1] + q(1.1) * v[2];
    let chain = |m: usize| (1..m).fold(form(), |acc, _| acc * form());
    chain(n) - chain(n / 2) * chain(n - n / 2)
}

/// **An ask is proved or left open by itself, also where its part was asked
/// first and stopped at its fold.** The margin comes to 8,388,520 units, 88
/// under [`RING_WORK`], filled up to it by zeros of known price. The part
/// stands in it free of charge, a first form that met no stop as it was
/// built. Red with the stop of the root's fold noted on the root's node: the
/// margin asked second then pays for the part, and is left open.
#[test]
fn a_part_that_stops_at_its_fold_costs_a_later_ask_nothing() {
    let drives = SymRetry {
        bits: Some(1024),
        ..SymRetry::kept_atom()
    };
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let dear = [17, 12, 8, 8, 6, 5, 5].map(|n| (n, false));
    let cheap = [8, 8, 8, 8, 8, 8, 8, 8, 8, 7].map(|n| (n, true));
    for part_first in [false, true] {
        let read = with_session_retry(budget, SymRules::shipped(), drives, || {
            let v = vars();
            let part = stopped_at_its_fold(&v);
            let mut whole = two_ways(&v, (5, 0.0, false)) * (S::from_f64(1.0) + part);
            let mut k = 0.013;
            for (n, dyadic) in dear.into_iter().chain(cheap) {
                whole = whole + two_ways(&v, (n, k, dyadic));
                k += 0.0017;
            }
            if part_first {
                assert_eq!(discharge_in(part.node(), Path::Decision), None);
            }
            let before = form::Mark::now();
            let proof = discharge_in(whole.node(), Path::Decision);
            (proof.is_some(), before.since().spent)
        });
        assert_eq!(read.0, (true, 8_388_520), "its part first: {part_first}");
        assert!(read.0.1 <= RING_WORK);
    }
}
