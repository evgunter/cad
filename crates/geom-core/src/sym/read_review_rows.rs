//! Reviewer rows for the read door: a member-sampling probe over random
//! expression graphs, and the door's decision against members' own.

use super::super::{ParamSymbol, Sym, SymBudget, SymRules, with_session_rules};
use super::*;
use crate::predicate::{Band, Sign};
use crate::test_support::RawEnds as _;
use crate::tolerance::Tol;

type S = Sym<Interval>;

#[derive(Clone, Copy, Debug)]
enum Op {
    P(usize),
    L(f64),
    /// A place of this number ([`Real::from_place`]).
    Place(f64),
    Pi,
    Add(usize, usize),
    Sub(usize, usize),
    Mul(usize, usize),
    Div(usize, usize),
    Neg(usize),
    Sqrt(usize),
    Powi(usize, i32),
    Sin(usize),
    Cos(usize),
    Tan(usize),
    Atan(usize),
    Asin(usize),
    Acos(usize),
    LessSin(usize),
    Abs(usize),
    Min(usize, usize),
    Max(usize, usize),
    Sel(usize, usize, usize),
    Floor(usize),
    Copysign(usize, usize),
    Atan2(usize, usize),
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.unit() * (hi - lo)
    }
}

fn graph(rng: &mut Rng, np: usize) -> Vec<Op> {
    let mut g: Vec<Op> = (0..np).map(Op::P).collect();
    let n = 3 + rng.below(22);
    for _ in 0..n {
        let len = g.len();
        // Bias operands toward recent nodes and parameters (shared paths).
        let pick = |rng: &mut Rng| {
            if rng.below(3) == 0 {
                rng.below(np)
            } else {
                len - 1 - rng.below(len.min(6))
            }
        };
        let (a, b, c) = (pick(rng), pick(rng), pick(rng));
        let op = match rng.below(34) {
            0..=1 => {
                let scale = [1e-12, 1e-6, 1e-3, 0.1, 1.0, 1.0, 1.0, 3.0, 1e3, 1e9][rng.below(10)];
                Op::L(rng.range(-2.0, 2.0) * scale)
            }
            2 => Op::L([0.0, 1.0, -1.0, 0.5, 2.0][rng.below(5)]),
            3 => Op::Pi,
            4..=7 => Op::Add(a, b),
            8..=11 => Op::Sub(a, b),
            12..=16 => Op::Mul(a, b),
            17..=18 => Op::Div(a, b),
            19 => Op::Neg(a),
            20..=21 => Op::Sqrt(a),
            22 => Op::Powi(a, [-2, -1, 0, 1, 2, 3, 4][rng.below(7)]),
            23 => Op::Sin(a),
            24 => Op::Cos(a),
            25 => [Op::Tan(a), Op::Atan(a), Op::LessSin(a)][rng.below(3)],
            26 => [Op::Asin(a), Op::Acos(a)][rng.below(2)],
            27 => Op::Abs(a),
            28 => Op::Min(a, b),
            29 => Op::Max(a, b),
            30 => Op::Sel(a, b, c),
            31 => [Op::Floor(a), Op::Copysign(a, b)][rng.below(2)],
            _ => Op::Atan2(a, b),
        };
        g.push(op);
    }
    g
}

fn eval<T: Real>(g: &[Op], p: &[T]) -> Vec<T> {
    let mut v: Vec<T> = Vec::with_capacity(g.len());
    for op in g {
        let x = match *op {
            Op::P(i) => p[i],
            Op::L(x) => T::from_f64(x),
            Op::Place(x) => T::from_place(x),
            Op::Pi => T::pi(),
            Op::Add(a, b) => v[a] + v[b],
            Op::Sub(a, b) => v[a] - v[b],
            Op::Mul(a, b) => v[a] * v[b],
            Op::Div(a, b) => v[a] / v[b],
            Op::Neg(a) => -v[a],
            Op::Sqrt(a) => v[a].sqrt(),
            Op::Powi(a, e) => Real::powi(v[a], e),
            Op::Sin(a) => v[a].sin(),
            Op::Cos(a) => v[a].cos(),
            Op::Tan(a) => v[a].tan(),
            Op::Atan(a) => v[a].atan(),
            Op::Asin(a) => v[a].asin(),
            Op::Acos(a) => v[a].acos(),
            Op::LessSin(a) => v[a].less_sin(),
            Op::Abs(a) => v[a].abs(),
            Op::Min(a, b) => Real::min(v[a], v[b]),
            Op::Max(a, b) => Real::max(v[a], v[b]),
            Op::Sel(c, a, b) => v[c].select_le_zero(v[a], v[b]),
            Op::Floor(a) => v[a].floor(),
            Op::Copysign(a, b) => v[a].copysign(v[b]),
            Op::Atan2(a, b) => Real::atan2(v[a], v[b]),
        };
        v.push(x);
    }
    v
}

