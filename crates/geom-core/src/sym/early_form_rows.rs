//! **The early form is its node's own number**, valued atom by atom at
//! sampled members: what the read door's third method and the identity
//! test's early rung both rest on.

use super::super::super::form::{Form, Poly};
use super::super::super::{INDET_PI, note_witness, point, scalar};
use super::*;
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
        if id == INDET_PI {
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
                return match point::select_arms(Some(d)) {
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
            return scalar::number(op, payload, &xs).filter(|x| x.is_certified());
        }
        // A frozen node, or a place: the node's own value at the member.
        let at = &self.at;
        point::evaluate(
            self.sess,
            &mut self.nodes,
            SymId(id),
            &|s| at.get(&indet_param(s)).copied(),
            &|x| Some(Interval::from_f64(x)),
            &point::select_arms,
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
            0 => g.extend([
                Op::Powi(a, 2),
                Op::Sqrt(n),
                Op::Abs(a),
                Op::Sub(n + 1, n + 2),
            ]),
            1 => g.extend([
                Op::Sqrt(a),
                Op::Sqrt(a),
                Op::Mul(n, n + 1),
                Op::Sub(n + 2, b),
            ]),
            2 => g.extend([
                Op::Sin(a),
                Op::Cos(a),
                Op::Powi(n, 2),
                Op::Powi(n + 1, 2),
                Op::Add(n + 2, n + 3),
                Op::Mul(n + 4, b),
            ]),
            3 => g.extend([
                Op::Atan(a),
                Op::L(q),
                Op::Mul(n, n + 1),
                Op::Sin(n + 2),
                Op::Cos(n + 2),
                [
                    Op::Mul(n + 3, n + 4),
                    Op::Add(n + 3, n + 4),
                    Op::Div(n + 3, n + 4),
                ][rng.below(3)],
            ]),
            4 => g.extend([
                Op::Pi,
                Op::L(k),
                Op::Mul(n, n + 1),
                Op::L(d),
                Op::Div(n + 2, n + 3),
                Op::Add(n + 4, a),
                Op::Sin(n + 5),
                Op::Cos(n + 4),
                Op::Add(n + 6, n + 7),
            ]),
            5 => g.extend([
                Op::Sin(a),
                Op::Cos(b),
                Op::Mul(n, n + 1),
                Op::Add(a, b),
                Op::Sin(n + 3),
                Op::Sub(n + 2, n + 4),
            ]),
            6 => g.extend([Op::Div(a, b), Op::Sqrt(n), Op::Mul(n + 1, b)]),
            7 => g.extend([
                Op::Powi(b, 2),
                Op::Div(a, n),
                Op::Sqrt(n + 1),
                Op::Mul(n + 2, b),
            ]),
            8 => g.extend([Op::Mul(a, b), Op::Div(n, b), Op::Sub(n + 1, c)]),
            9 => g.extend([
                Op::Powi(b, 2),
                Op::L(0.5),
                Op::Add(n, n + 1),
                Op::Neg(n + 2),
                Op::Copysign(a, n + 2 + rng.below(2)),
                Op::Abs(a),
                Op::Sub(n + 4, n + 5),
            ]),
            10 => g.extend([
                Op::Sub(c, c),
                Op::Powi(b, 2),
                Op::Atan2(n, n + 1),
                Op::Add(n + 2, a),
            ]),
            11 => g.extend([
                Op::Max(a, b),
                Op::Min(a, b),
                Op::Add(n, n + 1),
                Op::Sub(n + 2, a),
            ]),
            12 => g.extend([
                Op::Sub(a, b),
                Op::Sel(n, b, a),
                Op::Max(a, b),
                Op::Sub(n + 1, n + 2),
            ]),
            13 => g.extend([
                Op::L(-q),
                Op::Mul(a, n),
                Op::Abs(n + 1),
                Op::Abs(a),
                Op::Sub(n + 2, n + 3),
            ]),
            _ => g.extend([
                Op::Powi(a, 2),
                Op::Neg(n),
                Op::L(-0.25),
                Op::Add(n + 1, n + 2),
                Op::Div(b, n + 3),
                Op::Div(n + 4, n + 3),
                Op::Sqrt(n + 5),
                Op::Abs(n + 3),
            ]),
        }
    }
}

fn rule_sets() -> Vec<(&'static str, SymRules)> {
    let s = SymRules::shipped();
    vec![
        ("shipped", s),
        (
            "no A",
            SymRules {
                sqrt_square: false,
                ..s
            },
        ),
        (
            "no B",
            SymRules {
                pythagoras: false,
                ..s
            },
        ),
        (
            "no A0",
            SymRules {
                const_fold: false,
                ..s
            },
        ),
        (
            "no early_ab",
            SymRules {
                early_ab: false,
                ..s
            },
        ),
        (
            "no D",
            SymRules {
                trig_of_atan: false,
                ..s
            },
        ),
        (
            "no H",
            SymRules {
                angle_sum: false,
                ..s
            },
        ),
        (
            "no F",
            SymRules {
                manifest_sign: false,
                ..s
            },
        ),
        (
            "no G",
            SymRules {
                canonical_root: false,
                ..s
            },
        ),
        (
            "no abs_square",
            SymRules {
                abs_square: false,
                ..s
            },
        ),
        (
            "no magnitude",
            SymRules {
                root_magnitude: false,
                ..s
            },
        ),
        (
            "no read",
            SymRules {
                decision_read: false,
                ..s
            },
        ),
    ]
}

