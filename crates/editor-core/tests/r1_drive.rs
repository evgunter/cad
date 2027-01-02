//! Review probe (R1): sketches with ellipse corners driven over boxes, by `R1_MODE`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use editor_core::Distribution;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::test_support::{len, scl};
use editor_core::{
    CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram,
    ProgramStep, ProgramTarget, UnitSym, VarName,
};
use geom_core::{ArcSweep, Tol};
use std::time::Instant;

type C = (f64, f64);
/// A coordinate that moves with `s` at a whole rate of 0, 1 or 2.
fn at((base, rate): C) -> Formula {
    let s = || Formula::named(VarName::from_static("s"), Dimension::Length);
    let mut f = len(base);
    for _ in 0..rate as usize { f = Formula::add(f, s()).unwrap(); }
    f
}
fn sketch(l: &LoopProgram<Formula>, value: f64, half: f64) -> (ProfileDoc, editor_core::RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("r1-drive", Tol::witness());
    let doc = doc.apply(&DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length, value, display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    }, Tol::witness()).unwrap().doc;
    let a = doc.apply(&DocEdit::InsertNode { node: Box::new(Node::Profile(ProfileProgram { loops: vec![l.clone().into()], ids: Vec::new(), on: None })), fresh: Vec::new() }, Tol::witness()).unwrap();
    (a.doc, a.record.minted.unwrap())
}
fn to(x: C, y: C) -> ProgramStep<Formula> { ProgramStep::LineTo(ProgramTarget::Point([at(x), at(y)])) }
fn e(c: [C; 2], along: [f64; 2], factor: f64, ccw: bool, t: Option<[C; 2]>) -> ProgramStep<Formula> {
    ProgramStep::EllipseTo {
        c: [at(c[0]), at(c[1])], along: along.map(scl), factor: scl(factor),
        winding: if ccw { ArcSweep::Ccw } else { ArcSweep::Cw },
        target: t.map_or(ProgramTarget::Start, |[x, y]| ProgramTarget::Point([at(x), at(y)])),
    }
}
fn k(x: f64) -> C { (x, 0.0) }
fn s(x: f64) -> C { (x, 1.0) }