/// A member's value at `f64` with RELAXED domains: an argument outside
/// an operation's domain by more than `TOL` is NaN (the real is
/// undefined there, beyond any rounding of this evaluation); one
/// outside by less is clamped. Only the arm a `select` takes is read.
fn evalf(g: &[Op], p: &[f64]) -> Vec<f64> {
    const TOL: f64 = 1e-6;
    let mut v: Vec<f64> = Vec::with_capacity(g.len());
    for op in g {
        let x = match *op {
            Op::P(i) => p[i],
            Op::L(x) | Op::Place(x) => x,
            Op::Pi => core::f64::consts::PI,
            Op::Add(a, b) => v[a] + v[b],
            Op::Sub(a, b) => v[a] - v[b],
            Op::Mul(a, b) => v[a] * v[b],
            Op::Div(a, b) => {
                if v[b] == 0.0 {
                    f64::NAN
                } else {
                    v[a] / v[b]
                }
            }
            Op::Neg(a) => -v[a],
            Op::Sqrt(a) => {
                if v[a] < -TOL * (1.0 + v[a].abs()) {
                    f64::NAN
                } else {
                    v[a].max(0.0).sqrt()
                }
            }
            Op::Powi(a, e) => {
                if e < 0 && v[a] == 0.0 {
                    f64::NAN
                } else {
                    v[a].powi(e)
                }
            }
            Op::Sin(a) => v[a].sin(),
            Op::Cos(a) => v[a].cos(),
            Op::Tan(a) => v[a].tan(),
            Op::Atan(a) => v[a].atan(),
            Op::Asin(a) => {
                if v[a].abs() > 1.0 + TOL {
                    f64::NAN
                } else {
                    v[a].clamp(-1.0, 1.0).asin()
                }
            }
            Op::Acos(a) => {
                if v[a].abs() > 1.0 + TOL {
                    f64::NAN
                } else {
                    v[a].clamp(-1.0, 1.0).acos()
                }
            }
            Op::LessSin(a) => v[a] - v[a].sin(),
            Op::Abs(a) => v[a].abs(),
            Op::Min(a, b) => {
                if v[a].is_nan() || v[b].is_nan() {
                    f64::NAN
                } else {
                    v[a].min(v[b])
                }
            }
            Op::Max(a, b) => {
                if v[a].is_nan() || v[b].is_nan() {
                    f64::NAN
                } else {
                    v[a].max(v[b])
                }
            }
            Op::Sel(c, a, b) => {
                if v[c].is_nan() {
                    f64::NAN
                } else if v[c] <= 0.0 {
                    v[a]
                } else {
                    v[b]
                }
            }
            Op::Floor(a) => v[a].floor(),
            Op::Copysign(a, b) => {
                if v[b].is_nan() {
                    f64::NAN
                } else {
                    v[a].abs().copysign(v[b])
                }
            }
            Op::Atan2(a, b) => {
                if v[a] == 0.0 && v[b] == 0.0 {
                    f64::NAN
                } else {
                    v[a].atan2(v[b])
                }
            }
        };
        v.push(x);
    }
    v
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("a linear band")
}

const NAMES: [&str; 4] = ["rx", "ry", "rz", "rw"];

fn params(bx: &[(f64, f64)]) -> Vec<S> {
    bx.iter()
        .enumerate()
        .map(|(i, &(lo, hi))| {
            Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id(NAMES[i])),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        })
        .collect()
}

fn members(rng: &mut Rng, bx: &[(f64, f64)]) -> Vec<Vec<f64>> {
    let np = bx.len();
    let mut out = Vec::new();
    for corner in 0..(1usize << np) {
        out.push(
            (0..np)
                .map(|i| {
                    if corner >> i & 1 == 1 {
                        bx[i].1
                    } else {
                        bx[i].0
                    }
                })
                .collect(),
        );
    }
    out.push(bx.iter().map(|&(lo, hi)| lo + 0.5 * (hi - lo)).collect());
    for _ in 0..24 {
        out.push(
            bx.iter()
                .map(|&(lo, hi)| match rng.below(6) {
                    0 => lo,
                    1 => hi,
                    _ => (lo + rng.unit() * (hi - lo)).clamp(lo, hi),
                })
                .collect(),
        );
    }
    out
}