/// **At every member that has a value, the early form of every valid node
/// is that value, and its enclosure holds it**: drawn graphs that end in the
/// shapes the rules rewrite, under the shipped rules or with one shut, over
/// boxes some of which end on a domain's edge. Each form is valued atom by atom at the box's corners
/// and at members within, against the expression's own interval there. Red
/// where a rule rewrites an atom to another real (seen with `sin² + cos²` made
/// `1 + 2⁻²⁰`).
#[test]
fn an_early_form_is_its_nodes_number_at_every_member() {
    // The run at a fixed seed holds the floors. The seed is one that is red for
    // the rule spoiled above: about one in five is, at this size.
    let k = forms_are_their_nodes(0xF, 40);
    assert!(k.rewritten > 0 && k.valued > 0 && k.enclosed > 0, "{k:?}");
    let (seed, n) = seeds();
    forms_are_their_nodes(seed ^ 0xEA21, n / 6);
}

/// What a run of [`forms_are_their_nodes`] compared.
#[derive(Debug, Default)]
struct Compared {
    /// Early forms that are not their node's plain one.
    rewritten: u64,
    /// Forms valued at a member that has a value.
    valued: u64,
    /// Enclosures read beside one.
    enclosed: u64,
}

fn forms_are_their_nodes(seed: u64, n: u64) -> Compared {
    let mut rng = Rng(seed);
    let sets = rule_sets();
    let mut k = Compared::default();
    let mut fails: Vec<String> = Vec::new();
    for gi in 0..n {
        let np = 1 + rng.below(3);
        let mut g = graph(&mut rng, np);
        if rng.below(2) == 0 {
            g.truncate(np + rng.below(8));
        }
        shapes(&mut rng, &mut g);
        let edges = [
            (0.0, 1.0),
            (-1.0, 1.0),
            (0.0, 1e-3),
            (-1.0, 0.0),
            (1.0, 2.0),
        ];
        let bx = if rng.below(4) == 0 {
            (0..np).map(|_| edges[rng.below(edges.len())]).collect()
        } else {
            a_box(&mut rng, np)
        };
        let ms = members(&mut rng, &bx);
        let drawn = [0, rng.below(sets.len())][rng.below(2)];
        let (name, rules) = sets[drawn];
        let _ = with_session_rules(budget(), rules, || {
            let ps = params(&bx);
            let v = eval::<S>(&g, &ps);
            note_witness(crate::Witness::Exact);
            SESSION.with(|s| {
                let mut slot = s.borrow_mut();
                let sess = slot.as_mut().expect("a session");
                let at_node = |p: &S| sess.node_of(p.node()).expect("a parameter's node").payload;
                let ids: Vec<u128> = ps.iter().map(|p| indet_param(at_node(p))).collect();
                let mut made = Vec::new();
                for (i, x) in v.iter().enumerate().skip(g.len().saturating_sub(9)) {
                    if x.own_number().is_certified() && opens(sess, x.node()) {
                        let form = early_form(sess, x.node());
                        k.rewritten += u64::from(*plain_form(sess, x.node()) != *form);
                        let enclosure = signed::enclose_form(&form, sess);
                        made.push((i, form, enclosure));
                    }
                }
                for m in ms.iter().step_by(3).chain(&ms[..1 << np]) {
                    let p: Vec<Interval> = m.iter().map(|&x| Interval::from_f64(x)).collect();
                    let own = eval::<Interval>(&g, &p);
                    let mut at = At {
                        sess,
                        at: ids.iter().copied().zip(p.iter().copied()).collect(),
                        memo: HashMap::new(),
                        nodes: IdMap::default(),
                    };
                    for (i, form, enclosure) in &made {
                        let own = own[*i];
                        if !own.is_certified() {
                            continue;
                        }
                        let valued = at.form(form);
                        k.valued += u64::from(valued.is_some());
                        k.enclosed += u64::from(enclosure.is_some());
                        for x in [valued, *enclosure].into_iter().flatten() {
                            if x.hi() < own.lo() || x.lo() > own.hi() {
                                fails.push(format!(
                                    "graph {gi} [{name}] node {i} at {m:?} over {bx:?}: \
                                     [{:e}, {:e}] against its own [{:e}, {:e}]\n  {:?}",
                                    x.lo(),
                                    x.hi(),
                                    own.lo(),
                                    own.hi(),
                                    &g[..=*i]
                                ));
                            }
                        }
                    }
                }
            });
        });
    }
    fails.truncate(6);
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    k
}
