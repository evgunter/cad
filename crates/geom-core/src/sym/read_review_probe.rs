//! Reviewer probe (read door, claims 1 to 3): random straight-line
//! expression programs over one to four parameters, read through the
//! first-order enclosure and through the door, each checked at members
//! of the box by a point evaluation at bare `Interval` (an enclosure of
//! the real at that member, so a point enclosure DISJOINT from the
//! door's is a member outside it, with no tolerance).

use super::super::{ParamSymbol, Sym, SymBudget, SymRules, with_session_rules};
use super::*;
use crate::predicate::Sign;
use crate::spline::SpanLocate;
use crate::tolerance::Tol;

type S = Sym<Interval>;

#[derive(Clone, Copy, Debug)]
enum Node {
    P(usize),
    L(f64),
    Pi,
    Add(usize, usize),
    Sub(usize, usize),
    Mul(usize, usize),
    Div(usize, usize),
    Neg(usize),
    Powi(usize, i32),
    Sqrt(usize),
    Abs(usize),
    Sin(usize),
    Cos(usize),
    Tan(usize),
    Asin(usize),
    Acos(usize),
    Atan(usize),
    LessSin(usize),
    Floor(usize),
    Copysign(usize, usize),
    Atan2(usize, usize),
    Min(usize, usize),
    Max(usize, usize),
    Select(usize, usize, usize),
    Hull(usize, usize),
}

fn eval<T: Real>(prog: &[Node], p: &[T], hull: &dyn Fn(T, T) -> T) -> T {
    let mut v: Vec<T> = Vec::with_capacity(prog.len());
    for n in prog {
        let x = match *n {
            Node::P(i) => p[i],
            Node::L(c) => T::from_f64(c),
            Node::Pi => T::pi(),
            Node::Add(a, b) => v[a] + v[b],
            Node::Sub(a, b) => v[a] - v[b],
            Node::Mul(a, b) => v[a] * v[b],
            Node::Div(a, b) => v[a] / v[b],
            Node::Neg(a) => -v[a],
            Node::Powi(a, e) => v[a].powi(e),
            Node::Sqrt(a) => v[a].sqrt(),
            Node::Abs(a) => v[a].abs(),
            Node::Sin(a) => v[a].sin_cos().0,
            Node::Cos(a) => v[a].sin_cos().1,
            Node::Tan(a) => v[a].tan(),
            Node::Asin(a) => v[a].asin(),
            Node::Acos(a) => v[a].acos(),
            Node::Atan(a) => v[a].atan(),
            Node::LessSin(a) => v[a].less_sin(),
            Node::Floor(a) => v[a].floor(),
            Node::Copysign(a, b) => v[a].copysign(v[b]),
            Node::Atan2(a, b) => v[a].atan2(v[b]),
            Node::Min(a, b) => Real::min(v[a], v[b]),
            Node::Max(a, b) => Real::max(v[a], v[b]),
            Node::Select(c, a, b) => v[c].select_le_zero(v[a], v[b]),
            Node::Hull(a, b) => hull(v[a], v[b]),
        };
        v.push(x);
    }
    v[v.len() - 1]
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick(&mut self, xs: &[f64]) -> f64 {
        xs[self.below(xs.len())]
    }
}

fn program(rng: &mut Rng, np: usize, hulls: bool) -> Vec<Node> {
    let mut prog: Vec<Node> = (0..np).map(Node::P).collect();
    let lits = [
        0.0, 1.0, -1.0, 0.5, 2.0, 0.1, -0.3, 3.0, 1e-3, 1e3, 0.25, 1e-9, -2.5,
    ];
    let extra = 2 + rng.below(12);
    for _ in 0..extra {
        let n = prog.len();
        let a = rng.below(n);
        let b = rng.below(n);
        let c = rng.below(n);
        let node = match rng.below(if hulls { 34 } else { 33 }) {
            0..=3 => Node::Add(a, b),
            4..=7 => Node::Sub(a, b),
            8..=11 => Node::Mul(a, b),
            12 | 13 => Node::Div(a, b),
            14 => Node::Neg(a),
            15 => Node::Powi(a, [2, 3, 4, -1, -2, 0, 1][rng.below(7)]),
            16 | 17 => Node::Sqrt(a),
            18 => Node::Abs(a),
            19 => Node::Sin(a),
            20 => Node::Cos(a),
            21 => Node::Tan(a),
            22 => Node::Asin(a),
            23 => Node::Acos(a),
            24 => Node::Atan(a),
            25 => Node::LessSin(a),
            26 => Node::Floor(a),
            27 => Node::Copysign(a, b),
            28 => Node::Atan2(a, b),
            29 => Node::Min(a, b),
            30 => Node::Max(a, b),
            31 => Node::Select(c, a, b),
            32 => {
                if rng.below(4) == 0 {
                    Node::Pi
                } else {
                    Node::L(rng.pick(&lits))
                }
            }
            _ => Node::Hull(a, b),
        };
        prog.push(node);
    }
    prog
}

