//! PROBE rows for the read door's third method: the early form valued at
//! members, atom by atom, against the expression's own value there.

use super::*;
use crate::sym::form::{Form, Poly};
use std::collections::HashMap;

/// A form valued at a member (`at`, a parameter's point by indeterminate),
/// every atom entered; `None` where an indeterminate has no value here.
struct At<'a> {
    sess: &'a Session,
    at: HashMap<u128, Interval>,
    memo: HashMap<u128, Option<Interval>>,
    nodes: IdMap<Option<Interval>>,
}

impl At<'_> {
    fn poly(&mut self, p: &Poly) -> Option<Interval> {
        let mut acc = Interval::zero();
        for (m, c) in p.terms() {
            let (lo, hi) = c.f64_bracket()?;
            let mut t = Interval::from_bounds(lo, hi);
            for &(id, e) in m {
                t = t * Real::powi(self.indet(id)?, e as i32);
            }
            acc = acc + t;
        }
        Some(acc)
    }
    fn form(&mut self, f: &Form) -> Option<Interval> {
        if f.poisoned {
            return None;
        }
        let q = self.poly(&f.num)? / self.poly(&f.den)?;
        q.is_certified().then_some(q)
    }
    fn indet(&mut self, id: u128) -> Option<Interval> {
        if id == crate::sym::INDET_PI {
            return Some(<Interval as Real>::pi());
        }
        if let Some(x) = self.at.get(&id) {
            return Some(*x);
        }
        if let Some(x) = self.memo.get(&id) {
            return *x;
        }
        let out = self.fresh(id);
        self.memo.insert(id, out);
        out
    }
    fn fresh(&mut self, id: u128) -> Option<Interval> {
        if let Some(a) = self.sess.atoms.get(&id) {
            let (op, payload, args) = (a.op, a.payload, a.args.clone());
            if op == SymOp::Select {
                let d = self.form(args[0].as_deref()?)?;
                return match crate::sym::point::select_arms(Some(d)) {
                    [k] => self.form(args[*k].as_deref()?),
                    [a, b] => Some(
                        self.form(args[*a].as_deref()?)?
                            .enclosure_hull(self.form(args[*b].as_deref()?)?),
                    ),
                    _ => None,
                };
            }
            let mut xs = Vec::new();
            for f in args.iter().flatten() {
                xs.push(self.form(f)?);
            }
            if op == SymOp::Sqrt && xs[0].hi() >= 0.0 {
                xs[0] = Interval::from_bounds(xs[0].lo().max(0.0), xs[0].hi());
            }
            return crate::sym::scalar::number(op, payload, &xs).filter(|x| x.is_certified());
        }
        // A frozen node, or a place: the node's own value at the member.
        let at = &self.at;
        crate::sym::point::evaluate(
            self.sess,
            &mut self.nodes,
            SymId(id),
            &|s| at.get(&indet_param(s)).copied(),
            &|x| Some(iv(x)),
            &crate::sym::point::select_arms,
        )
        .filter(|x| x.is_certified())
    }
}

