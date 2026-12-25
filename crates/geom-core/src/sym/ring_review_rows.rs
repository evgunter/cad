//! Never merge: the reviewer's hunt over PR 11227's ring attempt.
use super::*;
use crate::Interval;

type S = Sym<Interval>;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn n(&mut self, k: usize) -> usize {
        ((self.next() >> 33) as usize) % k
    }
    fn u(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Clone, Debug)]
enum E {
    P(usize),
    L(f64),
    Shared(usize),
    Add(Box<E>, Box<E>),
    Sub(Box<E>, Box<E>),
    Mul(Box<E>, Box<E>),
    Div(Box<E>, Box<E>),
    Norm(Box<E>, Box<E>),
    Sin(Box<E>),
    Cos(Box<E>),
    Atan(Box<E>),
    Abs(Box<E>),
    Max(Box<E>, Box<E>),
}
use E::*;

fn b(e: E) -> Box<E> {
    Box::new(e)
}

fn expr(r: &mut R, d: usize, shared: usize) -> E {
    if d == 0 || r.n(9) == 0 {
        return match r.n(if shared > 0 { 7 } else { 5 }) {
            0..=2 => P(r.n(3)),
            3 => L(0.2 + r.u()),
            4 => L([0.5, 2.0, 0.3, 1.0 / 3.0, 1.7][r.n(5)]),
            _ => Shared(r.n(shared)),
        };
    }
    let mut x = || b(expr(r, d - 1, shared));
    let (p, q) = (x(), x());
    match r.n(18) {
        0..=3 => Add(p, q),
        4..=5 => Sub(p, q),
        6..=11 => Mul(p, q),
        12 => Div(p, b(Add(b(L(1.5)), b(Mul(q.clone(), q))))),
        13 => Norm(p, q),
        14 => Sin(b(Atan(p))),
        15 => Cos(b(Atan(p))),
        16 => {
            if r.n(2) == 0 {
                Sin(p)
            } else {
                Cos(p)
            }
        }
        _ => {
            if r.n(2) == 0 {
                Abs(p)
            } else {
                Max(p, q)
            }
        }
    }
}

/// A second spelling of the same real.
fn respell(r: &mut R, e: &E) -> E {
    let mut s = |x: &E| b(respell(r, x));
    let out = match e {
        P(_) | L(_) | Shared(_) => return e.clone(),
        Add(x, y) => Add(s(y), s(x)),
        Sub(x, y) => Sub(s(x), s(y)),
        Mul(x, y) => Mul(s(y), s(x)),
        Div(x, y) => Div(s(x), s(y)),
        Norm(x, y) => Norm(s(y), s(x)),
        Sin(x) => Sin(s(x)),
        Cos(x) => Cos(s(x)),
        Atan(x) => Atan(s(x)),
        Abs(x) => Abs(s(x)),
        Max(x, y) => Max(s(x), s(y)),
    };
    match (out, r.n(3)) {
        (Mul(x, y), 0) => match (*x, *y) {
            (Add(p, q), y) => Add(b(Mul(p, b(y.clone()))), b(Mul(q, b(y)))),
            (x, Add(p, q)) => Add(b(Mul(b(x.clone()), p)), b(Mul(b(x), q))),
            (Mul(p, q), y) => Mul(p, b(Mul(q, b(y)))),
            (x, y) => Mul(b(x), b(y)),
        },
        (Add(x, y), 0) => match *x {
            Add(p, q) => Add(p, b(Add(q, y))),
            x => Sub(b(x), b(Sub(b(L(0.0)), y))),
        },
        // sin(atan X) = X cos(atan X)
        (Sin(x), 0) => match *x {
            Atan(x) => Mul(x.clone(), b(Cos(b(Atan(x))))),
            x => Sin(b(x)),
        },
        (Norm(x, y), 0) => {
            let n = Norm(x.clone(), y.clone());
            Div(b(Add(b(Mul(x.clone(), x)), b(Mul(y.clone(), y)))), b(n))
        }
        (o, _) => o,
    }
}

