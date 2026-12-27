//! Review probes of the ring attempt (never merged).
use std::rc::Rc;

use num_bigint::BigInt;
use test_utils::fuzz::Rng;

use super::*;
use crate::Interval;

type S = Sym<Interval>;

#[derive(Debug)]
enum E {
    L(f64),
    V(usize),
    Add(P, P),
    Sub(P, P),
    Mul(P, P),
    Div(P, P),
    Sqrt(P),
    SinAtan(P),
    CosAtan(P),
    Sin(P),
    Cos(P),
    Twelfth,
    Max(P, P),
}
type P = Rc<E>;
use E::*;

fn eval<T: Real>(e: &P, v: &[T]) -> T {
    let r = |e: &P| eval(e, v);
    match &**e {
        L(x) => T::from_f64(*x),
        V(i) => v[*i],
        Add(a, b) => r(a) + r(b),
        Sub(a, b) => r(a) - r(b),
        Mul(a, b) => r(a) * r(b),
        Div(a, b) => r(a) / r(b),
        Sqrt(a) => r(a).sqrt(),
        SinAtan(a) => r(a).atan().sin(),
        CosAtan(a) => r(a).atan().cos(),
        Sin(a) => r(a).sin_cos().0,
        Cos(a) => r(a).sin_cos().1,
        Twelfth => T::sin_of_a_twelfth(),
        Max(a, b) => r(a).max(r(b)),
    }
}

/// Exact, over the field operations.
fn exact(e: &P, v: &[(BigInt, BigInt)]) -> Option<(BigInt, BigInt)> {
    let r = |e: &P| exact(e, v);
    let zero = BigInt::from(0);
    Some(match &**e {
        L(x) => {
            let (neg, m, k) = crate::exact::decompose(*x)?;
            let mut n = BigInt::from(m);
            if neg {
                n = -n;
            }
            if k >= 0 {
                (n << (k as usize), BigInt::from(1))
            } else {
                (n, BigInt::from(1) << ((-k) as usize))
            }
        }
        V(i) => v[*i].clone(),
        Add(a, b) => {
            let ((n, d), (m, e)) = (r(a)?, r(b)?);
            (n * &e + m * &d, d * e)
        }
        Sub(a, b) => {
            let ((n, d), (m, e)) = (r(a)?, r(b)?);
            (n * &e - m * &d, d * e)
        }
        Mul(a, b) => {
            let ((n, d), (m, e)) = (r(a)?, r(b)?);
            (n * m, d * e)
        }
        Div(a, b) => {
            let ((n, d), (m, e)) = (r(a)?, r(b)?);
            if m == zero {
                return None;
            }
            (n * e, d * m)
        }
        Twelfth => (BigInt::from(1), BigInt::from(2)),
        Max(a, b) => {
            let ((n, d), (m, e)) = (r(a)?, r(b)?);
            let (x, y) = (&n * &e, &m * &d);
            // Signs of the denominators.
            let flip = (d < zero) != (e < zero);
            if (x >= y) != flip { (n, d) } else { (m, e) }
        }
        _ => return None,
    })
}

fn lit(rng: &mut Rng) -> f64 {
    match rng.below(10) {
        0 => 1.0 / 3.0,
        1 => 0.5,
        2 => 2.0,
        3 => 1.7,
        4 => 2f64.powi(-200),
        _ => 0.2 + rng.unit(),
    }
}