fn a_box(rng: &mut Rng, np: usize) -> Vec<(f64, f64)> {
    (0..np)
        .map(|_| {
            let c = rng.range(-2.0, 2.0) * [1.0, 1.0, 1.0, 1e-3, 30.0][rng.below(5)];
            let w = [0.0, 1e-9, 1e-6, 1e-3, 1e-2, 0.1, 0.3, 1.0, 2.0][rng.below(9)];
            let lo = match rng.below(8) {
                0 => 0.0,
                _ => c,
            };
            (lo, lo + w)
        })
        .collect()
}

#[derive(Default, Debug)]
struct Counts {
    /// Signs the early form settled: below the threshold, and above.
    early_decided: [u64; 2],
    graphs: u64,
    nodes: u64,
    held_read: u64,
    held_declined: u64,
    checked_read: u64,
    checked_declined: u64,
    shut: u64,
    member_checks: u64,
    disjoint: u64,
    not_inside: u64,
    checked_member_invalid: u64,
    held_member_invalid: u64,
    asks: u64,
    door_decided: u64,
    door_decided_through_a_place: u64,
    decision_conflicts: u64,
}

/// This run's seed and graph count: the seed drawn per process and
/// logged by the workspace's fuzz harness (`CAD_FUZZ_SEED` replays it),
/// the count scaled by `CAD_FUZZ_EFFORT`.
fn seeds() -> (u64, u64) {
    let s = test_utils::fuzz::seed();
    println!(
        "[fuzz] read door review rows: seed=0x{s:016x} effort={} — replay with CAD_FUZZ_SEED=0x{s:016x}",
        test_utils::fuzz::effort()
    );
    (s | 1, test_utils::fuzz::scaled(300) as u64)
}

