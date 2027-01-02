//! H8 review probe: sketches with an ellipse arc driven over a box with the corner's
//! order on and off, and the guided replay over a box by itself, its record against the
//! `f64` run's at the nominal and at members.
#![allow(clippy::all, clippy::pedantic, missing_docs, unused)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::Distribution;
use editor_core::drive::{DriveConfig, SymbolicDials, drive};
use editor_core::test_support::{evaluate, len, scl};
use editor_core::{
    CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar, LoopEntry,
    LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId,
    UnitSym, VarDecl, VarName,
};
use geom_brep::curve_pair::plane::h8;
use geom_core::{ArcSweep, Decide, Interval, Sym, Tol};

type F = Formula;
fn s() -> F { Formula::named(VarName::from_static("s"), Dimension::Scalar) }
/// `a + b·s`.
fn l(a: f64, b: f64) -> F {
    if b == 0.0 { len(a) } else { Formula::add(len(a), Formula::mul(len(b), s()).unwrap()).unwrap() }
}
fn n(a: f64, b: f64) -> F {
    if b == 0.0 { scl(a) } else { Formula::add(scl(a), Formula::mul(scl(b), s()).unwrap()).unwrap() }
}
type P = ((f64, f64), (f64, f64));
fn pt(p: P) -> [F; 2] { [l(p.0.0, p.0.1), l(p.1.0, p.1.1)] }
const fn k(x: f64, y: f64) -> P { ((x, 0.0), (y, 0.0)) }
fn start(p: P) -> ProgramStep<F> { ProgramStep::Start(pt(p)) }
fn to(p: P) -> ProgramStep<F> { ProgramStep::LineTo(ProgramTarget::Point(pt(p))) }
fn close() -> ProgramStep<F> { ProgramStep::LineTo(ProgramTarget::Start) }
fn ell(c: P, along: (F, F), factor: F, ccw: bool, target: Option<P>) -> ProgramStep<F> {
    ProgramStep::EllipseTo {
        c: pt(c),
        along: [along.0, along.1],
        factor,
        winding: if ccw { ArcSweep::Ccw } else { ArcSweep::Cw },
        target: target.map_or(ProgramTarget::Start, |p| ProgramTarget::Point(pt(p))),
    }
}
fn ax() -> (F, F) { (scl(1.0), scl(0.0)) }

fn sketches() -> Vec<(&'static str, Vec<ProgramStep<F>>, f64)> {
    let zero = k(0.0, 0.0);
    let twin = |a: (f64, f64), b: (f64, f64)| {
        vec![start(k(2.0, 0.0)), ell(zero, ax(), n(a.0, a.1), true, Some(k(-2.0, 0.0))), ProgramStep::Tangent, ell(zero, ax(), n(b.0, b.1), true, None)]
    };
    vec![
        ("back to back, one height moves", twin((2.0, 0.0), (3.0, 1.0)), 0.0),
        ("one ellipse at the nominal alone", twin((2.0, 0.0), (2.0, 1.0)), 0.0),
        ("one ellipse just off the nominal", twin((2.0, 0.0), (2.0, 1.0)), 2e-4),
        ("one ellipse at every member", twin((2.0, 1.0), (2.0, 1.0)), 0.0),
        ("a lens, both bulging up", vec![start(k(2.0, 0.0)), ell(k(0.0, -1.0), ax(), n(2.0, 0.0), true, Some(k(-2.0, 0.0))), ell(k(0.0, -2.0), ax(), n(1.0, 1.0), false, None)], 0.0),
        ("a thin lens", vec![start(k(2.0, 0.0)), ell(k(0.0, -1.0), ax(), n(2.0, 0.0), true, Some(k(-2.0, 0.0))), ell(k(0.0, -1.05), ax(), n(1.9, 1.0), false, None)], 0.0),
        ("back to back at corners", vec![start(k(2.0, 0.0)), ell(k(0.0, -1.0), ax(), n(2.0, 0.0), true, Some(k(-2.0, 0.0))), ell(k(0.0, 1.0), ax(), n(1.5, 1.0), true, None)], 0.0),
        ("upright walls", vec![start(((-2.0, 0.0), (-1.0, 1.0))), to(((2.0, 0.0), (-1.0, 1.0))), to(k(2.0, 0.0)), ProgramStep::Tangent, ell(zero, ax(), n(2.0, 0.0), true, Some(k(-2.0, 0.0))), ProgramStep::Tangent, close()], 0.0),
        ("walls that lean a little", vec![start(((-2.0001, 0.0), (-1.0, 1.0))), to(((2.0001, 0.0), (-1.0, 1.0))), to(k(2.0, 0.0)), ell(zero, ax(), n(2.0, 0.3), true, Some(k(-2.0, 0.0))), close()], 0.0),
        ("walls that lean by the box", vec![start(((-2.5, 1.0), (-1.0, 0.0))), to(((2.5, 1.0), (-1.0, 0.0))), to(k(2.0, 0.0)), ell(zero, ax(), n(2.0, 0.0), true, Some(k(-2.0, 0.0))), close()], 0.0),
        ("a spike under a roof", vec![start(k(2.0, 0.0)), ell(zero, ax(), n(2.0, 0.0), true, Some(k(-2.0, 0.0))), to(((0.1, 1.0), (0.8, 0.0))), close()], 0.0),
        ("a spike that comes through", vec![start(k(2.0, 0.0)), ell(zero, ax(), n(2.0, 0.0), true, Some(k(-2.0, 0.0))), to(((0.0, 0.0), (0.999, 1.0))), close()], 0.0),
        ("a spike beside the corner", vec![start(k(2.0, 0.0)), ell(zero, ax(), n(2.0, 0.0), true, Some(k(-2.0, 0.0))), to(((-1.9, 1.0), (0.1, 0.0))), close()], 0.0),
        ("the axis turns", vec![start(k(2.0, 0.0)), ell(zero, (n(1.0, 0.0), n(0.3, 1.0)), scl(1.7), true, Some(k(-2.0, 0.0))), close()], 0.0),
        ("the place moves", vec![start(((2.0, 1.0), (0.0, 1.0))), ell(((0.0, 1.0), (0.0, 1.0)), ax(), scl(1.7), true, Some(((-2.0, 1.0), (0.0, 1.0)))), ell(((0.0, 1.0), (0.0, 1.0)), (scl(1.0), scl(0.0)), scl(0.6), true, None)], 0.0),
        ("a slender pair", twin((40.0, 1.0), (60.0, 0.0)), 0.0),
    ]
}