/// The literal at `at` moved by a thousandth: another real.
fn bend(e: &mut E, at: &mut usize) {
    match e {
        L(x) => {
            if *at == 0 {
                *x *= 1.001;
            }
            *at = at.wrapping_sub(1);
        }
        P(_) | Shared(_) => {}
        Sin(x) | Cos(x) | Atan(x) | Abs(x) => bend(x, at),
        Add(x, y) | Sub(x, y) | Mul(x, y) | Div(x, y) | Norm(x, y) | Max(x, y) => {
            bend(x, at);
            bend(y, at);
        }
    }
}

fn value(e: &E, sh: &[f64]) -> f64 {
    let v = |e: &E| value(e, sh);
    match e {
        P(i) => [0.5, 0.31, 0.77][*i],
        L(x) => *x,
        Shared(i) => sh[*i],
        Add(x, y) => v(x) + v(y),
        Sub(x, y) => v(x) - v(y),
        Mul(x, y) => v(x) * v(y),
        Div(x, y) => v(x) / v(y),
        Norm(x, y) => (v(x) * v(x) + v(y) * v(y)).sqrt(),
        Sin(x) => v(x).sin(),
        Cos(x) => v(x).cos(),
        Atan(x) => v(x).atan(),
        Abs(x) => v(x).abs(),
        Max(x, y) => v(x).max(v(y)),
    }
}

fn build(e: &E, ps: &[S; 3], sh: &[S]) -> S {
    let v = |e: &E| build(e, ps, sh);
    match e {
        P(i) => ps[*i],
        L(x) => S::from_f64(*x),
        Shared(i) => sh[*i],
        Add(x, y) => v(x) + v(y),
        Sub(x, y) => v(x) - v(y),
        Mul(x, y) => v(x) * v(y),
        Div(x, y) => v(x) / v(y),
        Norm(x, y) => {
            let (x, y) = (v(x), v(y));
            (x * x + y * y).sqrt()
        }
        Sin(x) => v(x).sin(),
        Cos(x) => v(x).cos(),
        Atan(x) => v(x).atan(),
        Abs(x) => v(x).abs(),
        Max(x, y) => v(x).max(v(y)),
    }
}

#[derive(Default, Debug)]
struct Tally {
    cases: u64,
    asks: u64,
    stopped: u64,
    ring_proofs: u64,
    lost_to_small: u64,
    lost_to_full: u64,
    gained_over_small: u64,
    false_zero: u64,
    nodes: u64,
    differ: u64,
    door_nodes: u64,
    door_differ: u64,
}

struct Case {
    shared: Vec<E>,
    asks: Vec<(E, E, bool)>,
    /// A registration made before the ask of that index.
    register: Option<(usize, E, E)>,
    terms: usize,
}

fn case(r: &mut R) -> Case {
    let mut shared = Vec::new();
    for k in 0..r.n(4) {
        let d = 1 + r.n(2);
        shared.push(expr(r, d, k));
    }
    let n = shared.len();
    let asks = (0..1 + r.n(3))
        .map(|_| {
            let d = 2 + r.n(3);
            let e = expr(r, d, n);
            let mut o = respell(r, &e);
            let bent = r.n(4) == 0;
            if bent {
                let mut at = r.n(3);
                bend(&mut o, &mut at);
            }
            (e, o, bent)
        })
        .collect::<Vec<_>>();
    let register = (r.n(3) == 0).then(|| {
        let e = expr(r, 2, n);
        (r.n(asks.len()), respell(r, &e), e)
    });
    Case {
        shared,
        asks,
        register,
        terms: [4096, 4096, 1024, 256, 64][r.n(5)],
    }
}