/// **Every node of a random graph, read over a random box, encloses its
/// real at every sampled member**, under the rule the door would read it
/// under (`Held` where its value is valid, `Checked` where not). A
/// member's real is enclosed by the plain interval evaluation at that
/// point: an enclosure DISJOINT from it holds no real of that member.
#[test]
fn review_every_node_of_a_random_graph_encloses_its_members() {
    let (seed, n) = seeds();
    let mut rng = Rng(seed);
    let mut k = Counts::default();
    let mut fails: Vec<String> = Vec::new();
    for gi in 0..n {
        let np = 1 + rng.below(4);
        let g = graph(&mut rng, np);
        let bx = a_box(&mut rng, np);
        k.graphs += 1;
        let (encs, _) = with_session_rules(budget(), SymRules::shipped(), || {
            let v = eval::<S>(&g, &params(&bx));
            v.iter()
                .rev()
                .map(|m| {
                    let value = m.own_number();
                    let held = value.is_certified();
                    let domain = if held { Domain::Held } else { Domain::Checked };
                    let enc = SESSION.with(|s| {
                        let mut slot = s.borrow_mut();
                        let sess = slot.as_mut().expect("a session");
                        if !opens(sess, m.node()) {
                            return None;
                        }
                        Some(first_order(sess, m.node(), domain))
                    });
                    (value, held, enc)
                })
                .collect::<Vec<_>>()
        });
        let encs: Vec<_> = encs.into_iter().rev().collect();
        let ms = members(&mut rng, &bx);
        let at: Vec<Vec<Interval>> = ms
            .iter()
            .map(|m| {
                let p: Vec<Interval> = m.iter().map(|&x| Interval::from_bounds(x, x)).collect();
                eval::<Interval>(&g, &p)
            })
            .collect();
        let atf: Vec<Vec<f64>> = ms.iter().map(|m| evalf(&g, m)).collect();
        for (i, (value, held, enc)) in encs.iter().enumerate() {
            k.nodes += 1;
            let Some(enc) = enc else {
                k.shut += 1;
                continue;
            };
            let Some(enc) = enc else {
                if *held {
                    k.held_declined += 1;
                } else {
                    k.checked_declined += 1;
                }
                continue;
            };
            if *held {
                k.held_read += 1;
            } else {
                k.checked_read += 1;
            }
            for (mi, a) in at.iter().enumerate() {
                let a = a[i];
                k.member_checks += 1;
                if !a.is_certified() {
                    if !atf[mi][i].is_nan() {
                        // Uncertified by the point evaluation's own rounding.
                    } else if *held {
                        k.held_member_invalid += 1;
                    } else {
                        k.checked_member_invalid += 1;
                        if fails.len() < 12 {
                            fails.push(format!(
                                "CHECKED-UNDEFINED g{gi} node {i} {:?} member {:?}: enc [{:e},{:e}] box {bx:?}\n  graph {g:?}",
                                g[i], ms[mi], enc.lo(), enc.hi()
                            ));
                        }
                    }
                    continue;
                }
                if a.hi() < enc.lo() || a.lo() > enc.hi() {
                    k.disjoint += 1;
                    if fails.len() < 12 {
                        fails.push(format!(
                            "DISJOINT g{gi} node {i} {:?} held={held} member {:?}: at [{:e},{:e}] enc [{:e},{:e}] value [{:e},{:e}] box {bx:?}\n  graph {g:?}",
                            g[i], ms[mi], a.lo(), a.hi(), enc.lo(), enc.hi(), value.lo(), value.hi()
                        ));
                    }
                } else if a.lo() < enc.lo() || a.hi() > enc.hi() {
                    k.not_inside += 1;
                }
            }
        }
    }
    eprintln!("{k:#?}");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// **The door's decision is each member's own.** A random margin less a
/// threshold near its range, asked over the box as a decision site asks
/// it; where it is decided, no sampled member decides another sign at
/// its point.
#[test]
fn review_a_decision_over_the_box_is_every_members() {
    let k = decisions_over_the_box_are_every_members(0xD00D, |_, _| {});
    assert!(k.door_decided > 0, "the door decided nothing: {k:?}");
}

/// **A decision through a place is every member's at that place.** The
/// row above with literals of each graph entered as places
/// ([`Real::from_place`]) instead: within a leaf a place is one number at
/// every member, so a member's own reading at that number is what the
/// door's answer speaks for. Red where the door reads a place at any
/// number but its own (a place keyed by its name read at another place's
/// number, a place read as a parameter of some bracket), and where it
/// reads none (the count below): the door must decide through a place.
#[test]
fn review_a_decision_through_a_place_is_every_members_at_that_place() {
    let k = decisions_over_the_box_are_every_members(0x91ACE, |rng, g| {
        let mut places = 0;
        for op in g.iter_mut() {
            if let Op::L(x) = *op
                && rng.below(4) != 0
            {
                *op = Op::Place(x);
                places += 1;
            }
        }
        // A graph that drew no literal reads one place all the same.
        if places == 0 {
            let root = g.len() - 1;
            g.push(Op::Place(rng.range(-2.0, 2.0)));
            g.push(Op::Add(root, root + 1));
        }
    });
    assert!(
        k.door_decided_through_a_place > 0,
        "the door decided nothing through a place: {k:?}"
    );
}

/// The root of `g` in two spellings, one less the other, and a small
/// moving term: `√(root²) − |root| + 100·ε·x`. The rules make the first two
/// one, so only the early form reads the small term from under the root's
/// width.
fn in_two_spellings(_: &mut Rng, g: &mut Vec<Op>) {
    let root = g.len() - 1;
    g.extend([
        Op::Powi(root, 2),
        Op::Sqrt(root + 1),
        Op::Abs(root),
        Op::Sub(root + 2, root + 3),
        Op::L(100.0 * Tol::witness().eps()),
        Op::Mul(0, root + 5),
        Op::Add(root + 4, root + 6),
    ]);
}

/// **What the early form settles is each member's own**: the rows above
/// over margins that hold their root in two spellings, which the door's
/// other two methods mostly leave open. Red where an early form is
/// another real than its expression, and where the door settles a sign
/// that some member has not. The run at a fixed seed holds the floors: the early
/// form settles both signs there.
#[test]
fn a_sign_settled_on_the_early_form_is_every_members() {
    decisions_over_the_box_are_every_members(0xEA12, in_two_spellings);
    let k = decisions_drawn_from(0x5EED | 1, 100, in_two_spellings);
    assert!(
        k.early_decided.iter().all(|&n| n > 0),
        "the early form settled no margin of one of the signs: {k:?}"
    );
}

/// Whether the last node of `g` reads a place.
fn reaches_a_place(g: &[Op]) -> bool {
    let mut seen = vec![false; g.len()];
    let mut stack = vec![g.len() - 1];
    while let Some(i) = stack.pop() {
        if core::mem::replace(&mut seen[i], true) {
            continue;
        }
        match g[i] {
            Op::Place(_) => return true,
            Op::P(_) | Op::L(_) | Op::Pi => {}
            Op::Neg(a)
            | Op::Sqrt(a)
            | Op::Powi(a, _)
            | Op::Sin(a)
            | Op::Cos(a)
            | Op::Tan(a)
            | Op::Atan(a)
            | Op::Asin(a)
            | Op::Acos(a)
            | Op::LessSin(a)
            | Op::Abs(a)
            | Op::Floor(a) => stack.push(a),
            Op::Add(a, b)
            | Op::Sub(a, b)
            | Op::Mul(a, b)
            | Op::Div(a, b)
            | Op::Min(a, b)
            | Op::Max(a, b)
            | Op::Copysign(a, b)
            | Op::Atan2(a, b) => stack.extend([a, b]),
            Op::Sel(a, b, c) => stack.extend([a, b, c]),
        }
    }
    false
}

/// The body of the rows above: `over` rewrites each drawn graph
/// before it is read.
fn decisions_over_the_box_are_every_members(
    salt: u64,
    over: impl Fn(&mut Rng, &mut Vec<Op>),
) -> Counts {
    let (seed, n) = seeds();
    decisions_drawn_from(seed ^ salt, n, over)
}

/// [`decisions_over_the_box_are_every_members`] over `n` graphs drawn from
/// `seed`.
fn decisions_drawn_from(seed: u64, n: u64, over: impl Fn(&mut Rng, &mut Vec<Op>)) -> Counts {
    let mut rng = Rng(seed);
    let mut k = Counts::default();
    let mut fails: Vec<String> = Vec::new();
    for gi in 0..n {
        let np = 1 + rng.below(3);
        let mut g = graph(&mut rng, np);
        over(&mut rng, &mut g);
        let bx = a_box(&mut rng, np);
        let ms = members(&mut rng, &bx);
        // The root's point readings, to place thresholds by.
        let root = g.len() - 1;
        let pts: Vec<Interval> = ms
            .iter()
            .map(|m| {
                let p: Vec<Interval> = m.iter().map(|&x| Interval::from_bounds(x, x)).collect();
                eval::<Interval>(&g, &p)[root]
            })
            .collect();
        let finite: Vec<f64> = pts
            .iter()
            .filter(|a| a.is_certified() && a.lo().is_finite())
            .map(|a| a.lo())
            .collect();
        if finite.is_empty() {
            continue;
        }
        let (mn, mx) = finite
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
        let w = (mx - mn).max(1e-9);
        k.graphs += 1;
        for t in [
            mn - 0.02 * w,
            mn - 0.3 * w,
            mx + 0.02 * w,
            mx + 0.3 * w,
            mn - 1e-9,
            mx + 1e-9,
            mn,
            mx,
            0.5 * (mn + mx),
        ] {
            g.truncate(root + 1);
            g.push(Op::L(t));
            g.push(Op::Sub(root, root + 1));
            let (out, _) = with_session_rules(budget(), SymRules::shipped(), || {
                let v = eval::<S>(&g, &params(&bx));
                let m = v[root + 2];
                let alone = m.own_number().sign_within(band());
                let read = m.sign_within(band());
                (alone, read, read_counts().expect("a session").by_early)
            });
            k.asks += 1;
            let (alone, Ok(d), by_early) = out else {
                continue;
            };
            match d.sign {
                Sign::Negative => k.early_decided[0] += by_early,
                Sign::Positive => k.early_decided[1] += by_early,
                Sign::Zero => {}
            }
            if alone.is_err() {
                k.door_decided += 1;
                k.door_decided_through_a_place += u64::from(reaches_a_place(&g));
            }
            for (mi, m) in ms.iter().enumerate() {
                let p: Vec<Interval> = m.iter().map(|&x| Interval::from_bounds(x, x)).collect();
                let a = eval::<Interval>(&g, &p)[root + 2];
                k.member_checks += 1;
                let bad = match a.sign_within(band()) {
                    Ok(dm) => dm.sign != d.sign,
                    Err(e) => {
                        e.margin.is_invalid() && alone.is_err() && evalf(&g, m)[root + 2].is_nan()
                    }
                };
                if bad {
                    k.decision_conflicts += 1;
                    if fails.len() < 12 {
                        fails.push(format!(
                            "CONFLICT g{gi} t={t:e} box {:?} (value alone {alone:?}) member {:?} reads [{:e},{:e}] cert={} box {bx:?}\n  graph {g:?}",
                            d.sign, ms[mi], a.lo(), a.hi(), a.is_certified()
                        ));
                    }
                }
            }
        }
    }
    eprintln!("{k:#?}");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    k
}

/// **A bracket moved inside one session re-reads every node over the new
/// bracket.** `100·(x·x − x·x) + (x − 5)`: over `[0, 1]` the door reads it,
/// filling the leaf's memo with its first-order forms (the normal form
/// settles it Negative); the same nodes over `[10, 10.01]` are about `+5`, where the
/// value straddles zero and the door must read the NEW bracket. Red
/// where `Sym::param_over` leaves the door's memo standing (the stale
/// forms leave it undecided).
#[test]
fn review_a_moved_bracket_is_read_anew() {
    let x_over = |lo: f64, hi: f64| -> S {
        Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("rx")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        )
    };
    let margin = |x: S| S::from_f64(100.0) * (x * x - x * x) + (x - S::from_f64(5.0));
    let ((first, second, alone), _) = with_session_rules(budget(), SymRules::shipped(), || {
        let first = margin(x_over(0.0, 1.0)).sign_within(band());
        let m = margin(x_over(10.0, 10.01));
        (
            first,
            m.sign_within(band()),
            m.own_number().sign_within(band()),
        )
    });
    // `x − 5` over [0, 1]: the normal form reads it (the first-order read
    // keeps the cancelled products' remainders and straddles).
    assert_eq!(
        first.map(|d| d.sign),
        Ok(Sign::Negative),
        "the first leaf: {first:?}"
    );
    assert!(alone.is_err(), "the value alone straddles: {alone:?}");
    assert_eq!(second.map(|d| d.sign), Ok(Sign::Positive));
}