fn doc(steps: &[ProgramStep<F>], value: f64, half: f64) -> (ProfileDoc, RecipeNodeId) {
    let d = ProfileDoc::empty_derived("h8", Tol::witness());
    let d = d.apply(&DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Scalar, value, display_unit: UnitSym::canonical_for(Dimension::Scalar),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    }, Tol::witness()).unwrap().doc;
    let a = d.apply(&DocEdit::InsertNode { node: Box::new(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps.to_vec()).into()], ids: Vec::new(), on: None })), fresh: Vec::new() }, Tol::witness()).unwrap();
    (a.doc, a.record.minted.unwrap())
}

fn rows<T: Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, id: RecipeNodeId) -> Result<(Vec<String>, usize), String> {
    match ev.usable(id) {
        Ok(v) => Ok((v.verdicts.iter().map(|v| format!("{:?} {:?} {:?}", v.predicate, v.sign, v.role)).collect(), v.escalations.len())),
        Err(_) => Err(format!("{:?}", ev.node_error(id)).chars().take(900).collect()),
    }
}

#[test]
fn h8_drives() {
    let only = std::env::var("H8_ONLY").ok();
    let halves: Vec<f64> = std::env::var("H8_HALVES").unwrap_or("1e-7,1e-5,1e-3,0.1".into()).split(',').map(|x| x.parse().unwrap()).collect();
    let none = CancelToken::new();
    for (name, steps, value) in sketches() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) { continue; }
        let at = |v: f64| { let (d, id) = doc(&steps, v, 1.0); rows(&evaluate::<f64>(&d, None, &none, &EvalOptions::default(), Tol::witness()), id) };
        let nominal = at(value);
        if let Err(why) = &nominal { eprintln!("{name}: the nominal is refused: {why}"); continue; }
        for &half in &halves {
            let (d, id) = doc(&steps, value, half);
            let mut said = Vec::new();
            let orders: Vec<usize> = std::env::var("H8_ORDERS").unwrap_or("0,1".into()).split(',').map(|x| x.parse().unwrap()).collect();
            for order in orders {
                h8::set(order);
                h8::ASKED.store(0, std::sync::atomic::Ordering::Relaxed);
                h8::ANSWERED.store(0, std::sync::atomic::Ordering::Relaxed);
                let now = Instant::now();
                let verdict = drive(&d, &analyzed_box(&d, &AnalysisPolicy::default()),
                    &DriveConfig { max_leaves: 8, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness());
                let took = now.elapsed().as_secs_f64();
                let (asked, answered) = (h8::ASKED.load(std::sync::atomic::Ordering::Relaxed), h8::ANSWERED.load(std::sync::atomic::Ordering::Relaxed));
                let verdict = match verdict { Ok(v) => v, Err(e) => { eprintln!("{name} ±{half:e}: {e:?}"); continue; } };
                let r = verdict.receipt();
                let counts = (r.certified, r.refused, r.splits);
                // Members of the certified leaves, by f64.
                let mut wrong = Vec::new();
                for leaf in verdict.certified() {
                    for axis in leaf.box_.axes().values() {
                        let (lo, hi) = axis.span();
                        for i in 0..=8 {
                            let v = lo + (hi - lo) * f64::from(i) / 8.0;
                            let m = at(v);
                            if m != nominal { wrong.push((v, m.as_ref().err().cloned())); }
                        }
                    }
                }
                // The guided replay over the whole box by itself.
                let var = d.var_named("s").unwrap();
                let opts = EvalOptions { param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(var, BoxAxis::Varying { lo: -half, hi: half })])))), ..EvalOptions::default() };
                let dials = SymbolicDials::default();
                let (boxed, _) = geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
                    let ev = evaluate::<Sym<Interval>>(&d, None, &none, &opts, Tol::witness());
                    rows(&ev, id)
                });
                let replay = match (&boxed, &nominal) {
                    (Err(why), _) => format!("refused {why}"),
                    (Ok((b, open)), Ok((f, _))) => format!("{} rows, {} of f64's, {} open, {}", b.len(), f.len(), open, if b == f { "one record" } else { "ANOTHER RECORD" }),
                    _ => unreachable!(),
                };
                eprintln!("{name} ±{half:e} order {order}: certified/refused/splits {counts:?} in {took:.3} s; asked {asked}, answered {answered}; members that differ {wrong:?}; replay {replay}");
                said.push((counts, boxed));
            }
            if said.len() >= 2 && said[0] != said[1] { eprintln!("   THE TWO ORDERS DIFFER: {name} ±{half:e}"); }
        }
    }
    h8::set(0);
}
