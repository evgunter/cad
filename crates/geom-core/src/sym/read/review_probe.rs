//! Reviewer probe (review-read-door-2): member sampling of the read
//! door's first-order enclosure over random expression graphs.
//!
//! Run: `cargo test -p geom-core --lib review_probe -- --ignored --nocapture`
//! (`READ_PROBE_GRAPHS`, `READ_PROBE_SEED` size and seed it).

use super::super::{ParamSymbol, Sym, SymBudget, SymRules, with_session_rules};
use super::*;
use crate::predicate::Sign;
use crate::tolerance::Tol;

type S = Sym<Interval>;

#[derive(Clone, Debug)]
enum E {
    P(usize),
    L(f64),
    Pi,
    Add(Box<E>, Box<E>),
    Sub(Box<E>, Box<E>),
    Mul(Box<E>, Box<E>),
    Div(Box<E>, Box<E>),
    Neg(Box<E>),
    Powi(Box<E>, i32),
    Sqrt(Box<E>),
    Abs(Box<E>),
    Sin(Box<E>),
    Cos(Box<E>),
    Tan(Box<E>),
    Atan(Box<E>),
    Asin(Box<E>),
    Acos(Box<E>),
    LessSin(Box<E>),
    Floor(Box<E>),
    Copysign(Box<E>, Box<E>),
    Atan2(Box<E>, Box<E>),
    Min(Box<E>, Box<E>),
    Max(Box<E>, Box<E>),
    Select(Box<E>, Box<E>, Box<E>),
}

fn py(e: &E) -> String {
    match e {
        E::P(i) => format!("p[{i}]"),
        E::L(x) => format!("F({x:?})"),
        E::Add(a, b) => format!("({}+{})", py(a), py(b)),
        E::Sub(a, b) => format!("({}-{})", py(a), py(b)),
        E::Mul(a, b) => format!("({}*{})", py(a), py(b)),
        E::Div(a, b) => format!("({}/{})", py(a), py(b)),
        E::Neg(a) => format!("(-{})", py(a)),
        E::Powi(a, n) => format!("({}**{n})", py(a)),
        _ => "None".into(),
    }
}

fn eval<T: Real>(e: &E, p: &[T]) -> T {
    let ev = |x: &E| eval(x, p);
    match e {
        E::P(i) => p[*i],
        E::L(x) => T::from_f64(*x),
        E::Pi => T::pi(),
        E::Add(a, b) => ev(a) + ev(b),
        E::Sub(a, b) => ev(a) - ev(b),
        E::Mul(a, b) => ev(a) * ev(b),
        E::Div(a, b) => ev(a) / ev(b),
        E::Neg(a) => -ev(a),
        E::Powi(a, n) => ev(a).powi(*n),
        E::Sqrt(a) => ev(a).sqrt(),
        E::Abs(a) => ev(a).abs(),
        E::Sin(a) => ev(a).sin(),
        E::Cos(a) => ev(a).cos(),
        E::Tan(a) => ev(a).tan(),
        E::Atan(a) => ev(a).atan(),
        E::Asin(a) => ev(a).asin(),
        E::Acos(a) => ev(a).acos(),
        E::LessSin(a) => ev(a).less_sin(),
        E::Floor(a) => ev(a).floor(),
        E::Copysign(a, b) => ev(a).copysign(ev(b)),
        E::Atan2(a, b) => ev(a).atan2(ev(b)),
        E::Min(a, b) => Real::min(ev(a), ev(b)),
        E::Max(a, b) => Real::max(ev(a), ev(b)),
        E::Select(c, a, b) => ev(c).select_le_zero(ev(a), ev(b)),
    }
}