/// **The door narrows**: a row that goes red where the first-order
/// enclosure degrades to the natural interval extension (sound, and
/// useless). The first-order read is held to a stated width: over a box of width
/// `w`, `sin(x)·sin(x) + cos(x)·cos(x)` is read within `8·w²` of `1`.
#[test]
fn review_the_first_order_enclosure_is_second_order_narrow() {
    for w in [1e-1, 1e-2, 1e-3, 1e-4] {
        let (enc, _) = with_session_rules(budget(), SymRules::shipped(), || {
            let x = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("rx")),
                Interval::from_bounds(0.7, 0.7 + w),
                0.7,
                0.7 + w,
            );
            let m = x.sin() * x.sin() + x.cos() * x.cos();
            SESSION.with(|s| {
                let mut slot = s.borrow_mut();
                let sess = slot.as_mut().expect("a session");
                (first_order(sess, m.node(), Domain::Held), m.own_number())
            })
        });
        let (e, value) = (enc.0.expect("read"), enc.1);
        assert!(e.lo() <= 1.0 && 1.0 <= e.hi());
        assert!(
            e.hi() - e.lo() <= 8.0 * w * w + 1e-14,
            "w = {w:e}: width {:e} (the value's: {:e})",
            e.hi() - e.lo(),
            value.hi() - value.lo()
        );
    }
}

