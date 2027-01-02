//! Review probe (d8): one leaf of a drive over sketches with an ellipse arc, timed. Not for merge.
#![allow(warnings, clippy::all, clippy::pedantic)]
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::test_support::{len, scl};
use editor_core::*;
use geom_core::Tol;

fn at(base: f64, moves: bool) -> Formula {
    let s = Formula::named(VarName::from_static("s"), Dimension::Length);
    if moves { Formula::add(len(base), s).unwrap() } else { len(base) }
}
type C = (f64, bool);
fn p(x: C, y: C) -> [Formula; 2] { [at(x.0, x.1), at(y.0, y.1)] }
const fn k(x: f64) -> C { (x, false) }
const fn s(x: f64) -> C { (x, true) }
fn to(x: C, y: C) -> ProgramStep<Formula> { ProgramStep::LineTo(ProgramTarget::Point(p(x, y))) }
fn ell(c: [Formula; 2], f: f64, target: ProgramTarget<Formula>) -> ProgramStep<Formula> {
    ProgramStep::EllipseTo { c, along: [scl(1.0), scl(0.0)], factor: scl(f), winding: profile::ArcSweep::Ccw, target }
}

fn timed(name: &str, steps: Vec<ProgramStep<Formula>>) {
    let doc = ProfileDoc::empty_derived("d8", Tol::witness());
    let def = VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: Some(Distribution::Uniform { lo: -1e-3, hi: 1e-3 }) });
    let doc = doc.apply(&DocEdit::DeclareVar { name: VarName::from_static("s"), def }, Tol::witness()).unwrap().doc;
    let node = Node::Profile(ProfileProgram { loops: vec![LoopProgram::Chain(steps).into()], ids: Vec::new(), on: None });
    let doc = doc.apply(&DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, Tol::witness()).unwrap().doc;
    let t = std::time::Instant::now();
    let v = drive(&doc, &analyzed_box(&doc, &AnalysisPolicy::default()), &DriveConfig { max_leaves: 1, ..DriveConfig::default() }, &Stop::default(), Tol::witness()).expect("the nominal builds");
    eprintln!("{name}: certified {} refused {} in {:.2?} (main's search: {})", v.certified().len(), v.refused().len(), t.elapsed(), std::env::var_os("D8_OLD").is_some());
}

#[test]
fn d8_drives() {
    let point = |x, y| ProgramTarget::Point(p(x, y));
    timed("slanted walls, floor moves", vec![ProgramStep::Start(p(k(-1.5), s(-1.0))), to(k(1.5), s(-1.0)), to(k(2.0), k(0.0)), ell(p(k(0.0), k(0.0)), 2.0, point(k(-2.0), k(0.0))), ProgramStep::LineTo(ProgramTarget::Start)]);
    timed("slanted walls, height moves", vec![ProgramStep::Start(p(k(-1.5), k(-1.0))), to(k(1.5), k(-1.0)), to(k(2.0), s(0.0)), ell(p(k(0.0), s(0.0)), 2.0, point(k(-2.0), s(0.0))), ProgramStep::LineTo(ProgramTarget::Start)]);
    timed("spike under a roof", vec![ProgramStep::Start(p(k(-1.5), k(-1.0))), to(k(-0.3), k(-1.0)), to(s(0.0), s(0.3)), to(k(0.3), k(-1.0)), to(k(1.5), k(-1.0)), to(k(2.0), k(0.0)), ell(p(k(0.0), k(0.0)), 2.0, point(k(-2.0), k(0.0))), ProgramStep::LineTo(ProgramTarget::Start)]);
}
