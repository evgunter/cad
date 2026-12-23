//! **A session whose brackets changed answers as a fresh one**: the
//! differential behind [`Session::bracket`](super::Session). A random
//! margin is asked over a sequence of boxes in one session, each a
//! bracket recorded first or moved, and each answer is compared with a
//! session opened over that box alone. What differs was read over an
//! earlier box.

test_utils::gated_to![
    "crates/geom-core/src/sym.rs",
    "crates/geom-core/src/sym/point.rs",
    "crates/geom-core/src/sym/signed.rs",
];

use super::*;
use crate::interval::Interval;
use test_utils::fuzz::{self, Rng};

type S = Sym<Interval>;

const NAMES: [&str; 4] = ["x", "y", "z", "w"];

/// Each parameter's bracket, `None` for one minted with none.
type Boxes = [Option<(f64, f64)>; 4];

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

/// The four parameters over `boxes`, bound in the installed session.
fn bind(boxes: &Boxes) -> [S; 4] {
    core::array::from_fn(|i| {
        let symbol = ParamSymbol::new(test_utils::symbol_id(NAMES[i]));
        match boxes[i] {
            Some((lo, hi)) => Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi),
            None => Sym::param(symbol, Interval::from_bounds(-3.0, 3.0)),
        }
    })
}

fn a_bracket(rng: &mut Rng) -> (f64, f64) {
    const ENDS: [f64; 8] = [-2.0, -1.0, -0.5, 0.0, 0.25, 1.0, 2.0, 3.0];
    let (a, b) = (ENDS[rng.below(8)], ENDS[rng.below(8)]);
    (a.min(b), a.max(b))
}

/// An expression over the parameters, rich in the ops that take an arm.
fn expression(rng: &mut Rng, leaves: &[S; 4], depth: u32) -> S {
    if depth == 0 || rng.below(6) == 0 {
        return match rng.below(6) {
            4 => S::from_f64(1.0),
            5 => S::from_f64(0.5),
            k => leaves[k],
        };
    }
    let a = expression(rng, leaves, depth - 1);
    let mut next = || expression(rng, leaves, depth - 1);
    let (b, c) = (next(), next());
    match rng.below(12) {
        0 => a + b,
        1 => a - b,
        2 => a * b,
        3 | 4 => a.select_le_zero(b, c),
        5 | 6 => a.max(b),
        7 => a.min(b),
        8 => a.abs(),
        9 => a.sin(),
        10 => (a * a).sqrt(),
        _ => a.atan().cos(),
    }
}

/// A margin that is zero on one arm of a decision and seldom on the
/// other: a selected value less one of its arms, directly or under a
/// rule of the algebra.
fn margin(seed: u64, leaves: &[S; 4]) -> S {
    let rng = &mut Rng::from_seed(seed);
    let shape = rng.below(6);
    let d = expression(rng, leaves, 2);
    let b = expression(rng, leaves, 2);
    let c = expression(rng, leaves, 1);
    let s = d.select_le_zero(b, c);
    match shape {
        0 => s - b,
        1 => s - c,
        2 => s.sin() * s.sin() + b.cos() * b.cos() - S::from_f64(1.0),
        3 => (b.max(c) - b) * d,
        4 => (s * s).sqrt() - b.abs(),
        _ => b.max(c).atan().cos() - c.atan().cos(),
    }
}

/// What the tier says of `m` over the brackets the session holds:
/// whether the point reading refutes it, and what proves it zero.
fn answer(m: S) -> (bool, Option<(Rung, u8)>) {
    note_witness(crate::Witness::Exact);
    (
        point::refutes(m.node()),
        discharge_in(m.node(), Path::Decision),
    )
}

/// **The differential** (a counterexample search: the seed varies), in a
/// session of its own and in one on a drive's table that every case
/// shares. Half the cases bind each box in an inner node scope first, so
/// the enclosing scope is asked after a move it did not make.
#[test]
fn a_session_after_its_brackets_change_answers_as_a_fresh_one() {
    let mut rng = fuzz::start("a session after its brackets change");
    let rules = SymRules::shipped();
    let retry = SymRetry {
        bits: Some(512),
        ..SymRetry::none()
    };
    let drive = Arc::new(DriveMemo::new(budget(), rules));
    for case in 0..fuzz::scaled(40) {
        let asked = rng.next_u64();
        let (nested, on_the_drive) = (rng.below(2) == 0, rng.below(2) == 0);
        let mut boxes: Boxes =
            core::array::from_fn(|_| (rng.below(4) != 0).then(|| a_bracket(&mut rng)));
        let mut steps = vec![boxes];
        for _ in 0..3 {
            boxes[rng.below(4)] = Some(a_bracket(&mut rng));
            steps.push(boxes);
        }
        let ask = |b: &Boxes| answer(margin(asked, &bind(b)));
        let walk = || -> Vec<_> {
            steps
                .iter()
                .map(|b| {
                    if nested {
                        let _ = MintScope::current().child(&[1]).node([], || ask(b));
                    }
                    ask(b)
                })
                .collect()
        };
        let moved = if on_the_drive {
            with_session_memo_retry(budget(), rules, retry, &drive, walk).0
        } else {
            with_session_retry(budget(), rules, retry, walk).0
        };
        for (step, (b, moved)) in steps.iter().zip(&moved).enumerate() {
            let (fresh, _) = with_session_retry(budget(), rules, retry, || ask(b));
            assert_eq!(
                *moved,
                fresh,
                "case {case} (margin {asked:#x}, nested {nested}, drive {on_the_drive}), step \
                 {step} of {steps:?}: {}",
                fuzz::replay()
            );
        }
    }
}