fn draw(rng: &mut Rng, pool: &[P], depth: usize, alg: bool) -> P {
    if depth == 0 || rng.below(10) == 0 {
        return if rng.below(3) == 0 {
            Rc::new(L(lit(rng)))
        } else {
            pool[rng.below(pool.len())].clone()
        };
    }
    let a = draw(rng, pool, depth - 1, alg);
    let b = draw(rng, pool, depth - 1, alg);
    let k = if alg { 13 } else { 20 };
    Rc::new(match rng.below(k) {
        0..=2 => Add(a, b),
        3 => Sub(a, b),
        4..=8 => Mul(a, b),
        9 | 10 => {
            let c = Rc::new(L(1.1 + rng.unit()));
            Div(a, Rc::new(Add(c, Rc::new(Mul(b.clone(), b)))))
        }
        11 => Div(a, Rc::new(L(1.0 / (1.0 + rng.unit())))),
        12 => Mul(a, Rc::new(Add(b, Rc::new(Twelfth)))),
        13 | 14 => Sqrt(Rc::new(Add(
            Rc::new(Mul(a.clone(), a)),
            Rc::new(Mul(b.clone(), b)),
        ))),
        15 => SinAtan(a),
        16 => CosAtan(a),
        17 => Sin(Rc::new(Add(a, b))),
        18 => Cos(a),
        _ => Max(a, b),
    })
}

/// The same real, spelled otherwise.
fn again(rng: &mut Rng, e: &P) -> P {
    let n = |x| Rc::new(x);
    let go = |rng: &mut Rng, x: &P| again(rng, x);
    match &**e {
        L(_) | V(_) => {
            if rng.below(6) == 0 {
                let k = n(L(1.0 + rng.unit()));
                n(Div(n(Mul(e.clone(), k.clone())), k))
            } else {
                e.clone()
            }
        }
        Twelfth => {
            if rng.below(2) == 0 {
                n(L(0.5))
            } else {
                e.clone()
            }
        }
        Add(a, b) => {
            let (a, b) = (go(rng, a), go(rng, b));
            match rng.below(3) {
                0 => n(Add(b, a)),
                1 => n(Sub(b, n(Sub(n(L(0.0)), a)))),
                _ => n(Add(a, b)),
            }
        }
        Sub(a, b) => {
            let (a, b) = (go(rng, a), go(rng, b));
            if rng.below(2) == 0 {
                n(Sub(a, b))
            } else {
                n(Add(a, n(Mul(n(L(-1.0)), b))))
            }
        }
        Mul(a, b) => {
            let (a, b) = (go(rng, a), go(rng, b));
            match (rng.below(4), &*b, &*a) {
                (0, _, _) => n(Mul(b, a)),
                (1 | 2, Add(c, d), _) => n(Add(
                    n(Mul(a.clone(), c.clone())),
                    n(Mul(a, d.clone())),
                )),
                (1 | 2, Mul(c, d), _) => n(Mul(n(Mul(a, c.clone())), d.clone())),
                (1 | 2, _, Div(c, d)) => n(Div(n(Mul(c.clone(), b)), d.clone())),
                _ => n(Mul(a, b)),
            }
        }
        Div(a, b) => {
            let (a, b) = (go(rng, a), go(rng, b));
            if rng.below(3) == 0 {
                n(Mul(a, n(Div(n(L(1.0)), b))))
            } else {
                n(Div(a, b))
            }
        }
        Sqrt(a) => n(Sqrt(go(rng, a))),
        SinAtan(a) => {
            let a = go(rng, a);
            if rng.below(2) == 0 {
                n(Mul(a.clone(), n(CosAtan(a))))
            } else {
                n(SinAtan(a))
            }
        }
        CosAtan(a) => n(CosAtan(go(rng, a))),
        Sin(a) => n(Sin(go(rng, a))),
        Cos(a) => n(Cos(go(rng, a))),
        Max(a, b) => n(Max(go(rng, a), go(rng, b))),
    }
}

/// `e` with its last literal on some path moved by one ulp.
fn moved(rng: &mut Rng, e: &P) -> P {
    let n = |x| Rc::new(x);
    match &**e {
        L(x) => n(L(x.next_up())),
        V(_) | Twelfth => n(Add(e.clone(), n(L(2f64.powi(-60))))),
        Add(a, b) => {
            if rng.below(2) == 0 {
                n(Add(moved(rng, a), b.clone()))
            } else {
                n(Add(a.clone(), moved(rng, b)))
            }
        }
        Sub(a, b) => n(Sub(moved(rng, a), b.clone())),
        Mul(a, b) => {
            if rng.below(2) == 0 {
                n(Mul(moved(rng, a), b.clone()))
            } else {
                n(Mul(a.clone(), moved(rng, b)))
            }
        }
        Div(a, b) => n(Div(moved(rng, a), b.clone())),
        _ => n(Add(e.clone(), n(L(1e-3)))),
    }
}