fn brackets(rng: &mut Rng, np: usize) -> Vec<(f64, f64)> {
    (0..np)
        .map(|_| {
            let w = rng.pick(&[1e-9, 1e-6, 1e-3, 0.05, 0.3, 1.0, 2.5, 4.0]);
            let scale = rng.pick(&[1.0, 1.0, 1.0, 1e-3, 1e3, 1e8]);
            let c = match rng.below(6) {
                0 => 0.0,
                1 => 0.5 * w,
                2 => -0.5 * w,
                _ => (rng.unit() * 6.0 - 3.0) * scale,
            };
            (c - 0.5 * w * scale.min(1e3), c + 0.5 * w * scale.min(1e3))
        })
        .map(|(lo, hi)| if lo < hi { (lo, hi) } else { (lo, lo + 1e-9) })
        .collect()
}

fn members(rng: &mut Rng, br: &[(f64, f64)]) -> Vec<Vec<f64>> {
    let np = br.len();
    let mut out = Vec::new();
    let grid = [0.0, 0.5, 1.0];
    let total = 3usize.pow(np as u32);
    for code in 0..total {
        let mut c = code;
        let mut m = Vec::with_capacity(np);
        for &(lo, hi) in br {
            let f = grid[c % 3];
            c /= 3;
            m.push(if f == 1.0 { hi } else { lo + f * (hi - lo) });
        }
        out.push(m);
    }
    for _ in 0..24 {
        out.push(
            br.iter()
                .map(|&(lo, hi)| (lo + rng.unit() * (hi - lo)).clamp(lo, hi))
                .collect(),
        );
    }
    out
}

#[derive(Default, Debug)]
struct Counts {
    programs: u64,
    value_certified: u64,
    held_read: u64,
    held_declined: u64,
    checked_read: u64,
    members: u64,
    member_undefined_under_read: u64,
    member_disjoint: u64,
    member_mid_outside: u64,
    meet_empty: u64,
    door_decided: u64,
    door_wrong_sign: u64,
    door_decided_invalid: u64,
    door_decided_invalid_with_undefined_member: u64,
    tighter_than_value: u64,
}

fn run(seed: u64, n: u64, hulls: bool) -> Counts {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let band = Band::linear(Tol::witness()).expect("a linear band");
    let mut rng = Rng(seed);
    let mut k = Counts::default();
    for it in 0..n {
        let np = 1 + rng.below(4);
        let prog = program(&mut rng, np, hulls);
        let br = brackets(&mut rng, np);
        let ms = members(&mut rng, &br);
        let pts: Vec<Interval> = ms
            .iter()
            .map(|m| {
                let p: Vec<Interval> = m.iter().map(|&x| Interval::from_bounds(x, x)).collect();
                eval(&prog, &p, &|a, b| a.enclosure_hull(b))
            })
            .collect();
        k.programs += 1;
        let ((value, held, checked, door), _) = with_session_rules(budget, SymRules::shipped(), || {
            let p: Vec<S> = br
                .iter()
                .enumerate()
                .map(|(i, &(lo, hi))| {
                    Sym::param_over(
                        ParamSymbol::new(test_utils::symbol_id(&format!("p{i}"))),
                        Interval::from_bounds(lo, hi),
                        lo,
                        hi,
                    )
                })
                .collect();
            let root = eval(&prog, &p, &|a, b| a.hull(b));
            let value = root.value();
            let (held, checked) = SESSION.with(|s| {
                let mut slot = s.borrow_mut();
                let sess = slot.as_mut().expect("a session");
                let held = value
                    .is_certified()
                    .then(|| first_order(sess, root.node(), Domain::Held))
                    .flatten();
                let checked = first_order(sess, root.node(), Domain::Checked);
                (held, checked)
            });
            // The door itself, on margins cut at thresholds inside and
            // near the ends of what was read.
            let mut door = Vec::new();
            let base = held.or(checked).or(value.is_certified().then_some(value));
            if let Some(e) = base {
                let w = e.hi() - e.lo();
                for c in [
                    e.lo() - 0.01 * w - 1e-6,
                    e.lo() + 0.3 * w,
                    e.hi() + 0.01 * w + 1e-6,
                    0.0,
                ] {
                    if !c.is_finite() {
                        continue;
                    }
                    let m = root - S::from_f64(c);
                    let before = m.value().sign_within(band);
                    let got = m.sign_within(band);
                    door.push((c, m.value().is_certified(), before.is_ok(), got));
                }
            }
            (value, held, checked, door)
        });
        if value.is_certified() {
            k.value_certified += 1;
            if held.is_some() {
                k.held_read += 1;
            } else {
                k.held_declined += 1;
            }
        }
        if checked.is_some() {
            k.checked_read += 1;
        }
        for (enc, what) in [(held, "held"), (checked, "checked")] {
            let Some(enc) = enc else { continue };
            if what == "held" {
                let (lo, hi) = (enc.lo().max(value.lo()), enc.hi().min(value.hi()));
                if lo > hi {
                    k.meet_empty += 1;
                    eprintln!("MEET EMPTY seed {seed} it {it}: {prog:?} over {br:?}");
                } else if lo > value.lo() || hi < value.hi() {
                    k.tighter_than_value += 1;
                }
            }
            for (m, p) in ms.iter().zip(&pts) {
                k.members += 1;
                if !p.is_certified() {
                    // A hull's point evaluation is a set, and an
                    // undefined member under a certified value is a
                    // finding for the value channel, counted apart.
                    k.member_undefined_under_read += 1;
                    if k.member_undefined_under_read <= 5 {
                        eprintln!(
                            "UNDEFINED MEMBER under {what} seed {seed} it {it}: {prog:?} over {br:?} at {m:?}"
                        );
                    }
                    continue;
                }
                if p.lo() > enc.hi() || p.hi() < enc.lo() {
                    k.member_disjoint += 1;
                    if k.member_disjoint <= 10 {
                        eprintln!(
                            "DISJOINT under {what} seed {seed} it {it}: {prog:?} over {br:?} at {m:?}: point [{:e}, {:e}] enc [{:e}, {:e}] value [{:e}, {:e}]",
                            p.lo(), p.hi(), enc.lo(), enc.hi(), value.lo(), value.hi()
                        );
                    }
                } else {
                    // The point enclosure overlaps but its midpoint is
                    // outside: counted, not asserted (a point evaluation
                    // that cancels is wider than the door's enclosure of
                    // the same real, so this alone shows no escape).
                    let mid = 0.5 * (p.lo() + p.hi());
                    if mid < enc.lo() || mid > enc.hi() {
                        k.member_mid_outside += 1;
                    }
                }
            }
        }
        for (c, value_ok, value_decided, got) in door {
            let Ok(d) = got else { continue };
            if value_decided {
                continue;
            }
            k.door_decided += 1;
            if !value_ok {
                k.door_decided_invalid += 1;
            }
            for (m, p) in ms.iter().zip(&pts) {
                if !p.is_certified() {
                    if !value_ok {
                        k.door_decided_invalid_with_undefined_member += 1;
                        eprintln!(
                            "INVALID DECIDED WITH UNDEFINED MEMBER seed {seed} it {it}: {prog:?} over {br:?} at {m:?} cut {c:e}"
                        );
                    }
                    continue;
                }
                let (lo, hi) = (p.lo() - c, p.hi() - c);
                let slack = 4.0 * f64::EPSILON * (p.lo().abs().max(p.hi().abs()) + c.abs());
                let wrong = match d.sign {
                    Sign::Positive => hi + slack < 0.0,
                    Sign::Negative => lo - slack > 0.0,
                    Sign::Zero => lo - slack > 1e-3 || hi + slack < -1e-3,
                };
                if wrong {
                    k.door_wrong_sign += 1;
                    if k.door_wrong_sign <= 10 {
                        eprintln!(
                            "WRONG SIGN {:?} seed {seed} it {it}: {prog:?} over {br:?} at {m:?} cut {c:e}: member margin [{lo:e}, {hi:e}]",
                            d.sign
                        );
                    }
                }
            }
        }
    }
    k
}