/// **A value made before its bracket moved is not read to a zero no
/// member has.** `read::meet`'s doc says an intersection of such a value
/// with the new bracket's enclosure "that settles is the new enclosure's
/// own sign". A measured ZERO is not: it takes one end from each.
/// At `ε = 1e-9`: `2e-9·x` made over `[-5e-4, 1]` reads
/// `[-1e-12, 2e-9]` (undecided); over `[-1e9, 0.25]` its expression reads
/// `[-2, 5e-10]`; their meet `[-1e-12, 5e-10]` lies in the zero band,
/// and the member `x = -1e9` is `-2`. The coefficient is `2ε`, so the
/// case is the same at every tolerance the suite runs. Red on the delta
/// head `674df77ea3` (the door answers `Zero`).
#[test]
fn review_a_stale_value_is_not_read_to_a_zero_no_member_has() {
    let x_over = |lo: f64, hi: f64| -> S {
        Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("rx")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        )
    };
    let ((alone, read), _) = with_session_rules(budget(), SymRules::shipped(), || {
        let m = S::from_f64(2.0 * Tol::witness().eps()) * x_over(-5.0e-4, 1.0);
        let _moved = x_over(-1.0e9, 0.25);
        (m.own_number().sign_within(band()), m.sign_within(band()))
    });
    assert!(
        alone.is_err(),
        "the stale value alone is undecided: {alone:?}"
    );
    assert!(
        !matches!(read, Ok(d) if d.sign == Sign::Zero),
        "the door reads Zero where the member x = -1e9 is -2: {read:?}"
    );
}

/// `x·(x + 1) − (x·x + x)`: zero at every `x`, which the first-order
/// reading encloses only to second order (two products, two remainders)
/// and the normal form cancels exactly.
fn second_order_zero(x: S) -> S {
    x * (x + S::from_f64(1.0)) - (x * x + x)
}

