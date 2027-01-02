//! Review probe: one leaf over a half ellipse on upright walls, its floor
//! moving, by the search that `P7` names.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unused)]
mod blocks;
mod corpus;
mod fixture;
mod wire;
use crate::fixture::{insert, len, scl, step};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{Dimension, Distribution, DocEdit, Formula, FreeVar, LoopEntry, LoopProgram, Node, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, UnitSym, VarDecl, VarName};
use geom_core::Tol;

fn document(half: f64, height: bool) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("p7", Tol::witness());
    let def = VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: Some(Distribution::Uniform { lo: -half, hi: half }) });
    let (doc, _) = step(doc, DocEdit::DeclareVar { name: VarName::from_static("s"), def });
    let s = || Formula::named(VarName::from_static("s"), Dimension::Length);
    let y = |v: f64, moves: bool| if moves { Formula::add(len(v), s()).unwrap() } else { len(v) };
    let outline = LoopProgram::Chain(vec![
        ProgramStep::Start([len(-1.0), y(-1.0, !height)]),
        ProgramStep::LineTo(ProgramTarget::Point([len(1.0), y(-1.0, !height)])),
        ProgramStep::LineTo(ProgramTarget::Point([len(1.0), y(0.0, height)])),
        ProgramStep::Tangent,
        ProgramStep::EllipseTo { c: [len(0.0), y(0.0, height)], along: [scl(1.0), scl(0.0)], factor: scl(1.0 / 0.6), winding: profile::ArcSweep::Ccw, target: ProgramTarget::Point([len(-1.0), y(0.0, height)]) },
        ProgramStep::Tangent,
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    insert(doc, Node::Profile(ProfileProgram { loops: vec![LoopEntry::Drawn(outline)], ids: Vec::new(), on: None })).0
}

#[test]
fn p7_half_ellipse() {
    for height in [false, true] {
        for half in [1e-6, 1e-3] {
            let doc = document(half, height);
            let config = DriveConfig { max_leaves: 1, ..DriveConfig::default() };
            let clock = std::time::Instant::now();
            let v = drive(&doc, &analyzed_box(&doc, &AnalysisPolicy::default()), &config, &editor_core::Stop::default(), Tol::witness()).expect("the nominal builds");
            println!("height {height} half {half:e}: certified {} refused {:?} in {:.2} s", v.receipt().certified, v.refused().first().map(|l| format!("{:.300}", format!("{:?}", l.reason))), clock.elapsed().as_secs_f64());
        }
    }
}
