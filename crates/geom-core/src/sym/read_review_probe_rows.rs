//! Reviewer probe (read door, claims 1 to 3): random straight-line
//! expression programs over one to four parameters, read through the
//! first-order enclosure and through the door, each checked at members
//! of the box by a point evaluation at bare `Interval` (an enclosure of
//! the real at that member, so a point enclosure DISJOINT from the
//! door's is a member outside it, with no tolerance).

use super::super::{ParamSymbol, Sym, SymBudget, SymRules, with_session_rules};
use super::*;
use crate::predicate::{Band, Sign};
use crate::spline::SpanLocate;
use crate::test_support::RawEnds as _;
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

/// **Whether the value of `prog` at a member, read as `read`, is shown
/// undefined.** An enclosure that holds no real shows it, but for a
/// selector that a point's rounding leaves either side of 0 over one
/// undefined arm: its reading is then undefined whichever arm the member
/// takes, and says nothing.
fn undefined_at(prog: &[Node], at: &[Interval], read: Interval) -> bool {
    let holds_a_real = |x: Interval| x.lo() <= x.hi();
    let value = |k: usize| eval(&prog[..=k], at, &|a, b| a.enclosure_hull(b));
    !holds_a_real(read)
        && !prog.iter().any(|n| match *n {
            Node::Select(c, a, b) => {
                let c = value(c);
                (c.lo() <= 0.0 && 0.0 < c.hi()) && holds_a_real(value(a)) != holds_a_real(value(b))
            }
            _ => false,
        })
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
    /// Members whose point enclosure does not certify and whose `f64`
    /// reading is a number: no evidence either way, so they are skipped,
    /// counted, printed in the report and bounded at one in a thousand
    /// members (35 of 1,516,974 the most over three seeds).
    member_unverified: u64,
    member_disjoint: u64,
    member_mid_outside: u64,
    meet_empty: u64,
    door_decided: u64,
    door_wrong_sign: u64,
    door_decided_invalid: u64,
    door_decided_invalid_with_undefined_member: u64,
    tighter_than_value: u64,
}