/// Whether the member `p` is DEFINITELY outside some live operation's
/// domain: an argument's point enclosure wholly outside it.
fn undefined_at(e: &E, p: &[Interval]) -> bool {
    let v = |x: &E| eval::<Interval>(x, p);
    let u = |x: &E| undefined_at(x, p);
    let ok = |x: Interval| x.is_certified();
    match e {
        E::P(_) | E::L(_) | E::Pi => false,
        E::Add(a, b) | E::Sub(a, b) | E::Mul(a, b) | E::Copysign(a, b) | E::Min(a, b)
        | E::Max(a, b) => u(a) || u(b),
        E::Div(a, b) => {
            let d = v(b);
            u(a) || u(b) || (ok(d) && d.lo() == 0.0 && d.hi() == 0.0)
        }
        E::Atan2(a, b) => {
            let (y, x) = (v(a), v(b));
            u(a) || u(b)
                || (ok(y) && ok(x) && y.lo() == 0.0 && y.hi() == 0.0 && x.lo() == 0.0 && x.hi() == 0.0)
        }
        E::Neg(a) | E::Abs(a) | E::Sin(a) | E::Cos(a) | E::Tan(a) | E::Atan(a)
        | E::LessSin(a) | E::Floor(a) => u(a),
        E::Powi(a, n) => {
            let d = v(a);
            u(a) || (*n < 0 && ok(d) && d.lo() == 0.0 && d.hi() == 0.0)
        }
        E::Sqrt(a) => {
            let d = v(a);
            u(a) || (ok(d) && d.hi() < 0.0)
        }
        E::Asin(a) | E::Acos(a) => {
            let d = v(a);
            u(a) || (ok(d) && (d.lo() > 1.0 || d.hi() < -1.0))
        }
        E::Select(c, a, b) => {
            let d = v(c);
            u(c) || (ok(d) && d.hi() <= 0.0 && u(a)) || (ok(d) && d.lo() > 0.0 && u(b))
        }
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn lit(&mut self) -> f64 {
        match self.below(10) {
            0 => 0.0,
            1 => 1.0,
            2 => -1.0,
            3 => 0.5,
            4 => 2.0,
            5 => (self.unit() - 0.5) * 1e-6,
            6 => (self.unit() - 0.5) * 1e3,
            _ => (self.unit() - 0.5) * 4.0,
        }
    }
    fn expr(&mut self, depth: usize, np: usize) -> E {
        let rational = std::env::var_os("READ_PROBE_RATIONAL").is_some();
        if depth == 0 || self.below(6) == 0 {
            return match self.below(8) {
                0 | 1 => E::L(self.lit()),
                2 if !rational => E::Pi,
                _ => E::P(self.below(np)),
            };
        }
        if rational {
            let mut sub = |r: &mut Rng| Box::new(r.expr(depth - 1, np));
            return match self.below(12) {
                0..=2 => E::Add(sub(self), sub(self)),
                3..=5 => E::Sub(sub(self), sub(self)),
                6..=8 => E::Mul(sub(self), sub(self)),
                9 => E::Div(sub(self), sub(self)),
                10 => E::Neg(sub(self)),
                _ => {
                    let n = [2, 3, 4, -1, -2, 1][self.below(6)];
                    E::Powi(sub(self), n)
                }
            };
        }
        let mut sub = |r: &mut Rng| Box::new(r.expr(depth - 1, np));
        match self.below(34) {
            0..=4 => E::Add(sub(self), sub(self)),
            5..=9 => E::Sub(sub(self), sub(self)),
            10..=14 => E::Mul(sub(self), sub(self)),
            15 | 16 => E::Div(sub(self), sub(self)),
            17 => E::Neg(sub(self)),
            18 => {
                let n = [2, 3, 4, -1, -2, 1, 0][self.below(7)];
                E::Powi(sub(self), n)
            }
            19 | 20 => E::Sqrt(sub(self)),
            21 => E::Abs(sub(self)),
            22 => E::Sin(sub(self)),
            23 => E::Cos(sub(self)),
            24 => E::Tan(sub(self)),
            25 => E::Atan(sub(self)),
            26 => E::Asin(sub(self)),
            27 => E::Acos(sub(self)),
            28 => E::LessSin(sub(self)),
            29 => E::Floor(sub(self)),
            30 => E::Copysign(sub(self), sub(self)),
            31 => E::Atan2(sub(self), sub(self)),
            32 => {
                if self.below(2) == 0 {
                    E::Min(sub(self), sub(self))
                } else {
                    E::Max(sub(self), sub(self))
                }
            }
            _ => E::Select(sub(self), sub(self), sub(self)),
        }
    }
    fn bracket(&mut self) -> (f64, f64) {
        let scale = [1e-6, 1e-3, 0.1, 1.0, 1.0, 10.0, 1e3][self.below(7)];
        let c = match self.below(4) {
            0 => 0.0,
            _ => (self.unit() - 0.5) * 2.0 * scale,
        };
        let w = match self.below(8) {
            0 => 0.0,
            1 => scale * 1e-9,
            2 => scale * 1e-3,
            _ => scale * self.unit(),
        };
        match self.below(4) {
            // one-sided about the "centre"
            0 => (c, c + w),
            1 => (c - w, c),
            _ => (c - w / 2.0, c + w / 2.0),
        }
    }
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

#[derive(Default, Debug)]
struct Counts {
    graphs: u64,
    held: u64,
    checked: u64,
    enclosed: u64,
    declined: u64,
    members: u64,
    undefined_members: u64,
    edge_members: u64,
    hard: u64,
    soft: u64,
    checked_undefined: u64,
    held_undefined: u64,
    value_misses: u64,
    door_decided: u64,
    door_wrong: u64,
    door_zero: u64,
    box_enclosure_wrong: u64,
}

fn members(rng: &mut Rng, boxes: &[(f64, f64)], extra: usize) -> Vec<Vec<f64>> {
    let d = boxes.len();
    let mut out = Vec::new();
    for mask in 0..(1u32 << d) {
        out.push(
            (0..d)
                .map(|i| if mask >> i & 1 == 1 { boxes[i].1 } else { boxes[i].0 })
                .collect(),
        );
    }
    out.push(boxes.iter().map(|b| crate::mid_param(b.0, b.1)).collect());
    for _ in 0..extra {
        out.push(
            boxes
                .iter()
                .map(|b| {
                    let t = match rng.below(6) {
                        0 => 1e-9 * rng.unit(),
                        1 => 1.0 - 1e-9 * rng.unit(),
                        _ => rng.unit(),
                    };
                    (b.0 + t * (b.1 - b.0)).clamp(b.0, b.1)
                })
                .collect(),
        );
    }
    out
}

fn run(seed: u64, graphs: u64, counts: &mut Counts, report: &mut Vec<String>) {
    let mut rng = Rng(seed | 1);
    let band = Band::linear(Tol::witness()).expect("a linear band");
    for g in 0..graphs {
        let np = 1 + rng.below(4);
        let boxes: Vec<(f64, f64)> = (0..np).map(|_| rng.bracket()).collect();
        let depth = 2 + rng.below(5);
        let e = rng.expr(depth, np);
        let threshold = rng.lit();
        counts.graphs += 1;
        let ((value, enc, decided, over), _) =
            with_session_rules(budget(), SymRules::shipped(), || {
                let ps: Vec<S> = boxes
                    .iter()
                    .enumerate()
                    .map(|(i, &(lo, hi))| {
                        Sym::param_over(
                            ParamSymbol::new(test_utils::symbol_id(&format!("rp{i}"))),
                            Interval::from_bounds(lo, hi),
                            lo,
                            hi,
                        )
                    })
                    .collect();
                let m = eval(&e, &ps);
                let value = m.value();
                let domain = if value.is_certified() {
                    Domain::Held
                } else {
                    Domain::Checked
                };
                let enc = SESSION.with(|s| {
                    let mut slot = s.borrow_mut();
                    let sess = slot.as_mut().expect("a session");
                    if !opens(sess, m.node()) {
                        return None;
                    }
                    first_order(sess, m.node(), domain)
                });
                let over = m.enclosure_over_the_box();
                let decided = (m - S::from_f64(threshold)).sign_within(band);
                (value, enc, decided, over)
            });
        let held = value.is_certified();
        if held {
            counts.held += 1;
        } else {
            counts.checked += 1;
        }
        if enc.is_some() {
            counts.enclosed += 1;
        } else {
            counts.declined += 1;
        }
        if decided.is_ok() {
            counts.door_decided += 1;
        }
        for m in members(&mut rng, &boxes, 12) {
            let pt: Vec<Interval> = m.iter().map(|x| Interval::from_bounds(*x, *x)).collect();
            let at = eval::<Interval>(&e, &pt);
            let surely = undefined_at(&e, &pt);
            counts.members += 1;
            let mut note = |what: &str, counts_slot: &mut u64| {
                *counts_slot += 1;
                if report.len() < 12 {
                    report.push(format!(
                        "{what}: graph {g} seed {seed} held={held} boxes={boxes:?} member={m:?}\n  e={e:?}\n  value=[{:e},{:e}] cert={} enc={:?} at=[{:e},{:e}] cert={} thr={threshold:e} decided={decided:?}",
                        value.lo(), value.hi(), value.is_certified(),
                        enc.map(|x| (x.lo(), x.hi())), at.lo(), at.hi(), at.is_certified()
                    ));
                }
            };
            if !at.is_certified() {
                counts.undefined_members += 1;
                if !surely {
                    counts.edge_members += 1;
                    continue;
                }
                if held {
                    note("HELD-UNDEFINED-MEMBER", &mut counts.held_undefined);
                } else if enc.is_some() {
                    note("CHECKED-ENCLOSES-UNDEFINED", &mut counts.checked_undefined);
                }
                if !held && over.is_some() {
                    note("BOX-ENCLOSURE-OVER-UNDEFINED", &mut counts.box_enclosure_wrong);
                }
                if !held && decided.is_ok() {
                    note("DECIDED-OVER-UNDEFINED", &mut counts.door_wrong);
                }
                continue;
            }
            if held && (at.hi() < value.lo() || at.lo() > value.hi()) {
                note("VALUE-MISSES-MEMBER", &mut counts.value_misses);
            }
            if let Some(x) = enc {
                if at.hi() < x.lo() || at.lo() > x.hi() {
                    note("HARD", &mut counts.hard);
                } else if at.lo() < x.lo() || at.hi() > x.hi() {
                    counts.soft += 1;
                    if std::env::var_os("READ_PROBE_RATIONAL").is_some() {
                        println!("SOFTX|{}|{:?}|{:?}|{:?}", py(&e), m, x.lo(), x.hi());
                    }
                }
            }
            if let Some(x) = over {
                if at.hi() < x.lo() || at.lo() > x.hi() {
                    note("BOX-ENCLOSURE-MISSES", &mut counts.box_enclosure_wrong);
                }
            }
            if let Ok(d) = &decided {
                let (lo, hi) = (at.lo() - threshold, at.hi() - threshold);
                let wrong = match d.sign {
                    Sign::Positive => hi < 0.0,
                    Sign::Negative => lo > 0.0,
                    Sign::Zero => {
                        counts.door_zero += 1;
                        lo > 1e-6 || hi < -1e-6
                    }
                };
                if wrong {
                    note("DOOR-WRONG-SIGN", &mut counts.door_wrong);
                }
            }
        }
    }
}

#[test]
#[ignore = "reviewer probe: run by name"]
fn review_probe_first_order_holds_every_member_of_random_graphs() {
    let graphs: u64 = std::env::var("READ_PROBE_GRAPHS")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(4000);
    let seed: u64 = std::env::var("READ_PROBE_SEED")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(0x5eed_1234_abcd);
    let mut counts = Counts::default();
    let mut report = Vec::new();
    run(seed, graphs, &mut counts, &mut report);
    for r in &report {
        println!("{r}\n");
    }
    println!("{counts:#?}");
    assert_eq!(
        (counts.hard, counts.checked_undefined, counts.held_undefined, counts.door_wrong, counts.box_enclosure_wrong),
        (0, 0, 0, 0, 0),
        "an enclosure a member escapes"
    );
}