#[test]
fn r1_drive() {
    let start = |x: C, y: C| ProgramStep::Start([at(x), at(y)]);
    let x = [1.0, 0.0];
    let close = || ProgramStep::LineTo(ProgramTarget::Start);
    let sketches: Vec<(&str, LoopProgram<Formula>)> = vec![
        ("leaning walls, floor moves", LoopProgram::Chain(vec![start(k(-2.5), s(-1.0)), to(k(2.5), s(-1.0)), to(k(2.0), k(0.0)), e([k(0.0), k(0.0)], x, 2.0, true, Some([k(-2.0), k(0.0)])), close()])),
        ("two half ellipses, both ends move out", LoopProgram::Chain(vec![start(s(1.0), k(0.0)), e([k(0.0), k(0.0)], x, 2.0, true, Some([(-1.0, 0.0), k(0.0)])), e([k(0.0), k(0.0)], x, 1.3, true, None)])),
        ("two half ellipses, centre moves too", LoopProgram::Chain(vec![start((1.0, 2.0), k(0.0)), e([s(0.0), k(0.0)], x, 2.0, true, Some([k(-1.0), k(0.0)])), e([s(0.0), k(0.0)], x, 1.3, true, None)])),
        ("two half ellipses, side by side on one side", LoopProgram::Chain(vec![start((1.0, 2.0), k(0.0)), e([s(0.0), k(0.0)], x, 1.0 / 1.4, true, Some([k(-1.0), k(0.0)])), e([s(0.0), k(0.0)], x, 2.0, false, None)])),
        ("lens, both ends move out", LoopProgram::Chain(vec![start((1.0, 2.0), k(0.0)), e([s(0.0), k(-0.5)], x, 1.3, true, Some([k(-1.0), k(0.0)])), e([s(0.0), k(0.4)], x, 0.8, true, None)])),
        ("lens, one centre moves", LoopProgram::Chain(vec![start(k(1.0), k(0.0)), e([k(0.0), s(-0.5)], x, 1.3, true, Some([k(-1.0), k(0.0)])), e([k(0.0), k(0.4)], x, 0.8, true, None)])),
        ("lens on one side, one centre moves", LoopProgram::Chain(vec![start(k(1.0), k(0.0)), e([k(0.0), s(-0.5)], x, 1.3, true, Some([k(-1.0), k(0.0)])), e([k(0.0), k(-0.9)], x, 0.8, false, None)])),
        ("thin lens on one side, one centre moves", LoopProgram::Chain(vec![start(k(1.0), k(0.0)), e([k(0.0), s(-0.5)], x, 1.0, true, Some([k(-1.0), k(0.0)])), e([k(0.0), k(-0.62)], x, 1.0, false, None)])),
        ("one ellipse in two halves", LoopProgram::Chain(vec![start((1.0, 2.0), k(0.0)), e([s(0.0), k(0.0)], x, 2.0, true, Some([k(-1.0), k(0.0)])), e([s(0.0), k(0.0)], x, 2.0, true, None)])),
        ("an ellipse and its circle", LoopProgram::Chain(vec![start((1.0, 2.0), k(0.0)), e([s(0.0), k(0.0)], x, 1.0, true, Some([k(-1.0), k(0.0)])), e([s(0.0), k(0.0)], x, 2.0, true, None)])),
        ("a half ellipse on its chord", LoopProgram::Chain(vec![start((1.0, 2.0), k(0.0)), e([s(0.0), k(0.0)], x, 2.0, true, Some([k(-1.0), k(0.0)])), close()])),
        ("a spike under a roof", LoopProgram::Chain(vec![start(k(-2.0), k(0.0)), to(k(0.0), s(0.5)), to(k(2.0), k(0.0)), e([k(0.0), k(0.0)], x, 2.0, true, None)])),
        ("a spike under a roof, near", LoopProgram::Chain(vec![start(k(-2.0), k(0.0)), to(k(0.0), s(0.85)), to(k(2.0), k(0.0)), e([k(0.0), k(0.0)], x, 2.0, true, None)])),
        ("a tooth that stands on the roof", LoopProgram::Chain(vec![start(k(-2.0), k(0.0)), to(k(0.0), s(1.0)), to(k(2.0), k(0.0)), e([k(0.0), k(0.0)], x, 2.0, true, None)])),
        ("turned, a wall moves", LoopProgram::Chain(vec![start(k(-1.6), k(-1.2)), to(s(0.5), k(-3.0)), to(k(1.6), k(1.2)), e([k(0.0), k(0.0)], [0.8, 0.6], 2.0, true, None)])),
        ("turned wall, smooth joint", LoopProgram::Chain(vec![start(k(-2.0), s(-1.0)), to(k(2.0), s(-1.0)), to(k(2.0), k(0.0)), e([k(0.0), k(0.0)], x, 2.0, true, Some([k(-2.0), k(0.0)])), close()])),
    ];
    let leaves = std::env::var("R1_LEAVES").map_or(8, |s| s.parse().unwrap());
    for (name, l) in &sketches {
        if let Ok(only) = std::env::var("R1_ONLY") && !name.contains(&only) { continue }
        for half in [1e-6, 1e-3, 0.1] {
            let (doc, id) = sketch(l, 0.0, half);
            let from = Instant::now();
            let got = drive(&doc, &analyzed_box(&doc, &AnalysisPolicy::default()), &DriveConfig { max_leaves: leaves, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness());
            let took = from.elapsed().as_secs_f64();
            match got {
                Ok(v) => {
                    let mut bad = 0;
                    for leaf in v.certified() {
                        for axis in leaf.box_.axes().values() {
                            let (lo, hi) = axis.span();
                            for i in 0..=8 {
                                let at = lo + (hi - lo) * f64::from(i) / 8.0;
                                let (doc, id) = sketch(l, at, 1.0);
                                let ok = editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness()).node_error(id).is_none();
                                bad += usize::from(!ok);
                            }
                        }
                    }
                    let why: Vec<_> = v.refused().iter().take(1).map(|r| format!("{:?}", r.reason).chars().take(160).collect::<String>()).collect();
                    eprintln!("DRIVE {name} ±{half:e}: {:?}, {bad} members refused under a certified leaf, {why:?} | {took:.2} s", v.receipt());
                }
                Err(w) => eprintln!("DRIVE {name} ±{half:e}: nominal {}", format!("{w:?}").chars().take(1200).collect::<String>()),
            }
            let _ = id;
        }
    }
}
