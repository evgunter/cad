//! Throwaway: which sketches certify over a box. `sketch-drives [half...]`
#![allow(warnings, clippy::all)]
#[path = "/home/user/cad/crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
mod corpus {
    use editor_core::{Evaluation, RecipeNodeId};
    use topo::Body;
    pub fn body_of<T: geom_core::Decide + topo::AtRestPolicy>(_: &Evaluation<T>, _: RecipeNodeId) -> Body<T> { panic!() }
}
use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::*;
use editor_core::{ProgramStep as P, ProgramTarget as G};
use fixture::{Recorder, len};
use geom_core::Tol;
use std::collections::BTreeMap;
type C = (f64, i8);
type V = (C, C, f64);
fn at((b, k): C) -> Formula {
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    match k {
        0 => len(b),
        1 => if b == 0.0 { s } else { Formula::add(len(b), s).unwrap() },
        _ => Formula::sub(len(b), s).unwrap(),
    }
}
fn chain(vs: &[V]) -> LoopProgram<Formula> {
    let mut out = vec![P::At([at(vs[0].0), at(vs[0].1)])];
    let step = |to: G<Formula>, b: f64| if b == 0.0 { P::LineTo(to) } else {
        P::ArcTo(ProgramArcData::Bulge { target: to, b: fixture::scl(b) })
    };
    for v in &vs[1..] { out.push(step(G::Point([at(v.0), at(v.1)]), v.2)); }
    out.push(step(G::Start, vs[0].2));
    LoopProgram::Chain(out)
}
const fn k(x: f64) -> C { (x, 0) }
const fn m(x: f64) -> C { (x, 1) }
const fn n(x: f64) -> C { (x, -1) }
fn poly(v: &[(C, C)]) -> LoopProgram<Formula> { chain(&v.iter().map(|&(x, y)| (x, y, 0.0)).collect::<Vec<_>>()) }
fn circle(c: [C; 2], r: C) -> LoopProgram<Formula> { LoopProgram::Circle { centre: [at(c[0]), at(c[1])], radius: at(r) } }
fn l2(x: C, y: C) -> P<Formula> { P::LineTo(G::Point([at(x), at(y)])) }
fn dir(dx: f64, dy: f64) -> P<Formula> { P::Toward { dx: fixture::scl(dx), dy: fixture::scl(dy) } }
fn stadium_at(x0: C, x1: C, y0: C, y1: C, run: C) -> LoopProgram<Formula> {
    LoopProgram::Chain(vec![P::At([at(x0), at(y0)]), l2(x1, y0), P::Tangent, P::ArcTo(ProgramArcData::End { target: G::Point([at(x1), at(y1)]) }), P::Tangent, P::Line(at(run)), P::Tangent, P::ArcTo(ProgramArcData::End { target: G::StartArriving })])
}
fn stadium(x1: C, y0: C, y1: C) -> LoopProgram<Formula> { stadium_at(k(0.), x1, y0, y1, x1) }
fn cases(h: f64) -> Vec<(&'static str, Vec<LoopProgram<Formula>>)> {
    let q = 0.41421356237309503; // a quarter turn
    let sq = |a: f64, b: f64| poly(&[(k(a), k(a)), (k(b), k(a)), (k(b), k(b)), (k(a), k(b))]);
    vec![
        ("L, wall x=1", vec![poly(&[(k(0.), k(0.)), (k(2.), k(0.)), (k(2.), k(1.)), (m(1.), k(1.)), (m(1.), k(2.)), (k(0.), k(2.))])]),
        ("L, wall x=1.2", vec![poly(&[(k(0.), k(0.)), (k(2.), k(0.)), (k(2.), k(1.)), (m(1.2), k(1.)), (m(1.2), k(2.)), (k(0.), k(2.))])]),
        ("L, shelf y moves", vec![poly(&[(k(0.), k(0.)), (k(2.), k(0.)), (k(2.), m(1.)), (k(1.), m(1.)), (k(1.), k(2.)), (k(0.), k(2.))])]),
        ("L, both", vec![poly(&[(k(0.), k(0.)), (k(2.), k(0.)), (k(2.), m(1.)), (m(1.), m(1.)), (m(1.), k(2.)), (k(0.), k(2.))])]),
        ("L, thickness", vec![poly(&[(k(0.), k(0.)), (k(2.), k(0.)), (k(2.), m(0.2)), (m(0.2), m(0.2)), (m(0.2), k(2.)), (k(0.), k(2.))])]),
        ("L turned 0.6/0.8", vec![{ let r = |x: f64, y: f64| (0.8 * x - 0.6 * y, 0.6 * x + 0.8 * y); let p = |x, y| { let (a, b) = r(x, y); (k(a), k(b)) }; let mv = |x, y| { let (a, b) = r(x, y); (m(a), k(b)) }; poly(&[p(0., 0.), p(2., 0.), p(2., 1.), mv(1., 1.), mv(1., 2.), p(0., 2.)]) }]),
        ("T, stem width", vec![poly(&[(n(-0.5), k(0.)), (m(0.5), k(0.)), (m(0.5), k(1.)), (k(1.5), k(1.)), (k(1.5), k(2.)), (k(-1.5), k(2.)), (k(-1.5), k(1.)), (n(-0.5), k(1.))])]),
        ("T, stem slides", vec![poly(&[(m(-0.5), k(0.)), (m(0.5), k(0.)), (m(0.5), k(1.)), (k(1.5), k(1.)), (k(1.5), k(2.)), (k(-1.5), k(2.)), (k(-1.5), k(1.)), (m(-0.5), k(1.))])]),
        ("U, slot width", vec![poly(&[(k(0.), k(0.)), (k(3.), k(0.)), (k(3.), k(2.)), (m(2.), k(2.)), (m(2.), k(1.)), (n(1.), k(1.)), (n(1.), k(2.)), (k(0.), k(2.))])]),
        ("U, slot depth", vec![poly(&[(k(0.), k(0.)), (k(3.), k(0.)), (k(3.), k(2.)), (k(2.), k(2.)), (k(2.), m(1.)), (k(1.), m(1.)), (k(1.), k(2.)), (k(0.), k(2.))])]),
        ("step, two treads", vec![poly(&[(k(0.), k(0.)), (k(3.), k(0.)), (k(3.), k(1.)), (m(2.), k(1.)), (m(2.), k(2.)), (k(1.), k(2.)), (k(1.), k(3.)), (k(0.), k(3.))])]),
        ("cross, arm width", vec![poly(&[(n(-0.5), k(-2.)), (m(0.5), k(-2.)), (m(0.5), k(-0.5)), (k(2.), k(-0.5)), (k(2.), k(0.5)), (m(0.5), k(0.5)), (m(0.5), k(2.)), (n(-0.5), k(2.)), (n(-0.5), k(0.5)), (k(-2.), k(0.5)), (k(-2.), k(-0.5)), (n(-0.5), k(-0.5))])]),
        ("slot, length", vec![stadium(m(2.), k(0.), k(1.))]),
        ("slot, width", vec![stadium(k(2.), n(0.), m(1.))]),
        ("slot in a plate slides", vec![sq(-1., 5.), stadium_at(m(0.), m(2.), k(0.), k(1.), k(2.))]),
        ("L, inner corner round, wall", vec![LoopProgram::Chain(vec![P::At([at(k(0.)), at(k(0.))]), l2(k(2.), k(0.)), l2(k(2.), k(1.)), dir(-1., 0.), P::Fillet(len(0.2)), dir(0., 1.), P::FarEndTo([at(m(1.)), at(k(2.))]), l2(k(0.), k(2.)), P::LineTo(G::Start)])]),
        ("L, inner corner round, radius", vec![LoopProgram::Chain(vec![P::At([at(k(0.)), at(k(0.))]), l2(k(2.), k(0.)), l2(k(2.), k(1.)), dir(-1., 0.), P::Fillet(at(m(0.2))), dir(0., 1.), P::FarEndTo([at(k(1.)), at(k(2.))]), l2(k(0.), k(2.)), P::LineTo(G::Start)])]),
        ("L, outer corner round, wall", vec![chain(&[(k(0.2), k(0.), 0.), (k(2.), k(0.), 0.), (k(2.), k(1.), 0.), (m(1.), k(1.), 0.), (m(1.), k(2.), 0.), (k(0.), k(2.), 0.), (k(0.), k(0.2), 0.), ]).clone()]),
        ("box, one corner round, width", vec![LoopProgram::Chain(vec![P::At([at(k(0.)), at(k(0.))]), dir(1., 0.), P::Fillet(len(0.2)), dir(0., 1.), P::FarEndTo([at(m(2.)), at(k(1.))]), l2(k(0.), k(1.)), P::LineTo(G::Start)])]),
        ("box, width", vec![poly(&[(k(0.), k(0.)), (m(2.), k(0.)), (m(2.), k(1.)), (k(0.), k(1.))])]),
        ("round hole slides", vec![sq(0., 3.), circle([m(1.), k(1.5)], k(0.4))]),
        ("round hole moves and grows", vec![sq(0., 3.), circle([m(1.), m(1.5)], m(0.4))]),
        ("round hole grows", vec![sq(0., 3.), circle([k(1.), k(1.5)], m(0.4))]),
        ("square hole slides", vec![sq(0., 3.), poly(&[(m(1.), k(1.)), (m(2.), k(1.)), (m(2.), k(2.)), (m(1.), k(2.))])]),
        ("square hole, one side", vec![sq(0., 3.), poly(&[(k(1.), k(1.)), (m(2.), k(1.)), (m(2.), k(2.)), (k(1.), k(2.))])]),
        ("two square holes, one slides", vec![sq(0., 5.), poly(&[(k(1.), k(1.)), (k(2.), k(1.)), (k(2.), k(2.)), (k(1.), k(2.))]), poly(&[(m(3.), k(2.)), (m(4.), k(2.)), (m(4.), k(3.)), (m(3.), k(3.))])]),
        ("square hole, level with a notch", vec![poly(&[(k(0.), k(0.)), (k(5.), k(0.)), (k(5.), k(2.)), (k(4.), k(2.)), (k(4.), k(3.)), (k(0.), k(3.))]), poly(&[(m(1.), k(1.)), (m(2.), k(1.)), (m(2.), k(2.)), (m(1.), k(2.))])]),
        // Near misses: a member refuses.
        ("square hole in an L, its side level with the wall", vec![poly(&[(k(0.), k(0.)), (k(5.), k(0.)), (k(5.), k(2.)), (k(4.), k(2.)), (k(4.), k(3.)), (k(0.), k(3.))]), poly(&[(m(3.), k(1.)), (m(4.), k(1.)), (m(4.), k(1.5)), (m(3.), k(1.5))])]),
        ("two square holes, level sides", vec![sq(0., 5.), poly(&[(k(1.), k(1.)), (k(2.), k(1.)), (k(2.), k(2.)), (k(1.), k(2.))]), poly(&[(m(2.), k(3.)), (m(3.), k(3.)), (m(3.), k(4.)), (m(2.), k(4.))])]),
        ("round hole in an L, its top level with the shelf", vec![poly(&[(k(0.), k(0.)), (k(5.), k(0.)), (k(5.), k(2.)), (k(4.), k(2.)), (k(4.), k(3.)), (k(0.), k(3.))]), circle([k(1.), m(1.6)], k(0.4))]),
        ("two round holes, one slides", vec![sq(0., 5.), circle([k(1.), k(1.)], k(0.4)), circle([m(3.), k(1.)], k(0.4))]),
        ("slot, its end level with a wall of the plate", vec![poly(&[(k(-1.), k(-1.)), (k(5.), k(-1.)), (k(5.), k(2.)), (k(2.5), k(2.)), (k(2.5), k(3.)), (k(-1.), k(3.))]), stadium_at(m(0.), m(2.), k(0.), k(1.), k(2.))]),
        ("C, lips level at the nominal", vec![poly(&[(k(0.), k(0.)), (k(2.), k(0.)), (k(2.), k(1.)), (k(1.), k(1.)), (k(1.), k(1.5)), (m(2.), k(1.5)), (m(2.), k(2.)), (k(0.), k(2.))])]),
        // Two walls that share no corner touch at the box's low end (gap 0), and stand 2h apart at its high one.
        ("BAD slit closes", vec![poly(&[(k(0.), k(0.)), (k(3.), k(0.)), (k(3.), k(3.)), (m(1. + h), k(3.)), (m(1. + h), k(2.)), (k(2.), k(2.)), (k(2.), k(1.)), (k(1.), k(1.)), (k(1.), k(3.)), (k(0.), k(3.))])]),
        ("BAD hole reaches the side", vec![sq(0., 3.), poly(&[(m(h), k(1.)), (m(1.), k(1.)), (m(1.), k(2.)), (m(h), k(2.))])]),
        ("BAD wall reaches the far side", vec![poly(&[(k(0.), k(0.)), (k(2.), k(0.)), (k(2.), k(1.)), (m(h), k(1.)), (m(h), k(1.5)), (k(2.), k(1.5)), (k(2.), k(2.)), (k(0.), k(2.))])]),
        // The same, crossing: the low end of the box is past the touch.
        ("BAD slit crosses", vec![poly(&[(k(0.), k(0.)), (k(3.), k(0.)), (k(3.), k(3.)), (m(1. + h / 2.), k(3.)), (m(1. + h / 2.), k(2.)), (k(2.), k(2.)), (k(2.), k(1.)), (k(1.), k(1.)), (k(1.), k(3.)), (k(0.), k(3.))])]),
    ]
}
fn cut(s: String, n: usize) -> String { s.chars().take(n).collect::<String>().replace('\n', " ") }
fn build(loops: &[LoopProgram<Formula>], half: f64, extrude: bool, then: &str) -> (ProfileDoc, RecipeNodeId) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }),
    });
    let mut id = r.insert(Node::Profile(ProfileProgram { loops: loops.to_vec(), ids: Vec::new(), on: None }));
    if extrude { id = r.insert(Node::Extrude { profile: id.into(), distance: len(1.0), slide: editor_core::straight() }); }
    id = after(&mut r, id, then);
    (r.doc, id)
}
fn after(r: &mut Recorder, id: RecipeNodeId, then: &str) -> RecipeNodeId {
    match then {
        "cut" => {
            let p = r.insert(Node::Profile(ProfileProgram { loops: vec![poly(&[(k(-10.), k(-10.)), (k(10.), k(-10.)), (k(10.), k(10.)), (k(-10.), k(10.))])], ids: Vec::new(), on: None }));
            let slab = r.insert(Node::Extrude { profile: p.into(), distance: len(0.5), slide: editor_core::straight() });
            let slab = r.against(id, slab, &editor_core::Frame::translation([0.0, 0.0, 0.0]));
            r.insert(Node::Subtract { from: id.into(), tool: slab.into() })
        }
        "shell" => r.insert(Node::Shell { thickness: len(0.05), open: Operand::select(id, vec![]) }),
        _ => id,
    }
}
fn tell<T: geom_core::Decide + topo::AtRestPolicy + std::fmt::Debug>(ev: &Evaluation<T>, id: RecipeNodeId) -> String {
    let mut out = String::new();
    if let Some(e) = ev.node_error(id) { out = cut(format!("FAILS {:?}", e.kind), 260); }
    for (_, stand) in ev.stands() {
        let Ok(stand) = stand else { continue };
        let mut by: BTreeMap<String, usize> = BTreeMap::new();
        for x in stand.escalations().iter() {
            let s = format!("{x:?}");
            let q = s.split("predicate: Some(\"").nth(1).map_or(s.clone(), |r| r.split('"').next().unwrap().to_string());
            *by.entry(q).or_insert(0) += 1;
        }
        if !by.is_empty() { out += &format!(" OPEN {by:?}"); }
    }
    if out.is_empty() { "ok".into() } else { out }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let extrude = a.iter().any(|x| x == "extrude");
    let then: String = a.iter().find_map(|x| x.strip_prefix("then=").map(str::to_owned)).unwrap_or_default();
    let extrude = extrude || !then.is_empty();
    let only = a.iter().find_map(|x| x.strip_prefix("only=").map(str::to_owned));
    let halves: Vec<f64> = a.iter().filter_map(|x| x.parse().ok()).collect();
    for i in 0..cases(1.0).len() {
        if only.as_ref().is_some_and(|o| !cases(1.0)[i].0.contains(o.as_str())) { continue; }
        for &half in &halves {
            let (name, loops) = cases(half).swap_remove(i);
            let (doc, id) = build(&loops, half, extrude, &then);
            let v = doc.resolve_var(&VarName::from_static("s").into()).unwrap();
            let point = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|f| {
                let axes = BTreeMap::from([(v, BoxAxis::Varying { lo: f * half, hi: f * half })]);
                let _ = axes;
                let mut d = Recorder::new();
                d.push(DocEdit::DeclareVar { name: VarName::from_static("s"), def: VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: f * half, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: None }) });
                let mut i = d.insert(Node::Profile(ProfileProgram { loops: loops.clone(), ids: Vec::new(), on: None }));
                if extrude { i = d.insert(Node::Extrude { profile: i.into(), distance: len(1.0), slide: editor_core::straight() }); }
                let i = after(&mut d, i, &then);
                let ev = editor_core::test_support::evaluate::<f64>(&d.doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
                if ev.node_error(i).is_some() { "R" } else { "ok" }
            }).join(",");
            let axes = BTreeMap::from([(v, BoxAxis::Varying { lo: -half, hi: half })]);
            let opts = EvalOptions { param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))), ..EvalOptions::default() };
            let whole = fixture::in_session(|| {
                let b: Evaluation<geom_core::Sym<geom_core::Interval>> = editor_core::test_support::evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
                tell(&b, id)
            });
            let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
            let d = match drive(&doc, &analyzed, &DriveConfig { max_leaves: if then.is_empty() { 64 } else { 12 }, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness()) {
                Ok(v) => {
                    let mut by: BTreeMap<String, usize> = BTreeMap::new();
                    for l in v.refused().iter() {
                        let s = format!("{:?}", l.reason);
                        let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
                        let q = s.split("redicate: ").skip(1).map(|r| r.chars().take_while(|c| !matches!(c, ',' | '}')).collect::<String>()).next().unwrap_or_default();
                        *by.entry(format!("{head} {q}")).or_insert(0) += 1;
                    }
                    let r = v.receipt();
                    format!("{r:?} {by:?}").replace("Receipt ", "")
                }
                Err(e) => cut(format!("NO-DRIVE {e:?}"), 200),
            };
            println!("{name}\t{half:e}\tf64 {point}\tWHOLE {whole}\tDRIVE {d}");
        }
    }
}