/// Every ask's answer under `knob`, and with `check` every node the bound
/// did not stop compared with its form built from nothing at 1024 bits.
fn run(c: &Case, retry: SymRetry, knob: u8, check: Option<&mut Tally>) -> Vec<Option<(Rung, u8)>> {
    review_knob::set(knob);
    let budget = SymBudget {
        max_terms: c.terms,
        max_degree: 128,
    };
    let (out, _) = with_session_retry(budget, SymRules::shipped(), retry, || {
        let ps = ["x", "y", "z"].map(|n| {
            let at = match n {
                "x" => 0.5,
                "y" => 0.31,
                _ => 0.77,
            };
            let (lo, hi) = (at - 1e-3, at + 1e-3);
            S::param_over(
                ParamSymbol::new(test_utils::symbol_id(n)),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        });
        SESSION.with(|s| s.borrow_mut().as_mut().unwrap().witness = Some(crate::Witness::Exact));
        let mut sh = Vec::new();
        for e in &c.shared {
            let v = build(e, &ps, &sh);
            sh.push(v);
        }
        let mut out = Vec::new();
        let mut roots = Vec::new();
        for (k, (a, o, _)) in c.asks.iter().enumerate() {
            if let Some((at, x, y)) = &c.register
                && *at == k
            {
                let (x, y) = (build(x, &ps, &sh), build(y, &ps, &sh));
                // The record alone: the witness is the value channel's.
                SESSION.with(|s| {
                    s.borrow_mut()
                        .as_mut()
                        .unwrap()
                        .record_identity(x.node(), y.node())
                });
                let m = x * ps[0] - y * ps[0];
                roots.push(m.node());
                out.push(discharge_in(m.node(), Path::Decision));
            }
            let m = build(a, &ps, &sh) - build(o, &ps, &sh);
            roots.push(m.node());
            out.push(discharge_in(m.node(), Path::Decision));
        }
        if let Some(t) = check {
            SESSION.with(|s| {
                let mut s = s.borrow_mut();
                let sess = s.as_mut().unwrap();
                for registry in [false, true] {
                    let firsts: Vec<(SymId, Arc<Form>)> = if registry {
                        sess.node.node_forms.forms_door.clone()
                    } else {
                        sess.over_brackets.forms_early.clone()
                    }
                    .into_iter()
                    .filter(|(id, _)| !sess.ring_stopped_at(registry, *id))
                    .collect();
                    let mut memo = IdMap::default();
                    rational::with_coeff_bound(1024, || {
                        for (id, f) in &firsts {
                            let g = form_in(sess, &mut memo, *id, true, registry, false, false);
                            let same = *g == **f;
                            if registry {
                                t.door_nodes += 1;
                                t.door_differ += u64::from(!same);
                            } else {
                                t.nodes += 1;
                                t.differ += u64::from(!same);
                            }
                            if !same {
                                eprintln!(
                                    "DIFFERS registry={registry} terms={} {:?}",
                                    c.terms,
                                    sess.node_of(*id).map(|n| n.op)
                                );
                            }
                        }
                    });
                }
                t.stopped += roots
                    .iter()
                    .filter(|r| sess.ring_stopped_at(false, **r))
                    .count() as u64;
            });
        }
        out
    });
    review_knob::set(0);
    out
}

fn hunt(seed: u64, secs: u64) -> Tally {
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let ring = SymRetry {
        bits: Some(1024),
        ..SymRetry::none()
    };
    let drive = SymRetry {
        bits: Some(1024),
        ..SymRetry::kept_atom()
    };
    let mut t = Tally::default();
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_secs() < secs {
        let c = case(&mut r);
        t.cases += 1;
        let retry = if r.n(3) == 0 { drive } else { ring };
        let plain = run(
            &c,
            SymRetry {
                bits: None,
                ..retry
            },
            0,
            None,
        );
        let here = run(&c, retry, 0, Some(&mut t));
        let small = run(&c, retry, review_knob::NO_SKIP, None);
        let full = run(
            &c,
            retry,
            review_knob::NO_SKIP | review_knob::FULL_TERMS,
            None,
        );
        t.asks += here.len() as u64;
        for k in 0..here.len() {
            let (p, h, s, f) = (
                plain[k].is_some(),
                here[k].is_some(),
                small[k].is_some(),
                full[k].is_some(),
            );
            assert!(h || !p, "a proof of the narrower ladder lost");
            t.ring_proofs += u64::from(h && !p);
            t.gained_over_small += u64::from(h && !s);
            if s && !h {
                t.lost_to_small += 1;
                eprintln!(
                    "LOST TO SMALL seed {seed} case {} ask {k} terms {} {:?} asks {:?} shared {:?} reg {:?}",
                    t.cases, c.terms, small[k], c.asks, c.shared, c.register
                );
            }
            if f && !h {
                t.lost_to_full += 1;
                eprintln!(
                    "LOST TO FULL seed {seed} case {} ask {k} terms {} smallproves {s}",
                    t.cases, c.terms
                );
            }
        }
        if c.register.is_none() {
            let mut sh = Vec::new();
            for e in &c.shared {
                let v = value(e, &sh);
                sh.push(v);
            }
            for (k, (a, o, bent)) in c.asks.iter().enumerate() {
                let (x, y) = (value(a, &sh), value(o, &sh));
                let off = (x - y).abs() > 1e-7 * (1.0 + x.abs() + y.abs());
                assert!(!off || *bent, "the respelling is another real: {a:?} {o:?}");
                if off && here[k].is_some() {
                    t.false_zero += 1;
                    eprintln!("FALSE ZERO {a:?} {o:?}");
                }
            }
        }
    }
    t
}

/// `RING_HUNT_SEED` and `RING_HUNT_SECS` choose the run.
#[test]
#[ignore = "the reviewer's hunt"]
fn the_ring_attempt_against_one_that_skips_nothing() {
    let get = |k: &str, d: u64| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let (seed, secs) = (get("RING_HUNT_SEED", 1), get("RING_HUNT_SECS", 40));
    let t = hunt(seed, secs);
    println!("seed {seed}: {t:?}");
    assert_eq!(
        (t.lost_to_small, t.false_zero, t.differ, t.door_differ),
        (0, 0, 0, 0)
    );
}

/// Prints one case of a hunt: `RING_HUNT_SEED`, `RING_CASE` (1-based).
#[test]
#[ignore = "the reviewer's replay"]
fn replay_one_case() {
    let get = |k: &str| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap()
    };
    let (seed, at) = (get("RING_HUNT_SEED"), get("RING_CASE"));
    let mut r = R(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 1..at {
        let _ = case(&mut r);
        let _ = r.n(3);
    }
    let c = case(&mut r);
    let ring = SymRetry {
        bits: Some(1024),
        ..SymRetry::none()
    };
    for terms in [c.terms, 4096, 65536] {
        let c = Case {
            shared: c.shared.clone(),
            asks: c.asks.clone(),
            register: c.register.clone(),
            terms,
        };
        for (name, knob) in [
            ("here", 0),
            ("skips nothing", 1),
            ("full terms, skips", 2),
            ("full, skips nothing", 3),
        ] {
            println!("terms {terms} {name}: {:?}", run(&c, ring, knob, None));
        }
    }
    // The first forms' sizes at the session's own terms.
    review_knob::set(0);
    let budget = SymBudget {
        max_terms: c.terms,
        max_degree: 128,
    };
    with_session_retry(budget, SymRules::shipped(), ring, || {
        let ps = [("x", 0.5), ("y", 0.31), ("z", 0.77)].map(|(n, at)| {
            let (lo, hi) = (at - 1e-3, at + 1e-3);
            S::param_over(
                ParamSymbol::new(test_utils::symbol_id(n)),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        });
        SESSION.with(|s| s.borrow_mut().as_mut().unwrap().witness = Some(crate::Witness::Exact));
        let mut sh = Vec::new();
        for e in &c.shared {
            let v = build(e, &ps, &sh);
            sh.push(v);
        }
        for (a, o, _) in &c.asks {
            let m = build(a, &ps, &sh) - build(o, &ps, &sh);
            let _ = discharge_in(m.node(), Path::Decision);
        }
        SESSION.with(|s| {
            let mut s = s.borrow_mut();
            let sess = s.as_mut().unwrap();
            let forms: Vec<_> = sess
                .over_brackets
                .forms_early
                .iter()
                .map(|(i, f)| (*i, f.clone()))
                .collect();
            let mut memo = IdMap::default();
            for (id, f) in &forms {
                let stopped = sess.ring_stopped_at(false, *id);
                let size = f.num.terms().len().max(f.den.terms().len());
                if size > attempt_budget(sess.budget, 1024).max_terms {
                    println!(
                        "  {:?} {size} terms, stopped {stopped}",
                        sess.node_of(*id).map(|n| n.op)
                    );
                }
                if !stopped {
                    let g = rational::with_coeff_bound(1024, || {
                        form_in(sess, &mut memo, *id, true, false, false, false)
                    });
                    if *g != **f {
                        let n = sess.node_of(*id).unwrap();
                        let show = |sess: &Session, f: &Form| {
                            let mut ids: Vec<u128> = f
                                .num
                                .monos()
                                .chain(f.den.monos())
                                .flat_map(|m| m.iter().map(|x| x.0))
                                .collect();
                            ids.dedup();
                            for i in ids {
                                println!(
                                    "     atom {i} {:?}",
                                    sess.atoms.get(&i).map(|a| (
                                        a.op,
                                        a.args[0].as_ref().map(|f| (f.num.clone(), f.den.clone()))
                                    ))
                                );
                            }
                        };
                        println!(
                            "  kid stopped {} kid {:?}",
                            sess.ring_stopped_at(false, n.kids[0]),
                            forms.iter().find(|x| x.0 == n.kids[0]).map(|x| &x.1.num)
                        );
                        println!("  first's atoms");
                        show(sess, f);
                        println!("  wide's atoms");
                        show(sess, &g);
                        for bits in [256u64, 1024, 256] {
                            sess.trig_closed.clear();
                            sess.reductions.clear();
                            let mut memo = IdMap::default();
                            let stops = form::ring_stops();
                            let h = rational::with_coeff_bound(bits, || {
                                form_in(sess, &mut memo, *id, true, false, false, false)
                            });
                            println!(
                                "  again at {bits}: first's {} wide's {} stops {}",
                                *h == **f,
                                h == g,
                                form::ring_stops() - stops
                            );
                        }
                        println!(
                            "  DIFFERS {:?}\n   first {f:?}\n   wide  {g:?}",
                            sess.node_of(*id).map(|n| n.op)
                        );
                    }
                }
            }
        });
    });
}

fn at_the_drives_dials(
    knob: u8,
    m: impl FnOnce([S; 6]) -> S,
) -> (Option<(Rung, u8)>, std::time::Duration) {
    review_knob::set(knob & 3);
    let retry = SymRetry {
        bits: (knob != 4).then_some(1024),
        ..SymRetry::kept_atom()
    };
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (out, _) = with_session_retry(budget, SymRules::shipped(), retry, || {
        let ps = ["x", "y", "z", "u", "v", "w"].map(|n| {
            S::param_over(
                ParamSymbol::new(test_utils::symbol_id(n)),
                Interval::from_bounds(0.5, 0.6),
                0.5,
                0.6,
            )
        });
        SESSION.with(|s| s.borrow_mut().as_mut().unwrap().witness = Some(crate::Witness::Exact));
        let m = m(ps);
        let t0 = std::time::Instant::now();
        (discharge_in(m.node(), Path::Decision), t0.elapsed())
    });
    review_knob::set(0);
    out
}

/// **An identity past the attempt's terms**, small expressions at the
/// drive's dials, under each arm.
#[test]
#[ignore = "the reviewer's table"]
fn identities_past_the_attempts_terms() {
    let c = || S::from_f64(1.0 / 3.0);
    let three = move || c() * c() * c();
    let six = move || c() * c() * c() * c() * c() * c();
    type M = Box<dyn Fn([S; 6]) -> S>;
    let mut rows: Vec<(String, M)> = Vec::new();
    for n in [9u32, 10, 11] {
        rows.push((
            format!("c^6*F - F*c^3*c^3, F = (1+x+y+z)^{n}"),
            Box::new(move |[x, y, z, ..]| {
                let f = (S::one() + x + y + z).powi(n as i32);
                six() * f - f * three() * three()
            }),
        ));
        rows.push((
            format!("(F + c^6) - c^3*c^3 - F, F = (1+x+y+z)^{n}"),
            Box::new(move |[x, y, z, ..]| {
                let f = (S::one() + x + y + z).powi(n as i32);
                (f + six()) - three() * three() - f
            }),
        ));
    }
    // The squared dot product of two vectors, each coordinate a sum of three.
    rows.push((
        "k^6*(a.b)^2 - (k^3*(a.b))^2, coordinates over six parameters".into(),
        Box::new(move |[x, y, z, u, v, w]| {
            let a = [x + y + z, x * u + y, z + w * x];
            let b = [u + v + w, v * x + w, u + y * w];
            let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            six() * (dot * dot) - (three() * dot) * (three() * dot)
        }),
    ));
    println!(
        "{:70} narrow | here | skips nothing /16 | skips, full terms | skips nothing, full",
        ""
    );
    for (name, m) in &rows {
        let cells: Vec<String> = [4u8, 0, 1, 2, 3]
            .iter()
            .map(|k| {
                let (o, t) = at_the_drives_dials(*k, m);
                format!(
                    "{} {:.1}ms",
                    if o.is_some() { "ZERO" } else { "-" },
                    t.as_secs_f64() * 1e3
                )
            })
            .collect();
        println!("{name:70} {}", cells.join(" | "));
    }
}

/// **What an ask costs where the first attempt froze early**: margins that
/// are no identity, with and without the ring attempt.
#[test]
#[ignore = "the reviewer's table"]
fn the_price_of_an_ask_the_ring_does_not_answer() {
    let which = std::env::var("RING_COST")
        .ok()
        .and_then(|v| v.parse::<usize>().ok());
    let lit = |k: i32| S::from_f64(1.0 / f64::from(2 * k + 3));
    type M = Box<dyn Fn([S; 6]) -> S>;
    let mut rows: Vec<(String, M)> = Vec::new();
    for n in [20i32, 80] {
        rows.push((
            format!("a sum of {n} products over one frozen power"),
            Box::new(move |[x, y, z, u, ..]| {
                let l = lit(1) * x + lit(2) * y + lit(3) * z + lit(4);
                let f = l.powi(6);
                (0..n).fold(S::zero(), |a, k| {
                    let g = (lit(5 + k) * x + lit(6 + k) * y + z).powi(3);
                    a + (f * g) * u
                })
            }),
        ));
        rows.push((
            format!("{n} quotients with a shared factor"),
            Box::new(move |[x, y, z, u, ..]| {
                let l = lit(1) * x + lit(2) * y + lit(3) * z + lit(4);
                let f = l.powi(5);
                (0..n).fold(S::zero(), |a, k| {
                    let g = lit(5 + k) * x + lit(6 + k) * y * y + z + u;
                    a + (f * g) / (g * l + l * l * lit(k))
                })
            }),
        ));
        rows.push((
            format!("{n} roots and arctangents"),
            Box::new(move |[x, y, z, u, ..]| {
                let l = lit(1) * x + lit(2) * y + lit(3) * z + lit(4);
                let f = l.powi(4);
                (0..n).fold(S::zero(), |a, k| {
                    let g = f * (lit(5 + k) * x + lit(6 + k) * u);
                    let (s, c) = (g.atan() / S::from_f64(2.0)).sin_cos();
                    a + s * (g * g + l * l).sqrt() - c * g
                })
            }),
        ));
    }
    for (i, (name, m)) in rows.iter().enumerate() {
        if which.is_some_and(|w| w != i) {
            continue;
        }
        let (a, t) = at_the_drives_dials(4, m);
        println!(
            "{name:50} without {} {:9.1}ms",
            a.is_some(),
            t.as_secs_f64() * 1e3
        );
        let (b, u) = at_the_drives_dials(0, m);
        println!(
            "{name:50} with    {} {:9.1}ms  x{:.0}",
            b.is_some(),
            u.as_secs_f64() * 1e3,
            u.as_secs_f64() / t.as_secs_f64()
        );
    }
}

/// Runs the cases `RING_CASE..RING_TO` of a hunt, the check alone.
#[test]
#[ignore = "the reviewer's replay"]
fn replay_the_check() {
    let get = |k: &str| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap()
    };
    let mut r = R(get("RING_HUNT_SEED").wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let ring = SymRetry {
        bits: Some(1024),
        ..SymRetry::none()
    };
    for k in 1..get("RING_TO") {
        let c = case(&mut r);
        let retry = if r.n(3) == 0 {
            SymRetry {
                bits: Some(1024),
                ..SymRetry::kept_atom()
            }
        } else {
            ring
        };
        if k < get("RING_CASE") {
            continue;
        }
        let mut t = Tally::default();
        let _ = run(&c, retry, 0, Some(&mut t));
        if t.differ + t.door_differ > 0 {
            println!("case {k} retry {retry:?}");
        }
    }
}

fn f64_param(n: &str) -> Sym<f64> {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(n)), 0.5)
}