/// This sweep's seed: drawn per process and logged by the workspace's
/// fuzz harness (`CAD_FUZZ_SEED` replays it), never zero.
fn fuzz_seed(label: &str) -> u64 {
    let s = test_utils::fuzz::seed();
    println!(
        "[fuzz] {label}: seed=0x{s:016x} effort={} — replay with CAD_FUZZ_SEED=0x{s:016x}",
        test_utils::fuzz::effort()
    );
    s | 1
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
        // Whether a member is undefined ([`undefined_at`]). One that does
        // not certify but holds reals (a cancellation rounding to
        // `[-ulp, ulp]` under a root, an argument exactly at `asin`'s edge)
        // is no evidence either way.
        let (pts, undefined): (Vec<Interval>, Vec<bool>) = ms
            .iter()
            .map(|m| {
                let p: Vec<Interval> = m.iter().map(|&x| Interval::from_bounds(x, x)).collect();
                let read = eval(&prog, &p, &|a, b| a.enclosure_hull(b));
                (read, undefined_at(&prog, &p, read))
            })
            .unzip();
        k.programs += 1;
        let ((value, held, checked, door), _) =
            with_session_rules(budget, SymRules::shipped(), || {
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
            for ((m, p), &nan) in ms.iter().zip(&pts).zip(&undefined) {
                k.members += 1;
                if !p.is_certified() && !nan {
                    k.member_unverified += 1;
                    continue;
                }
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
                            p.lo(),
                            p.hi(),
                            enc.lo(),
                            enc.hi(),
                            value.lo(),
                            value.hi()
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
            for ((m, p), &nan) in ms.iter().zip(&pts).zip(&undefined) {
                if !p.is_certified() {
                    if !value_ok && nan {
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
    let base = fuzz_seed("read door probe: programs");
    for seed in 1..=8u64 {
        let k = run(
            base ^ seed.wrapping_mul(7919),
            test_utils::fuzz::scaled(2500) as u64,
            false,
        );
        eprintln!("seed {seed}: {k:?}");
        total.programs += k.programs;
        total.value_certified += k.value_certified;
        total.held_read += k.held_read;
        total.held_declined += k.held_declined;
        total.checked_read += k.checked_read;
        total.members += k.members;
        total.member_undefined_under_read += k.member_undefined_under_read;
        total.member_unverified += k.member_unverified;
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
    assert!(
        total.member_unverified * 1000 <= total.members,
        "members skipped unverified: {total:?}"
    );
    assert_eq!(
        total.door_decided_invalid_with_undefined_member, 0,
        "{total:?}"
    );
    // The probe is no probe if the door never reads.
    assert!(
        total.held_read > 2000 && total.door_decided > 500,
        "{total:?}"
    );
}

/// The same with hulls in the programs: a hull's point evaluation is the
/// set between its operands, so only a disjoint member is counted.
#[test]
fn random_programs_with_hulls_hold_every_member() {
    let k = run(
        fuzz_seed("read door probe: programs with hulls"),
        test_utils::fuzz::scaled(6000) as u64,
        true,
    );
    eprintln!("hulls: {k:?}");
    assert_eq!(k.member_disjoint, 0, "{k:?}");
    assert_eq!(k.meet_empty, 0, "{k:?}");
    assert_eq!(k.door_wrong_sign, 0, "{k:?}");
    assert!(
        k.member_unverified * 1000 <= k.members,
        "members skipped unverified: {k:?}"
    );
}

fn first_order_of(m: S, domain: Domain) -> Option<Interval> {
    SESSION.with(|s| {
        let mut slot = s.borrow_mut();
        let sess = slot.as_mut().expect("a session");
        first_order(sess, m.node(), domain)
    })
}

fn bound(name: &str, lo: f64, hi: f64) -> S {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

fn session<R>(f: impl FnOnce() -> R) -> R {
    with_session_rules(
        SymBudget {
            max_terms: 4096,
            max_degree: 128,
        },
        SymRules::shipped(),
        f,
    )
    .0
}

/// **A posed reading's value and its formula's first-order enclosure are
/// two enclosures of one real** (claim 3): each of the posed readings,
/// over boxes of several widths, meets its formula's enclosure, and the
/// point evaluation of the READING at members is not disjoint from it.
#[test]
fn a_posed_readings_value_meets_its_formulas_enclosure() {
    use super::super::scalar::readings as r;
    type Row = (
        &'static str,
        fn(S, S) -> S,
        fn(Interval, Interval) -> Interval,
    );
    let rows: [Row; 10] = [
        (
            "difference_dot",
            r::difference_dot::<S>,
            r::difference_dot::<Interval>,
        ),
        (
            "harmonic_belly",
            r::harmonic_belly::<S>,
            r::harmonic_belly::<Interval>,
        ),
        (
            "quartic_disc",
            r::quartic_disc::<S>,
            r::quartic_disc::<Interval>,
        ),
        (
            "quartic_depth",
            r::quartic_depth::<S>,
            r::quartic_depth::<Interval>,
        ),
        (
            "sin_of_a_twelfth",
            r::sin_of_a_twelfth::<S>,
            r::sin_of_a_twelfth::<Interval>,
        ),
        (
            "nearest_rotation",
            r::read_rotation::<S>,
            r::read_rotation::<Interval>,
        ),
        ("nearest_unit", r::read_unit::<S>, r::read_unit::<Interval>),
        (
            "unit_along",
            r::read_unit_along::<S>,
            r::read_unit_along::<Interval>,
        ),
        (
            "cross_of_units",
            r::read_cross_of_units::<S>,
            r::read_cross_of_units::<Interval>,
        ),
        (
            "meet_of_planes",
            r::read_meet_of_planes::<S>,
            r::read_meet_of_planes::<Interval>,
        ),
    ];
    let mut checked = 0;
    for (what, at_sym, at_point) in rows {
        for (xl, xh, yl, yh) in [
            (0.5, 0.5 + 1e-9, 0.25, 0.25 + 1e-9),
            (0.5, 0.6, 0.25, 0.3),
            (-1.0, 1.0, 0.5, 1.5),
            (0.9, 1.1, 0.9, 1.1),
            (-2.0, 3.0, -1.0, 2.0),
        ] {
            let (value, held) = session(|| {
                let m = at_sym(bound("x", xl, xh), bound("y", yl, yh));
                let value = m.value();
                (
                    value,
                    value
                        .is_certified()
                        .then(|| first_order_of(m, Domain::Held))
                        .flatten(),
                )
            });
            let Some(enc) = held else { continue };
            assert!(
                enc.lo().max(value.lo()) <= enc.hi().min(value.hi()),
                "{what} over x [{xl}, {xh}] y [{yl}, {yh}]: the formula's enclosure [{:e}, {:e}] misses the reading's value [{:e}, {:e}]",
                enc.lo(),
                enc.hi(),
                value.lo(),
                value.hi()
            );
            for fx in [0.0, 0.3, 0.5, 1.0] {
                for fy in [0.0, 0.5, 0.77, 1.0] {
                    let (px, py) = (xl + fx * (xh - xl), yl + fy * (yh - yl));
                    let p = at_point(Interval::from_bounds(px, px), Interval::from_bounds(py, py));
                    if !p.is_certified() {
                        continue;
                    }
                    checked += 1;
                    assert!(
                        !(p.lo() > enc.hi() || p.hi() < enc.lo()),
                        "{what} at ({px}, {py}): [{:e}, {:e}] outside [{:e}, {:e}]",
                        p.lo(),
                        p.hi(),
                        enc.lo(),
                        enc.hi()
                    );
                }
            }
        }
    }
    assert!(checked > 100, "the row read {checked} members");
}

/// **A met reading keeps its first reading's node** (claim 3): the door
/// intersects the meet with the first reading's expression, and the
/// decision holds at members.
#[test]
fn a_met_reading_is_read_on_its_first_readings_expression() {
    let band = Band::linear(Tol::witness()).expect("a linear band");
    for (lo, hi) in [(0.0, 3.0), (0.9, 1.3), (-2.0, 0.5)] {
        let (value, enc, decided) = session(|| {
            let x = bound("x", lo, hi);
            let one = S::from_f64(1.0);
            let two = S::from_f64(2.0);
            let met = <S as Real>::meet_readings(x * x - two * x + one, || (x - one) * (x - one));
            // (x − 1)² − 1/8·x·x + 1/8·x·x + 1/8: positive at every member.
            let eighth = S::from_f64(0.125);
            let m = met - eighth * x * x + eighth * x * x + eighth;
            (
                m.value(),
                first_order_of(m, Domain::Held),
                m.sign_within(band),
            )
        });
        let enc = enc.expect("read");
        assert!(
            enc.lo().max(value.lo()) <= enc.hi().min(value.hi()),
            "over [{lo}, {hi}]: the first reading's enclosure misses the met value"
        );
        assert!(
            !matches!(decided.map(|d| d.sign), Ok(Sign::Negative | Sign::Zero)),
            "over [{lo}, {hi}]"
        );
    }
}

/// **A bracket moved under a node already built** (claim 5): the node's
/// value was made over the first bracket and the door reads its
/// expression over the second. The two enclosures are of different
/// boxes; where they miss each other the door declines and the value's
/// answer stands (`read::meet`), with no assertion reached.
#[test]
fn a_bracket_moved_under_a_built_node_declines() {
    let band = Band::linear(Tol::witness()).expect("a linear band");
    let out = std::panic::catch_unwind(|| {
        session(|| {
            let x = bound("x", 0.0, 1.0);
            let y = bound("y", 0.0, 1.0);
            // Undecided on its value, [-1, 2]; its expression is `x`.
            let m = x + (y - y);
            let _ = bound("x", 5.0, 6.0);
            m.sign_within(band).map(|d| d.sign)
        })
    });
    let out = out.expect("no assertion is reached");
    assert!(out.is_err(), "the value's undecided answer stands: {out:?}");
}

/// **The first-order enclosure is not vacuous** (claim 14: a row that
/// fails where the enclosure grows): on these margins the door's
/// enclosure is no wider than a stated multiple of the true range.
#[test]
fn the_first_order_enclosure_is_within_a_stated_width_of_the_range() {
    type Row = (
        &'static str,
        fn(S, S) -> S,
        (f64, f64),
        (f64, f64),
        f64,
        f64,
    );
    // (expression, x, y, the true range's width, the factor allowed)
    let rows: [Row; 5] = [
        (
            "3x − 2x",
            |x, _| S::from_f64(3.0) * x - S::from_f64(2.0) * x,
            (1.0, 2.0),
            (3.0, 5.0),
            1.0,
            1.0 + 1e-9,
        ),
        (
            "(x + y) − y",
            |x, y| (x + y) - y,
            (0.0, 1.0),
            (-4.0, 4.0),
            1.0,
            1.0 + 1e-9,
        ),
        // A node read twice keeps both remainders: sin's does not cancel.
        (
            "sin(x) − sin(x) + y",
            |x, y| x.sin() - x.sin() + y,
            (0.0, 1.0),
            (0.0, 0.5),
            0.5,
            2.0,
        ),
        (
            "x² over [1, 1.1]",
            |x, _| x * x,
            (1.0, 1.1),
            (0.0, 1.0),
            0.21,
            1.1,
        ),
        (
            "sqrt(x) over [4, 4.4]",
            |x, _| x.sqrt(),
            (4.0, 4.4),
            (0.0, 1.0),
            0.097_617_696_340_303_1,
            1.1,
        ),
    ];
    for (what, f, (xl, xh), (yl, yh), width, factor) in rows {
        let enc =
            session(|| first_order_of(f(bound("x", xl, xh), bound("y", yl, yh)), Domain::Held))
                .unwrap_or_else(|| panic!("{what}: declined"));
        assert!(
            enc.hi() - enc.lo() <= width * factor,
            "{what}: [{:e}, {:e}] is wider than {factor} × {width}",
            enc.lo(),
            enc.hi()
        );
    }
}

/// Whether the real `a + b` is at most `bound`, exactly (TwoSum).
fn sum_le(a: f64, b: f64, bound: f64) -> bool {
    let s = a + b;
    let bb = s - a;
    let err = (a - (s - bb)) + (b - bb);
    s < bound || (s == bound && err <= 0.0)
}

/// Whether the real `a·b` is at most `bound`, exactly (TwoProduct).
fn product_le(a: f64, b: f64, bound: f64) -> bool {
    let p = a * b;
    let err = a.mul_add(b, -p);
    p < bound || (p == bound && err <= 0.0)
}

/// **The enclosure is outward at the last bit** (claim 1, an exact
/// reference where rounding matters): over random brackets, the corners
/// of `x + c`, `x − y` and `x·y`, whose reals are known exactly by
/// error-free transformations, lie inside the first-order enclosure.
/// Red under an enclosure whose range is rounded to nearest.
#[test]
fn the_enclosure_is_outward_at_the_last_bit() {
    let mut rng = Rng(0x5eed);
    let mut checked = 0u64;
    for _ in 0..4000 {
        let mut b = || {
            let c = (rng.unit() - 0.5) * 8.0;
            let w = rng.pick(&[1e-12, 1e-7, 1e-3, 0.1, 1.7]) * rng.unit();
            (c - w, c + w)
        };
        let ((xl, xh), (yl, yh)) = (b(), b());
        if !(xl < xh && yl < yh) {
            continue;
        }
        let c = (rng.unit() - 0.5) * 3.0;
        let (sum, diff, prod) = session(|| {
            let (x, y) = (bound("x", xl, xh), bound("y", yl, yh));
            (
                first_order_of(x + S::from_f64(c), Domain::Held).expect("sum"),
                first_order_of(x - y, Domain::Held).expect("difference"),
                first_order_of(x * y, Domain::Held).expect("product"),
            )
        });
        checked += 1;
        assert!(
            sum_le(xh, c, sum.hi()) && sum_le(-xl, -c, -sum.lo()),
            "x + c over [{xl:e}, {xh:e}], c = {c:e}: [{:e}, {:e}]",
            sum.lo(),
            sum.hi()
        );
        assert!(
            sum_le(xh, -yl, diff.hi()) && sum_le(-xl, yh, -diff.lo()),
            "x − y over [{xl:e}, {xh:e}] × [{yl:e}, {yh:e}]: [{:e}, {:e}]",
            diff.lo(),
            diff.hi()
        );
        for (px, py) in [(xl, yl), (xl, yh), (xh, yl), (xh, yh)] {
            assert!(
                product_le(px, py, prod.hi()) && product_le(-px, py, -prod.lo()),
                "x·y at ({px:e}, {py:e}): [{:e}, {:e}]",
                prod.lo(),
                prod.hi()
            );
        }
    }
    assert!(checked > 3000);
}

/// **A bracket that moves clears what the leaf read** (claim 5): the
/// same expression rebuilt over a moved bracket has the same node ids
/// and new values, so a form memoized over the first bracket would be
/// met with a value over the second. Red where `param_over` keeps the
/// door's memo across a moved bracket.
#[test]
fn a_moved_bracket_is_read_afresh() {
    let band = Band::linear(Tol::witness()).expect("a linear band");
    let (first, second) = session(|| {
        let build = |xl: f64, xh: f64| {
            let (x, y) = (bound("x", xl, xh), bound("y", 0.0, 1.0));
            (x * y - x * y) + x - S::from_f64(0.5)
        };
        let first = build(0.0, 1.0).sign_within(band).map(|d| d.sign);
        let second = build(5.0, 6.0).sign_within(band).map(|d| d.sign);
        (first, second)
    });
    assert!(first.is_err(), "x − 1/2 over [0, 1] straddles: {first:?}");
    assert_eq!(second, Ok(Sign::Positive), "x − 1/2 over [5, 6]");
}

/// **A margin the point reading refutes is read on its normal form
/// where the first-order read leaves it unsettled**: `x·y − x·y + x −
/// 1/2` over `x` in `[1, 2]`, `y` in `[3, 5]` is `x − 1/2`, in `[1/2,
/// 3/2]` at every member. The first-order enclosure keeps both
/// products' remainders and reads `[-1/2, 5/2]`; the point reading shows
/// the margin is no identity, so the ask does not climb; the normal form
/// (`x − 1/2`) reads it positive. (Recorded at the review head as
/// undecided; the fix pass made the normal form reachable.)
#[test]
fn a_refuted_margin_is_read_on_its_normal_form() {
    let band = Band::linear(Tol::witness()).expect("a linear band");
    let (first, decided) = session(|| {
        let (x, y) = (bound("x", 1.0, 2.0), bound("y", 3.0, 5.0));
        let m = x * y - x * y + x - S::from_f64(0.5);
        (
            first_order_of(m, Domain::Held),
            m.sign_within(band).map(|d| d.sign),
        )
    });
    let first = first.expect("read");
    assert!(
        first.lo() < 0.0,
        "the first-order enclosure alone straddles: {first:?}"
    );
    assert_eq!(decided, Ok(Sign::Positive));
}

/// The rows of a value's ends (`Sym::door_ends`), over the programs
/// this probe draws.
#[cfg(test)]
#[path = "read_ends_rows.rs"]
mod ends;