fn vars() -> Vec<S> {
    ["x", "y", "z"]
        .map(|name| {
            let (lo, hi) = (0.5 - 1e-3, 0.5 + 1e-3);
            S::param_over(
                ParamSymbol::new(test_utils::symbol_id(name)),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        })
        .to_vec()
}

fn past(id: SymId) -> bool {
    SESSION.with(|s| {
        let s = s.borrow();
        s.as_ref().unwrap().node.node_forms.ring_past.contains_key(&id)
    })
}

/// What an ask of `m` answers: the proof, whether it is past the bound, the
/// work where it is not.
fn ask(m: S) -> (Option<(Rung, u8)>, bool, u64) {
    let before = form::Mark::now();
    let proof = discharge_in(m.node(), Path::Decision);
    let past = past(m.node());
    if env("RV_ONLY", u64::MAX) != u64::MAX {
        SESSION.with(|s| {
            let s = s.borrow();
            let s = s.as_ref().unwrap();
            let of = |k| (s.lost_at(k, m.node()).stopped, s.first_form(k, m.node()).map(|f| (f.num.terms().len(), f.den.terms().len())));
            println!("  ask {:x} early {:?} door {:?} ring early {:?} door {:?} spent {}", m.node().bits() >> 100, of(WalkKind::Early), of(WalkKind::Door), s.node.node_forms.ring_early.get(&m.node()), s.node.node_forms.ring_door.get(&m.node()), before.since().spent);
        });
    }
    (proof, past, if past { 0 } else { before.since().spent })
}

/// Whether the real `e` is certainly no identity.
fn not_zero(e: &P) -> bool {
    let q = |n: i64, d: i64| (BigInt::from(n), BigInt::from(d));
    let at = [q(5001, 10007), q(4999, 10009), q(2501, 5003)];
    if let Some((n, _)) = exact(e, &at) {
        return n != BigInt::from(0);
    }
    [[0.5003, 0.4997, 0.5001], [0.4995, 0.5009, 0.5], [0.4999, 0.5, 0.4991]]
        .iter()
        .any(|at| eval::<f64>(e, at).abs() > 1e-7)
}

/// The ring's forms built again from nothing, no allowance open.
fn ring_forms_otherwise(attempt: usize, bits: u64) -> usize {
    SESSION.with(|s| {
        let mut s = s.borrow_mut();
        let sess = s.as_mut().unwrap();
        sess.trig_closed.clear();
        sess.reductions.clear();
        sess.reductions_held = 0;
        let kept = sess.budget;
        sess.budget = attempt_budget(kept, bits);
        let mut other = 0;
        for kind in [WalkKind::Early, WalkKind::Door] {
            let Some(r) = sess.node.node_forms.retries.get(attempt - 1) else {
                continue;
            };
            let held = match kind {
                WalkKind::Door => r.door.clone(),
                _ => r.early.clone(),
            };
            let mut memo = IdMap::default();
            for (id, f) in held {
                let g = rational::with_coeff_bound(bits, || {
                    form_in(sess, &mut memo, id, kind, Pass::Wider)
                });
                other += usize::from(g != f);
            }
        }
        sess.budget = kept;
        other
    })
}

fn env(k: &str, d: u64) -> u64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

/// Order, soundness and memos of drawn asks.
#[test]
fn probe_order_and_truth() {
    let (cases, seed) = (env("RV_CASES", 300), env("RV_SEED", 1));
    let algebraic = env("RV_ALG", 0) == 1;
    let (mut proofs, mut ring, mut pasts, mut asked, mut lost_order, mut work_order, mut false_, mut memo_bad) =
        (0, 0, 0, 0, 0, 0, 0, 0);
    let mut notzero = 0;
    let only = env("RV_ONLY", u64::MAX);
    for case in 0..cases {
        if only != u64::MAX && case != only {
            continue;
        }
        let mut rng = Rng::from_seed(seed.wrapping_mul(0x9E37_79B9).wrapping_add(case));
        let bound = [RING_WORK, 20_000, 3000, 400][rng.below(4)];
        RING_WORK_PROBE.set(bound);
        let budget = SymBudget {
            max_terms: [4096, 1024, 256][rng.below(3)],
            max_degree: [128, 128, 12][rng.below(3)],
        };
        let kept = rng.below(2) == 0;
        let ladder = SymRetry {
            bits: Some(1024),
            ..if kept { SymRetry::kept_atom() } else { SymRetry::none() }
        };
        let attempt = if kept { 3 } else { 1 };
        let mut pool: Vec<P> = (0..3).map(|i| Rc::new(V(i))).collect();
        for _ in 0..4 {
            let next = draw(&mut rng, &pool, 2, algebraic);
            pool.push(next);
        }
        let mut margins: Vec<P> = Vec::new();
        for i in 0..4 {
            let e = draw(&mut rng, &pool, 3, algebraic);
            let f = again(&mut rng, &e);
            let f = if rng.below(4) == 0 { moved(&mut rng, &f) } else { f };
            let m = Rc::new(Sub(e, f));
            // One over another: a parent of an earlier ask.
            margins.push(if i > 0 && rng.below(3) == 0 {
                let under = margins[rng.below(margins.len())].clone();
                Rc::new(Add(m, Rc::new(Mul(under, pool[3].clone()))))
            } else {
                m
            });
        }
        let reg = rng.below(2) == 0;
        let (ra, rb) = (rng.below(pool.len()), rng.below(pool.len()));
        let run = |order: &[usize]| {
            with_session_retry(budget, SymRules::shipped(), ladder, || {
                let v = vars();
                SESSION.with(|s| s.borrow_mut().as_mut().unwrap().witness = Some(crate::Witness::Exact));
                if reg {
                    let (a, b) = (eval(&pool[ra], &v), eval(&pool[rb], &v));
                    let (one, two) = ((a * b).node(), (b * a).node());
                    SESSION.with(|s| {
                        s.borrow_mut().as_mut().unwrap().record_identity(one, two);
                    });
                }
                let out: Vec<_> = order.iter().map(|&i| ask(eval(&margins[i], &v))).collect();
                (out, ring_forms_otherwise(attempt, 1024))
            })
            .0
        };
        let alone: Vec<_> = (0..4).map(|i| run(&[i]).0[0]).collect();
        for (i, a) in alone.iter().enumerate() {
            asked += 1;
            pasts += usize::from(a.1);
            let nz = not_zero(&margins[i]);
            notzero += usize::from(nz);
            if let Some((_, at)) = a.0 {
                proofs += 1;
                ring += usize::from(usize::from(at) == attempt);
            }
        }
        for _ in 0..3 {
            let order: Vec<usize> = (0..7).map(|_| rng.below(4)).collect();
            let (got, bad) = run(&order);
            if bad > 0 {
                memo_bad += 1;
                println!("MEMO case {case} order {order:?}: {bad} forms otherwise");
            }
            for (&i, g) in order.iter().zip(&got) {
                if g.0.is_some() && not_zero(&margins[i]) {
                    false_ += 1;
                    println!("FALSE PROOF case {case} margin {i} {g:?}: {:?}", margins[i]);
                }
                if g.0 != alone[i].0 {
                    lost_order += 1;
                    println!("ORDER case {case} {order:?} margin {i} bound {bound}: {g:?} alone {:?}", alone[i]);
                } else if g.2 != alone[i].2 {
                    work_order += 1;
                    if work_order < 6 {
                        println!("WORK case {case} {order:?} margin {i} bound {bound}: {g:?} alone {:?}", alone[i]);
                    }
                }
            }
        }
    }
    RING_WORK_PROBE.set(RING_WORK);
    println!("asked {asked} proofs {proofs} ring {ring} past {pasts} notzero {notzero}; order {lost_order} work {work_order} false {false_} memo {memo_bad}");
}

/// `(sin(π/6)·A·x + B·x)·(a polynomial)`: built within 256 bits, and the fold
/// of the sine where the form is read is not.
fn settled_at_the_root(v: &[S]) -> S {
    let q = |a: f64, b: f64| S::from_f64(1.0) / (S::from_f64(a) * S::from_f64(b));
    let l = |a: f64| S::from_f64(1.0) / S::from_f64(a);
    let poly = (0..6).fold(l(1.21), |acc, i| {
        acc * v[1] + l(1.3 + 0.1 * f64::from(i)) * v[2]
    });
    (S::sin_of_a_twelfth() * (q(1.1, 1.3) * v[0]) + q(0.7, 0.9) * v[0]) * (poly - poly * S::from_f64(0.5))
}

/// A form raised to `n` two ways, a zero that only the ring proves.
fn two_ways(v: &[S], n: usize, k: f64, dyadic: bool) -> S {
    let q = |c: f64| if dyadic { S::from_f64(c) } else { S::from_f64(c) / S::from_f64(1.0 / 3.0) };
    let form = || q(0.7 + k) + q(0.9) * v[1] + q(1.1) * v[2];
    let chain = |m: usize| (1..m).fold(form(), |acc, _| acc * form());
    chain(n) - chain(n / 2) * chain(n - n / 2)
}

/// **An ask is proved or left open by what was asked before it.** The fold of
/// `sin(π/6)` at a walk's root is noted on the root's node (`walk`), and a node
/// built over it later carries the note: the part is then built again at the
/// wider ring and counted. At the shipped `RING_WORK` and the drive's budget.
#[test]
fn probe_the_roots_fold_makes_the_order_count() {
    let session = |f: &dyn Fn(&[S]) -> (Option<(Rung, u8)>, bool, u64)| {
        with_session_retry(
            SymBudget { max_terms: 4096, max_degree: 128 },
            SymRules::shipped(),
            SymRetry { bits: Some(1024), ..SymRetry::kept_atom() },
            || f(&vars()),
        )
        .0
    };
    let whole = |v: &[S], pads: &[(usize, f64, bool)]| {
        let one = S::from_f64(1.0);
        let part = settled_at_the_root(v);
        pads.iter().fold(two_ways(v, 5, 0.0, false) * (one + part), |acc, &(n, k, d)| acc + two_ways(v, n, k, d))
    };
    // Fill up to just under the bound, by pads of known price.
    let mut pads: Vec<(usize, f64, bool)> = Vec::new();
    let mut held = session(&|v| ask(whole(v, &[]))).2;
    let mut menu: Vec<(u64, usize, bool)> = [(17, false), (14, false), (12, false), (10, false), (8, false), (7, false), (6, false), (5, false), (8, true), (7, true), (6, true)]
        .map(|(n, d)| (session(&|v| ask(two_ways(v, n, 0.013, d))).2, n, d))
        .to_vec();
    menu.sort_by_key(|m| std::cmp::Reverse(m.0));
    println!("menu {menu:?}");
    let mut k = 0.013;
    for &(price, n, d) in &menu {
        while price > 0 && held + price + 40 < RING_WORK {
            pads.push((n, k, d));
            k += 0.0017;
            held = session(&|v| ask(whole(v, &pads))).2;
            if held == 0 {
                pads.pop();
                held = session(&|v| ask(whole(v, &pads))).2;
                break;
            }
        }
    }
    let alone = session(&|v| ask(whole(v, &pads)));
    let after = session(&|v| {
        let part = ask(settled_at_the_root(v));
        println!("the part, asked first: {part:?}");
        ask(whole(v, &pads))
    });
    println!("{} pads; RING_WORK {RING_WORK}; alone {alone:?}; after its part {after:?}", pads.len());
}

/// What the dearest ask within the bound takes in time, by the shape of its
/// coefficients: dyadic ones are one unit an operation.
#[test]
fn probe_time_of_a_unit() {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let rungs = [("none", None), ("ring", Some(1024))];
    for (what, dyadic) in [("dyadic", true), ("thirds", false)] {
        for terms in [2usize, 3, 4] {
            for n in [6usize, 8, 10, 12, 16, 20] {
                let mut line = format!("{what} vars {} power {n}:", terms - 1);
                for (_name, bits) in rungs {
                    let t = std::time::Instant::now();
                    let (out, _) = with_session_retry(budget, SymRules::shipped(), SymRetry { bits, ..SymRetry::none() }, || {
                        let v = vars();
                        let q = |c: f64| if dyadic { S::from_f64(c) } else { S::from_f64(c) / S::from_f64(1.0 / 3.0) };
                        let form = || (1..terms).fold(q(0.7), |acc, i| acc + q(0.9 + 0.1 * i as f64) * v[i - 1]);
                        let chain = |k: usize| (1..k).fold(form(), |acc, _| acc * form());
                        ask(chain(n) - chain(n / 2) * chain(n - n / 2) + S::from_f64(1e-3) * v[0])
                    });
                    line += &format!("  {:.3} s {:?}", t.elapsed().as_secs_f64(), (out.1, out.2));
                }
                println!("{line}");
            }
        }
    }
}

/// Many dyadic products in one ask: units and seconds.
#[test]
fn probe_dyadic_ask() {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    for dyadic in [true, false] {
        for pieces in [1usize, 4, 16, 64, 128] {
            let mut line = format!("dyadic {dyadic} pieces {pieces}:");
            for bits in [None, Some(1024)] {
                let t = std::time::Instant::now();
                let (out, _) = with_session_retry(budget, SymRules::shipped(), SymRetry { bits, ..SymRetry::kept_atom() }, || {
                    let v = vars();
                    let piece = |k: f64| {
                        let q = |c: f64| if dyadic { S::from_f64(c + k) } else { S::from_f64(c + k) / S::from_f64(1.0 / 3.0) };
                        let form = || q(0.7) + q(0.9) * v[0] + q(1.1) * v[1] + q(1.3) * v[2];
                        let chain = |m: usize| (1..m).fold(form(), |acc, _| acc * form());
                        chain(16) - chain(8) * chain(8)
                    };
                    ask((0..pieces).fold(S::from_f64(1e-3) * v[0], |acc, i| acc + piece(0.0011 * i as f64)))
                });
                line += &format!("  {:.3} s {:?}", t.elapsed().as_secs_f64(), (out.1, out.2));
            }
            println!("{line}");
        }
    }
}

/// How wide a constant a common factor may hold and still be cancelled under
/// a sine: `sin((k + x)(1 + y)/(k + x)) − sin(1 + y)`, `k` of `53·n` bits over
/// as many.
#[test]
fn probe_the_width_of_a_gcd() {
    for n in 1..=16usize {
        let mut line = format!("{} bits:", 53 * n);
        for bits in [512, 1024, 2048, 4096] {
            let (out, _) = with_session_retry(
                SymBudget { max_terms: 1 << 16, max_degree: 128 },
                SymRules::shipped(),
                SymRetry { bits: Some(bits), ..SymRetry::none() },
                || {
                    let v = vars();
                    let k = (0..n).fold(S::from_f64(1.0), |acc, i| {
                        acc * (S::from_f64(1.1 + 0.037 * i as f64) / S::from_f64(1.7 + 0.041 * i as f64))
                    });
                    let one = S::from_f64(1.0);
                    let quotient = (k + v[0]) * (one + v[1]) / (k + v[0]);
                    let plain = (k + v[0]) * (one + v[1]) - (k + v[0]) - (k + v[0]) * v[1];
                    [quotient.sin_cos().0 - (one + v[1]).sin_cos().0, plain].map(|m| ask(m).0.is_some())
                },
            );
            line += &format!("  {bits}: under a sine {}, beside {}", out[0], out[1]);
        }
        println!("{line}");
    }
}