/// Shapes the rules rewrite, over the last nodes of `g`.
fn shapes(rng: &mut Rng, g: &mut Vec<Op>) {
    for _ in 0..1 + rng.below(4) {
        let n = g.len();
        let a = n - 1 - rng.below(n.min(5));
        let b = n - 1 - rng.below(n.min(5));
        let c = rng.below(n);
        let q = [0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, -1.0, -0.5, -2.0, 1.25][rng.below(11)];
        let k = [1.0, 2.0, 3.0, 4.0, 5.0, 7.0, -1.0, -3.0][rng.below(8)];
        let d = [1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 12.0][rng.below(7)];
        match rng.below(15) {
            0 => g.extend([Op::Powi(a, 2), Op::Sqrt(n), Op::Abs(a), Op::Sub(n + 1, n + 2)]),
            1 => g.extend([Op::Sqrt(a), Op::Sqrt(a), Op::Mul(n, n + 1), Op::Sub(n + 2, b)]),
            2 => g.extend([Op::Sin(a), Op::Cos(a), Op::Powi(n, 2), Op::Powi(n + 1, 2), Op::Add(n + 2, n + 3), Op::Mul(n + 4, b)]),
            3 => g.extend([Op::Atan(a), Op::L(q), Op::Mul(n, n + 1), Op::Sin(n + 2), Op::Cos(n + 2), [Op::Mul(n + 3, n + 4), Op::Add(n + 3, n + 4), Op::Div(n + 3, n + 4)][rng.below(3)]]),
            4 => g.extend([Op::Pi, Op::L(k), Op::Mul(n, n + 1), Op::L(d), Op::Div(n + 2, n + 3), Op::Add(n + 4, a), Op::Sin(n + 5), Op::Cos(n + 4), Op::Add(n + 6, n + 7)]),
            5 => g.extend([Op::Sin(a), Op::Cos(b), Op::Mul(n, n + 1), Op::Add(a, b), Op::Sin(n + 3), Op::Sub(n + 2, n + 4)]),
            6 => g.extend([Op::Div(a, b), Op::Sqrt(n), Op::Mul(n + 1, b)]),
            7 => g.extend([Op::Powi(b, 2), Op::Div(a, n), Op::Sqrt(n + 1), Op::Mul(n + 2, b)]),
            8 => g.extend([Op::Mul(a, b), Op::Div(n, b), Op::Sub(n + 1, c)]),
            9 => g.extend([Op::Powi(b, 2), Op::L(0.5), Op::Add(n, n + 1), Op::Neg(n + 2), Op::Copysign(a, n + 2 + rng.below(2)), Op::Abs(a), Op::Sub(n + 4, n + 5)]),
            10 => g.extend([Op::Sub(c, c), Op::Powi(b, 2), Op::Atan2(n, n + 1), Op::Add(n + 2, a)]),
            11 => g.extend([Op::Max(a, b), Op::Min(a, b), Op::Add(n, n + 1), Op::Sub(n + 2, a)]),
            12 => g.extend([Op::Sub(a, b), Op::Sel(n, b, a), Op::Max(a, b), Op::Sub(n + 1, n + 2)]),
            13 => g.extend([Op::L(-q), Op::Mul(a, n), Op::Abs(n + 1), Op::Abs(a), Op::Sub(n + 2, n + 3)]),
            _ => g.extend([Op::Powi(a, 2), Op::Neg(n), Op::L(-0.25), Op::Add(n + 1, n + 2), Op::Div(b, n + 3), Op::Div(n + 4, n + 3), Op::Sqrt(n + 5), Op::Abs(n + 3)]),
        }
    }
}

fn rule_sets() -> Vec<(&'static str, SymRules)> {
    let s = SymRules::shipped();
    vec![
        ("shipped", s),
        ("no A", SymRules { sqrt_square: false, ..s }),
        ("no B", SymRules { pythagoras: false, ..s }),
        ("no A0", SymRules { const_fold: false, ..s }),
        ("no early_ab", SymRules { early_ab: false, ..s }),
        ("no D", SymRules { trig_of_atan: false, ..s }),
        ("no H", SymRules { angle_sum: false, ..s }),
        ("no F", SymRules { manifest_sign: false, ..s }),
        ("no G", SymRules { canonical_root: false, ..s }),
        ("no abs_square", SymRules { abs_square: false, ..s }),
        ("no magnitude", SymRules { root_magnitude: false, ..s }),
        ("no read", SymRules { decision_read: false, ..s }),
    ]
}