const DRIVE: SymBudget = SymBudget {
    max_terms: 4096,
    max_degree: 128,
};

const RING: SymRetry = SymRetry {
    bits: Some(1024),
    ..SymRetry::kept_atom()
};

/// `(1 + x + y + z)^n`: 286 terms at `n = 10`.
fn dense(n: i32) -> Sym<f64> {
    let [x, y, z] = ["x", "y", "z"].map(f64_param);
    (Sym::one() + x + y + z).powi(n)
}

/// **The session has its own terms again after a ring attempt**: an
/// identity of 286 terms is proved after an ask that the wider ring left
/// open. Red with `WalkScope` keeping the attempt's budget.
#[test]
fn the_sessions_terms_stand_after_a_ring_attempt() {
    with_session_retry(DRIVE, SymRules::shipped(), RING, || {
        let c = Sym::<f64>::from_f64(1.0 / 3.0);
        let past = c * c * c * c * c * c * f64_param("x");
        assert_eq!(discharge_in(past.node(), Path::Decision), None);
        let m = dense(10) - dense(5) * dense(5);
        assert!(discharge_in(m.node(), Path::Decision).is_some());
    });
}

/// **An alignment past the bound is a stop**: `1 + 2^-300` is one
/// coefficient of 301 bits. Red with `Rat::add` keeping silent about it.
#[test]
fn a_sum_the_bound_would_not_align_is_asked_at_the_wider_ring() {
    with_session_retry(DRIVE, SymRules::shipped(), RING, || {
        let (one, tiny) = (Sym::<f64>::one(), Sym::<f64>::from_f64(2f64.powi(-300)));
        let m = (one + tiny) - one - tiny;
        assert!(matches!(
            discharge_in(m.node(), Path::Decision),
            Some((_, 1..))
        ));
    });
}

/// **A form handed over that is past the attempt's terms loses a proof**
/// that the attempt makes where it is handed nothing, and at the session's
/// terms: a product by it freezes. Red at the reviewed head.
#[test]
#[ignore = "red: the finding"]
fn a_large_form_beside_a_stopped_factor_is_still_proved() {
    let c = || Sym::<f64>::from_f64(1.0 / 3.0);
    let three = || c() * c() * c();
    let ask = |n: i32| {
        with_session_retry(DRIVE, SymRules::shipped(), RING, || {
            let f = dense(n);
            let six = c() * c() * c() * c() * c() * c();
            discharge_in((six * f - f * three() * three()).node(), Path::Decision)
        })
        .0
    };
    assert!(ask(9).is_some(), "220 terms");
    assert!(ask(10).is_some(), "286 terms");
}