/// **A place is read at its own number, whatever number its name is
/// bound to where it is read.** Two leaves of one drive mint a place
/// each at the root scope's first ordinal, `0.3` and then `0.7`: one
/// name, two numbers, two nodes ([`super::super::mint`]: "two sessions
/// mint the same names, and may bind them to two numbers"). A margin
/// made in the first leaf over its place, `x·(x + 1) − (x·x + x) + (p −
/// 0.5)`, is `−0.2` at every member; read in the second leaf, the door
/// must answer Negative or decline. Red where the normal form's
/// enclosure reads the first leaf's place at the number the second leaf
/// bound its name to (`Session::places` keyed by the name alone).
#[test]
fn review_a_place_made_in_another_leaf_is_not_read_at_this_leafs_number() {
    use super::super::{DriveMemo, with_session_memo};
    let memo = Arc::new(DriveMemo::new(budget(), SymRules::shipped()));
    let made = with_session_memo(budget(), SymRules::shipped(), &memo, || {
        let x = params(&[(0.0, 1.0)])[0];
        let m = second_order_zero(x) + (S::from_place(0.3) - S::from_f64(0.5));
        (m, m.sign_within(band()).map(|d| d.sign))
    })
    .0;
    assert_eq!(made.1, Ok(Sign::Negative), "in the leaf that made it");
    let read = with_session_memo(budget(), SymRules::shipped(), &memo, || {
        let _x = params(&[(0.0, 1.0)]);
        let _other = S::from_place(0.7);
        made.0.sign_within(band()).map(|d| d.sign)
    })
    .0;
    assert!(
        !matches!(read, Ok(Sign::Positive | Sign::Zero)),
        "a margin that is -0.2 at every member read {read:?} in the second leaf"
    );
}

/// **One name bound to two numbers is two unknowns where both are read
/// in one leaf.** The row above, with the second leaf reading through
/// its own place as well: the first leaf's margin (`−0.2` at every
/// member), then a margin over this leaf's place of the same name
/// (`+0.2`), then the first again, by which time both forms are built
/// in this session. Each must read at its own node's number. Red where
/// a place's indeterminate is keyed by its name without its number
/// (the second place's number then stands under the first's name, and
/// the first margin reads Positive on its second ask).
#[test]
fn review_two_places_of_one_name_are_each_read_at_their_own_number_in_one_leaf() {
    use super::super::{DriveMemo, with_session_memo};
    let memo = Arc::new(DriveMemo::new(budget(), SymRules::shipped()));
    let over = |p: S, x: S| second_order_zero(x) + (p - S::from_f64(0.5));
    let made = with_session_memo(budget(), SymRules::shipped(), &memo, || {
        let x = params(&[(0.0, 1.0)])[0];
        over(S::from_place(0.3), x)
    })
    .0;
    let read = with_session_memo(budget(), SymRules::shipped(), &memo, || {
        let x = params(&[(0.0, 1.0)])[0];
        let sign = |m: S| m.sign_within(band()).map(|d| d.sign);
        let first = sign(made);
        let own = sign(over(S::from_place(0.7), x));
        [first, own, sign(made)]
    })
    .0;
    assert_eq!(
        read,
        [Ok(Sign::Negative), Ok(Sign::Positive), Ok(Sign::Negative)],
        "the carried margin, this leaf's own, the carried margin again"
    );
}

/// The first-order form of `id` under `domain`, as the leaf's memo holds it.
fn form_of(sess: &mut Session, id: SymId, domain: Domain) -> Option<Arc<Affine>> {
    first_order(sess, id, domain)?;
    match domain {
        Domain::Held => sess.reads.held.get(&id).cloned().flatten(),
        Domain::Checked => sess.reads.checked.get(&id).cloned().flatten(),
    }
}