/// Claims 1, 2 and 4: at every member that has a value, the early form of
/// every valid node is that value, and its enclosure holds it.
#[test]
fn probe_the_early_form_is_the_nodes_number_at_every_member() {
    let (seed, n) = seeds();
    let mut rng = Rng(seed ^ 0xEA21);
    let sets = rule_sets();
    let (mut forms, mut encl, mut checks, mut valued, mut encl_checks, mut tight) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let (mut undefined, mut changed) = (0u64, 0u64);
    let mut fails: Vec<String> = Vec::new();
    for gi in 0..n {
        let np = 1 + rng.below(3);
        let mut g = graph(&mut rng, np);
        if rng.below(2) == 0 {
            g.truncate(np + rng.below(8));
        }
        shapes(&mut rng, &mut g);
        if rng.below(3) == 0 {
            for op in &mut g {
                if let Op::L(x) = *op && rng.below(3) == 0 {
                    *op = Op::Place(x);
                }
            }
        }
        let bx = if rng.below(4) == 0 {
            // Boxes that end on a domain's edge.
            (0..np).map(|_| [(0.0, 1.0), (-1.0, 1.0), (0.0, 1e-3), (-1.0, 0.0), (1.0, 2.0)][rng.below(5)]).collect()
        } else {
            a_box(&mut rng, np)
        };
        let ms = members(&mut rng, &bx);
        let (name, rules) = sets[if rng.below(2) == 0 { 0 } else { rng.below(sets.len()) }];
        let _ = with_session_rules(budget(), rules, || {
            let ps = params(&bx);
            let v = eval::<S>(&g, &ps);
            super::super::super::note_witness(crate::Witness::Exact);
            SESSION.with(|s| {
                let mut slot = s.borrow_mut();
                let sess = slot.as_mut().expect("a session");
                let ids: Vec<u128> = ps.iter().map(|p| indet_param(sess.node_of(p.node()).unwrap().payload)).collect();
                let from = g.len() - g.len().min(9);
                let mut made = Vec::new();
                for i in from..v.len() {
                    if !(v[i].own_number().is_certified() && opens(sess, v[i].node())) {
                        continue;
                    }
                    {
                        let f = early_form(sess, v[i].node());
                        let e = signed::enclose_form(&f, sess);
                        let plain = plain_form(sess, v[i].node());
                        changed += u64::from(*plain != *f);
                        made.push((i, f, e));
                    }
                }
                forms += made.len() as u64;
                encl += made.iter().filter(|m| m.2.is_some()).count() as u64;
                for m in ms.iter().step_by(3).chain(&ms[..1 << np]) {
                    let p: Vec<Interval> = m.iter().map(|&x| iv(x)).collect();
                    let own = eval::<Interval>(&g, &p);
                    let ownf = evalf(&g, m);
                    let mut at = At {
                        sess,
                        at: ids.iter().copied().zip(p.iter().copied()).collect(),
                        memo: HashMap::new(),
                        nodes: IdMap::default(),
                    };
                    for (i, f, e) in &made {
                        let own = own[*i];
                        if !own.is_certified() {
                            undefined += u64::from(ownf[*i].is_nan() && e.is_some());
                            continue;
                        }
                        checks += 1;
                        let mut bad = None;
                        if let Some(x) = at.form(f) {
                            valued += 1;
                            tight += u64::from(x.hi() - x.lo() < 1e-9 * (1.0 + x.hi().abs()));
                            if x.hi() < own.lo() || x.lo() > own.hi() {
                                bad = Some(("FORM", x));
                            }
                        }
                        if let Some(e) = e {
                            encl_checks += 1;
                            if e.hi() < own.lo() || e.lo() > own.hi() {
                                bad = Some(("ENCLOSURE", *e));
                            }
                        }
                        if let Some((what, x)) = bad && fails.len() < 6 {
                            fails.push(format!(
                                "{what} g{gi} [{name}] node {i} member {m:?}: early [{:e},{:e}] own [{:e},{:e}] box {bx:?}\n  {:?}",
                                x.lo(), x.hi(), own.lo(), own.hi(), &g[..=*i]
                            ));
                        }
                    }
                }
            });
        });
    }
    eprintln!("graphs {n} forms {forms} (other than the plain form {changed}) enclosed {encl}; member checks {checks}, form valued {valued} (narrow {tight}), enclosure {encl_checks}; members with no value under an answering enclosure {undefined}");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// Claim 2: the author's drawn row over my shapes, both signs counted.
#[test]
fn probe_a_sign_settled_over_rule_shapes_is_every_members() {
    let k = decisions_over_the_box_are_every_members(0xEA13, |rng, g| {
        shapes(rng, g);
        in_two_spellings(rng, g);
    });
    eprintln!("early settled {:?}", k.early_decided);
    let k = decisions_over_the_box_are_every_members(0xEA14, shapes);
    eprintln!("early settled, no spelling added {:?}; receipts [asks, read, settled, nodes, ns, worst ns] {:?}", k.early_decided, crate::sym::early_probe::take());
}

fn over(name: &str, lo: f64, hi: f64) -> S {
    Sym::param_over(ParamSymbol::new(test_utils::symbol_id(name)), Interval::from_bounds(lo, hi), lo, hi)
}
fn lit(x: f64) -> S {
    S::from_f64(x)
}
fn sign(m: S) -> Result<Sign, String> {
    m.sign_within(band()).map(|d| d.sign).map_err(|e| format!("{:?}", e.margin))
}

/// Claim 3: a place, a bound, a hull, a met value and an opaque one.
#[test]
fn probe_the_exceptions_under_the_third_method() {
    let pad = 20.0 * Tol::witness().eps();
    let ask = |what: &str, f: &dyn Fn(S) -> S| {
        let ((r, c), _) = with_session_rules(budget(), SymRules::shipped(), || {
            let x = over("rx", 0.2, 0.3);
            (sign(f(x)), read_counts().unwrap())
        });
        eprintln!("{what}: {r:?} by_early {}", c.by_early);
        r
    };
    let two = |x: S| (x * x).sqrt() - x.abs() - lit(pad);
    // A place equal to x at one member alone does not cancel with it.
    let r = ask("√(x²) − place(0.25)", &|x| (x * x).sqrt() - S::from_place(0.25));
    assert!(r.is_err());
    let r = ask("two + place(3·pad)", &|x| two(x) + S::from_place(3.0 * pad));
    assert_eq!(r, Ok(Sign::Positive));
    let r = ask("two + (place − place of one number)", &|x| two(x) + (S::from_place(0.1) - S::from_place(0.1)));
    assert_eq!(r, Ok(Sign::Negative));
    let r = ask("max(place, x) over x < place, less place", &|x| Real::max(S::from_place(0.4), x) - S::from_place(0.4) + two(x));
    eprintln!("  -> {r:?}");
    assert!(r != Ok(Sign::Positive) && r != Ok(Sign::Zero));
    let r = ask("two + bound(pad·3) − bound(pad)", &|x| two(x) + S::bound(iv(3.0 * pad), 3.0 * pad) - S::bound(iv(pad), pad));
    assert_eq!(r, Ok(Sign::Positive));
    let r = ask("opaque cancels itself", &|x| {
        let o = S::opaque(Interval::from_bounds(-1.0, 1.0));
        two(x) + o - o
    });
    assert_eq!(r, Ok(Sign::Negative));
    let r = ask("hull of x and 2x, less x", &|x| two(x) + (x.enclosure_hull(x + x) - x));
    assert!(r.is_err());
}

/// Claim 6: a value carried from a leaf over another box, whose bracket
/// this session never moved. Is a debug build's assertion quiet?
#[test]
fn probe_a_value_carried_from_another_box_is_no_rules_fault() {
    use super::super::super::{DriveMemo, with_session_memo};
    let memo = Arc::new(DriveMemo::new(budget(), SymRules::shipped()));
    // √(x²) − |x| + x·(x+1) − (x·x) − x/2 …: narrow in the early form alone.
    let margin = |x: S| {
        let j = Real::powi(x, 2).sqrt() - x.abs();
        lit(100.0) * j + x * lit(0.001)
    };
    let made = with_session_memo(budget(), SymRules::shipped(), &memo, || margin(over("rx", -0.001, 0.001))).0;
    let got = with_session_memo(budget(), SymRules::shipped(), &memo, || {
        let _x = over("rx", 300.0, 1000.0);
        let r = sign(made);
        (r, read_counts().unwrap())
    }).0;
    eprintln!("carried: value {:?} {got:?}", made.own_number());
}

/// The third method is asked of a pick's margin too, which no identity
/// test and no point reading is.
#[test]
fn probe_a_pick_builds_the_early_form() {
    let pad = 20.0 * Tol::witness().eps();
    let _ = with_session_rules(budget(), SymRules::shipped(), || {
        let x = over("rx", 0.2, 0.3);
        let m = (x * x).sqrt() - x.abs() - lit(pad);
        let r = m.decide_sign(crate::sym::Asks::Pick, band().into());
        eprintln!("pick {r:?} {:?}", read_counts().unwrap());
        assert_eq!(r.unwrap().sign, Sign::Negative);
    });
}

/// Claim 4: rules that drop a part undefined at a closed domain's edge.
#[test]
fn probe_a_dropped_part_at_a_domains_edge() {
    let pad = 20.0 * Tol::witness().eps();
    type F = fn(S) -> S;
    let rows: [(&str, f64, f64, F); 9] = [
        ("x/x − 1", 0.0, 1.0, |x| x / x - lit(1.0)),
        ("√x·√x − x", 0.0, 1.0, |x| x.sqrt() * x.sqrt() - x),
        ("√x·√x − x, x < 0", -0.5, 1.0, |x| x.sqrt() * x.sqrt() - x),
        ("√(−x)², x = 0 alone", 0.0, 1.0, |x| Real::powi((-x).sqrt(), 2) + x),
        ("asin x − asin x", 0.0, 1.0, |x| x.asin() - x.asin()),
        ("asin 2x − asin 2x", 0.0, 1.0, |x| (x + x).asin() - (x + x).asin()),
        ("atan2(0, x²)", 0.0, 1.0, |x| Real::atan2(x - x, x * x)),
        ("x²·x⁻²−1", 0.0, 1.0, |x| x * x * Real::powi(x, -2) - lit(1.0)),
        ("tan−tan over the pole", 1.0, 2.0, |x| x.tan() - x.tan()),
    ];
    for (what, lo, hi, f) in rows {
        let ((valid, r, c), _) = with_session_rules(budget(), SymRules::shipped(), || {
            let x = over("rx", lo, hi);
            let y = over("ry", 0.2, 0.3);
            let m = f(x) + (y * y).sqrt() - y.abs() - lit(pad);
            (m.own_number().is_certified(), sign(m), read_counts().unwrap())
        });
        eprintln!("{what} over [{lo}, {hi}]: value valid {valid}, {r:?}, by_early {}", c.by_early);
    }
}

/// One ask's price: seconds of the plain form, of the early form, and the
/// terms of each, in a session that built neither; and whether main's door
/// would have built the early form (it was asked the identity test).
fn price(build: &dyn Fn() -> S) -> (bool, bool, f64, f64, usize, usize, usize) {
    with_session_rules(budget(), SymRules::shipped(), || {
        let m = build();
        let open = m.own_number().is_certified() && m.own_number().sign_within(band()).is_err();
        let refuted = crate::sym::point::refutes(m.node());
        super::super::super::note_witness(crate::Witness::Exact);
        SESSION.with(|s| {
            let mut slot = s.borrow_mut();
            let sess = slot.as_mut().unwrap();
            let size = |f: &Form| f.num.terms().len() + f.den.terms().len();
            let t = std::time::Instant::now();
            let p = plain_form(sess, m.node());
            let tp = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            let e = early_form(sess, m.node());
            let te = t.elapsed().as_secs_f64();
            (open, refuted, tp, te, size(&p), size(&e), sess.over_brackets.forms_early.len())
        })
    }).0
}

/// Claim 7, drawn: the dearest early forms of small graphs whose margin
/// the value leaves open and the point reading refutes.
#[test]
fn price_the_dearest_drawn_early_forms() {
    let (seed, n) = seeds();
    let mut rng = Rng(seed ^ 0xC057);
    let mut all = Vec::new();
    let from = std::time::Instant::now();
    for _ in 0..n {
        if from.elapsed().as_secs() > 45 { break; }
        let np = 1 + rng.below(3);
        let mut g = graph(&mut rng, np);
        shapes(&mut rng, &mut g);
        let bx = a_box(&mut rng, np);
        let r = price(&|| *eval::<S>(&g, &params(&bx)).last().unwrap());
        if r.0 && r.1 { all.push((r, g)); }
    }
    let (p, e) = all.iter().fold((0.0, 0.0), |a, (r, _)| (a.0 + r.2, a.1 + r.3));
    all.sort_by(|a, b| b.0.3.total_cmp(&a.0.3));
    eprintln!("PRICE refuted open margins {}: plain {p:.2}s early {e:.2}s", all.len());
    for (r, g) in all.iter().take(4) {
        eprintln!("PRICE plain {:.3}s/{} terms, early {:.3}s/{} terms, {} nodes: {g:?}", r.2, r.4, r.3, r.5, r.6);
    }
}

/// Claim 7, authored: the signed area of a closed outline of `n` corners
/// less a target, each corner turned by a boxed angle, or its edges'
/// unit normals' offsets.
#[test]
fn price_authored_loops() {
    for n in [4usize, 8, 12, 16, 24] {
        let turned = || {
            let (t, r, h) = (over("rx", 0.29, 0.31), over("ry", 0.99, 1.01), over("rz", 0.1, 0.12));
            let pts: Vec<(S, S)> = (0..n).map(|k| {
                let a = S::from_f64(k as f64) * S::tau() / S::from_f64(n as f64) + t;
                let rk = if k % 2 == 0 { r } else { r + h };
                (rk * a.cos(), rk * a.sin())
            }).collect();
            area(&pts) - lit(2.9)
        };
        let offset = || {
            let (w, h, o) = (over("rx", 1.99, 2.01), over("ry", 0.99, 1.01), over("rz", 0.05, 0.06));
            let pts: Vec<(S, S)> = (0..n).map(|k| {
                let a = k as f64 * core::f64::consts::TAU / n as f64;
                (w * lit(a.cos()), h * lit(a.sin()))
            }).collect();
            let mut sum = area(&pts);
            for k in 0..n {
                let (p, q) = (pts[k], pts[(k + 1) % n]);
                let (dx, dy) = (q.0 - p.0, q.1 - p.1);
                sum = sum + o * (dx * dx + dy * dy).sqrt();
            }
            sum - lit(5.9)
        };
        for (what, b) in [("turned", &turned as &dyn Fn() -> S), ("offset", &offset)] {
            let r = price(b);
            eprintln!("LOOP {what} n {n}: open {} refuted {} plain {:.3}s/{} early {:.3}s/{} nodes {}", r.0, r.1, r.2, r.4, r.3, r.5, r.6);
        }
    }
}

fn area(p: &[(S, S)]) -> S {
    let mut a = lit(0.0);
    for k in 0..p.len() {
        let (u, v) = (p[k], p[(k + 1) % p.len()]);
        a = a + (u.0 * v.1 - u.1 * v.0);
    }
    a * lit(0.5)
}

/// Claim 7, authored: the area of an outline of `n` arcs, the `k`th of
/// bulge `b·cₖ` on its own chord, less a target: one margin of a document
/// with one moving bulge, decided through the whole ask.
#[test]
#[ignore = "an instrument: LOOP_N picks the arcs"]
fn price_an_outline_of_arcs() {
    let n: usize = std::env::var("LOOP_N").unwrap().parse().unwrap();
    let t = std::time::Instant::now();
    let build_at = |b: S| {
        let mut sum = lit(0.0);
        for k in 0..n {
            let bk = b * lit(1.0 + 0.0625 * k as f64);
            let theta = lit(4.0) * bk.atan();
            let chord = 1.0 + 0.125 * k as f64;
            // r = c·(1 + b²)/(4·b); the segment's area is r²(θ − sin θ)/2.
            let r = lit(chord) * (lit(1.0) + bk * bk) / (lit(4.0) * bk);
            sum = sum + r * r * (theta - theta.sin()) * lit(0.5);
        }
        sum
    };
    let build = || build_at(over("rx", 0.39, 0.41));
    // A target inside the margin's range, whose ends the first two methods
    // cannot place: the margin at the box's middle.
    let mid = with_session_rules(budget(), SymRules::shipped(), || build_at(over("rx", 0.4, 0.4)).own_number()).0.lo();
    let ((r, c), sym) = with_session_rules(budget(), SymRules::shipped(), || {
        (sign(build() - lit(mid)), read_counts().unwrap())
    });
    eprintln!("ARCS n {n} mut {}: {r:?} in {:.3}s; early receipts {:?}; {c:?} {sym:?}", crate::sym::early_probe::mutant(), t.elapsed().as_secs_f64(), crate::sym::early_probe::take());
}