/// Thousands of random programs: no member's point enclosure is disjoint
/// from the first-order enclosure, no intersection with the value is
/// empty, and no door decision has a member of the other sign.
#[test]
fn random_programs_hold_every_member() {
    let mut total = Counts::default();
    for seed in 1..=8u64 {
        let k = run(seed * 7919, 2500, false);
        eprintln!("seed {seed}: {k:?}");
        total.programs += k.programs;
        total.value_certified += k.value_certified;
        total.held_read += k.held_read;
        total.held_declined += k.held_declined;
        total.checked_read += k.checked_read;
        total.members += k.members;
        total.member_undefined_under_read += k.member_undefined_under_read;
        total.member_disjoint += k.member_disjoint;
        total.member_mid_outside += k.member_mid_outside;
        total.meet_empty += k.meet_empty;
        total.door_decided += k.door_decided;
        total.door_wrong_sign += k.door_wrong_sign;
        total.door_decided_invalid += k.door_decided_invalid;
        total.door_decided_invalid_with_undefined_member +=
            k.door_decided_invalid_with_undefined_member;
        total.tighter_than_value += k.tighter_than_value;
    }
    eprintln!("TOTAL: {total:?}");
    assert_eq!(total.member_disjoint, 0, "{total:?}");
    assert_eq!(total.meet_empty, 0, "{total:?}");
    assert_eq!(total.door_wrong_sign, 0, "{total:?}");
    assert_eq!(total.member_undefined_under_read, 0, "{total:?}");
    assert_eq!(total.door_decided_invalid_with_undefined_member, 0, "{total:?}");
    // The probe is no probe if the door never reads.
    assert!(total.held_read > 2000 && total.door_decided > 500, "{total:?}");
}

/// The same with hulls in the programs: a hull's point evaluation is the
/// set between its operands, so only a disjoint member is counted.
#[test]
fn random_programs_with_hulls_hold_every_member() {
    let k = run(104_729, 6000, true);
    eprintln!("hulls: {k:?}");
    assert_eq!(k.member_disjoint, 0, "{k:?}");
    assert_eq!(k.meet_empty, 0, "{k:?}");
    assert_eq!(k.door_wrong_sign, 0, "{k:?}");
}