/// **Every node's first-order form, not only its range, encloses its
/// real at every sampled member**: with `εᵢ` the member's place in the
/// bracket, the point reading less `Σkᵢεᵢ` meets `c ± r`. A reading
/// disjoint from that band is a member the form does not hold: the
/// range `v` can hold a member its form has lost, and a later
/// cancellation then reads the form.
///
/// **Red where `make` re-centres on an end of the range** (`v.lo()` for
/// `mid(v)`) **or drops `Σ|kᵢ|` from the re-centred remainder** (each on
/// every seed tried), and on most seeds where `mid`'s half-width is
/// rounded inward.
#[test]
fn review_every_nodes_form_encloses_its_members() {
    let (seed, n) = seeds();
    let mut rng = Rng(seed ^ 0xF0F0);
    let (mut forms, mut checks, mut inside) = (0u64, 0u64, 0u64);
    let mut fails: Vec<String> = Vec::new();
    for gi in 0..n {
        let np = 1 + rng.below(4);
        let g = graph(&mut rng, np);
        let bx = a_box(&mut rng, np);
        let ((got, ax), _) = with_session_rules(budget(), SymRules::shipped(), || {
            let ps = params(&bx);
            let v = eval::<S>(&g, &ps);
            SESSION.with(|s| {
                let mut slot = s.borrow_mut();
                let sess = slot.as_mut().expect("a session");
                let axes = axes(sess);
                // Each parameter's axis, by its indeterminate.
                let ax: Vec<Option<usize>> = ps
                    .iter()
                    .map(|p| {
                        let n = sess.node_of(p.node())?;
                        let indet = indet_param(n.payload);
                        axes.iter().position(|(k, _)| *k == indet)
                    })
                    .collect();
                let got: Vec<_> = v
                    .iter()
                    .map(|m| {
                        let domain = if m.own_number().is_certified() {
                            Domain::Held
                        } else {
                            Domain::Checked
                        };
                        if !opens(sess, m.node()) {
                            return None;
                        }
                        form_of(sess, m.node(), domain).map(|a| (a.c, a.k.clone(), a.r, a.v))
                    })
                    .collect();
                (got, ax)
            })
        });
        let ms = members(&mut rng, &bx);
        for m in &ms {
            let p: Vec<Interval> = m.iter().map(|&x| iv(x)).collect();
            let at = eval::<Interval>(&g, &p);
            for (i, f) in got.iter().enumerate() {
                let Some((c, k, r, v)) = f else { continue };
                if !at[i].is_certified() {
                    continue;
                }
                let mut lin = Interval::zero();
                for (j, a) in ax.iter().enumerate() {
                    let Some(a) = *a else { continue };
                    let (lo, hi) = bx[j];
                    let centre = crate::bracket_mid((iv(lo), iv(hi)));
                    let half = (iv(hi) - iv(lo)) * iv(0.5);
                    let e = (p[j] - centre) / half;
                    let e = Interval::from_bounds(e.lo().max(-1.0), e.hi().min(1.0));
                    lin = lin + iv(k[a]) * e;
                }
                let res = at[i] - lin;
                let (lo, hi) = ((iv(*c) - iv(*r)).lo(), (iv(*c) + iv(*r)).hi());
                checks += 1;
                if res.hi() < lo || res.lo() > hi {
                    if fails.len() < 8 {
                        fails.push(format!(
                            "FORM g{gi} node {i} {:?} member {m:?}: at [{:e},{:e}] less lin [{:e},{:e}] misses c {c:e} ± r {r:e}; v [{:e},{:e}] k {k:?} box {bx:?}\n  graph {g:?}",
                            g[i], at[i].lo(), at[i].hi(), res.lo(), res.hi(), v.lo(), v.hi()
                        ));
                    }
                } else if res.lo() >= lo && res.hi() <= hi {
                    inside += 1;
                }
            }
        }
        forms += got.iter().flatten().count() as u64;
    }
    eprintln!("forms {forms} member checks {checks} wholly inside {inside}");
    assert!(forms > 0 && checks > 0, "the probe read no form");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// **The read the review found lost under one chosen band stays settled
/// under the meet**: the graph the review's differential drew as g901
/// (seed `0x1234`), over `h` in `[−1.623, −0.623]`, less `−2.0119…`,
/// reads `Positive`, as it does with the form's parts' band alone. Red
/// where the range's band replaces the parts' band wherever its remainder
/// is the smaller (the margin then reads `[−0.147, 3.012]`, undecided).
#[test]
fn review_the_read_one_chosen_band_lost_stays_settled() {
    use Op::*;
    let g = [
        P(0),
        Pi,
        L(1.0),
        Atan2(0, 1),
        Sqrt(1),
        L(-1.728_545_679_708_294e-6),
        Sub(4, 0),
        Cos(2),
        Min(4, 5),
        Floor(5),
        Min(0, 0),
        Mul(0, 0),
        Add(7, 0),
        LessSin(8),
        Sqrt(12),
        Sin(0),
        Div(10, 15),
        Sub(16, 12),
        L(1.0),
        Add(16, 0),
        Atan2(0, 17),
        Pi,
        Neg(19),
        L(-2.011_907_271_930_087_2),
        Sub(22, 23),
    ];
    let bx = [(-1.623_026_583_541_980_4, -0.623_026_583_541_980_4)];
    let (out, _) = with_session_rules(budget(), SymRules::shipped(), || {
        let v = eval::<S>(&g, &params(&bx));
        v[g.len() - 1].sign_within(band()).map(|d| d.sign)
    });
    assert_eq!(out.ok(), Some(Sign::Positive));
}

#[cfg(test)]
#[path = "early_form_rows.rs"]
mod early_form;
