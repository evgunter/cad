#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture;
use editor_core::test_support::evaluate;
use editor_core::{Bodies, CancelToken, EvalOptions, LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId};
use fixture::{insert, len};
use geom_core::Tol;

#[derive(Clone, Copy, Debug)]
enum L { C(f64, f64, f64), B(f64, f64, f64, f64) }
use L::{B, C};
type P = (&'static [L], f64, f64);

fn prism(doc: ProfileDoc, target: Option<RecipeNodeId>, (loops, z0, z1): P) -> (ProfileDoc, RecipeNodeId) {
    let loops = loops.iter().map(|l| match *l {
        C(x, y, r) => LoopProgram::Circle { centre: [len(x), len(y)], radius: len(r) }.into(),
        B(x0, x1, y0, y1) => LoopProgram::polygon(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]).unwrap().into(),
    }).collect();
    let (doc, p) = insert(doc, Node::Profile(ProfileProgram { loops, ids: Vec::new(), on: None }));
    let (doc, b) = insert(doc, Node::Extrude { profile: p.into(), distance: len(z1 - z0), slide: editor_core::straight() });
    match target { None => (doc, b), Some(t) => fixture::slid(doc, t, b, [0.0, 0.0, z0]) }
}

const PAIRS: &[(&str, P, P)] = &[
    ("shaft-in-bore-flush", (&[B(-1., 1., -1., 1.), C(0., 0., 0.3)], 0., 1.), (&[C(0., 0., 0.3)], 0., 1.)),
    ("shaft-in-bore-long", (&[B(-1., 1., -1., 1.), C(0., 0., 0.3)], 0., 1.), (&[C(0., 0., 0.3)], -0.5, 1.5)),
    ("ring-on-shaft-short", (&[B(-1., 1., -1., 1.), C(0., 0., 0.3)], 0., 1.), (&[C(0., 0., 0.3)], 0.25, 0.75)),
    ("post-on-plate-round", (&[B(-1., 1., -1., 1.)], 0., 0.5), (&[C(0., 0., 0.3)], 0.5, 1.5)),
    ("post-on-plate-square", (&[B(-1., 1., -1., 1.)], 0., 0.5), (&[B(-0.3, 0.3, -0.3, 0.3)], 0.5, 1.5)),
    ("coaxial-stack", (&[C(0., 0., 0.6)], 0., 0.5), (&[C(0., 0., 0.6)], 0.5, 1.5)),
    ("peg-in-plate-blind", (&[B(-1., 1., -1., 1.)], 0., 0.5), (&[C(0., 0., 0.3)], 0.25, 1.5)),
    ("tangent-rounds", (&[C(-0.5, 0., 0.5)], 0., 1.), (&[C(0.5, 0., 0.5)], 0., 1.)),
    ("near-rounds-2e-9", (&[C(-0.5, 0., 0.5)], 0., 1.), (&[C(0.500000002, 0., 0.5)], 0., 1.)),
    ("near-rounds-1e-6", (&[C(-0.5, 0., 0.5)], 0., 1.), (&[C(0.500001, 0., 0.5)], 0., 1.)),
    ("overlap-rounds", (&[C(-0.4, 0., 0.5)], 0., 1.), (&[C(0.4, 0., 0.5)], 0., 1.)),
    ("crossed-bars", (&[B(-1., 1., -0.3, 0.3)], 0., 1.), (&[B(-0.3, 0.3, -1., 1.)], 0.25, 1.25)),
    ("side-by-side", (&[B(-1., 0., -1., 1.)], 0., 1.), (&[B(0., 1., -0.7, 0.7)], 0., 1.)),
    ("edge-touch", (&[B(-1., 0., -1., 0.)], 0., 1.), (&[B(0., 1., 0., 1.)], 0., 1.)),
    ("corner-touch", (&[B(-1., 0., -1., 0.)], 0., 1.), (&[B(0., 1., 0., 1.)], 1., 2.)),
    ("collar-round", (&[C(0., 0., 0.8), C(0., 0., 0.4)], 0., 1.), (&[C(0., 0., 0.4)], 0., 1.)),
];
const TOOLS: &[(&str, P)] = &[
    ("pin-centre", (&[C(0., 0., 0.1)], -1., 3.)),
    ("pin-equal", (&[C(0., 0., 0.3)], -1., 3.)),
    ("pin-wide", (&[C(0., 0., 0.7)], -1., 3.)),
    ("half-space", (&[B(0.05, 3., -3., 3.)], -1., 3.)),
    ("half-space-mid", (&[B(0., 3., -3., 3.)], -1., 3.)),
    ("slab-high", (&[B(-3., 3., -3., 3.)], 0.6, 3.)),
    ("slab-seat", (&[B(-3., 3., -3., 3.)], 0.5, 3.)),
    ("slab-low", (&[B(-3., 3., -3., 3.)], -1., 0.35)),
    ("square-pin", (&[B(-0.15, 0.2, -0.1, 0.25)], -1., 3.)),
    ("off-pin", (&[C(0.3, 0.1, 0.17)], -1., 3.)),
    ("blind-off-pin", (&[C(0.25, 0.1, 0.17)], 0.4, 3.)),
    ("far-corner", (&[B(0.6, 3., 0.6, 3.)], -1., 3.)),
];

fn grid(k: usize) {
    let (pn, a, b) = PAIRS[k];
    let log = std::env::var("PROBE_LOG").unwrap();
    let say = |m: String| { use std::io::Write; std::fs::OpenOptions::new().append(true).create(true).open(&log).unwrap().write_all(m.as_bytes()).unwrap(); };
    for swap in [false, true] {
        let (a, b) = if swap { (b, a) } else { (a, b) };
        for (tn, t) in TOOLS {
            for meet in [false, true] {
                say(format!("GRID\t{pn}\t{tn}\t{}\t{}\n", if meet { "meet" } else { "cut" }, if swap { "ba" } else { "ab" }));
                let went = std::panic::catch_unwind(|| {
                    let doc = ProfileDoc::empty_derived("zz-grid", Tol::witness());
                    let (doc, x) = prism(doc, None, a);
                    let doc_a = (doc, x);
                    let (doc, y) = prism(doc_a.0, Some(x), (b.0, b.1 - a.1, b.2 - a.1));
                    let (doc, asm) = insert(doc, Node::Assemble { members: Bodies::spelled(vec![x.into(), y.into()]) });
                    let (doc, t) = prism(doc, Some(x), (t.0, t.1 - a.1, t.2 - a.1));
                    let (doc, out) = insert(doc, if meet { Node::Intersect { members: Bodies::spelled(vec![asm.into(), t.into()]) } } else { Node::Subtract { from: asm.into(), tool: t.into() } });
                    let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
                    let a = ev.value(asm).is_some();
                    match ev.value(out) { Some(v) => format!("asm {a} built rows {} table {}", v.coincidences.len(), ev.table(doc.output(out, 0).unwrap()).map_or(0, |t| t.iter().count())), None => format!("asm {a} NOT BUILT {}", format!("{:?}", ev.stand(out)).chars().take(600).collect::<String>()) }
                });
                say(format!("END\t{}\n", went.unwrap_or_else(|_| "PANIC".into())));
            }
        }
    }
}
macro_rules! g { ($($n:ident $k:literal)*) => { $(#[test] fn $n() { grid($k) })* } }
g! { g0 0 g1 1 g2 2 g3 3 g4 4 g5 5 g6 6 g7 7 g8 8 g9 9 g10 10 g11 11 g12 12 g13 13 g14 14 g15 15 }
