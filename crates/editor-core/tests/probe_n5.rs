//! probe
#![allow(clippy::unwrap_used, clippy::panic)]
use crate::fixture::{insert, len, len2, scl, step, xform};
use core::f64::consts::PI;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::*;
use geom_core::Tol;

#[test]
fn probe_n5() {
    let turn: usize = std::env::var("TURN").map_or(7, |t| t.parse().unwrap());
    for half in [7.304586919617096e-6] {
        for swap in [false, true] {
            let name = VarName::from_static("h");
            let doc = ProfileDoc::empty_derived("probe_n5", Tol::witness());
            let (doc, _) = step(doc, DocEdit::DeclareVar { name: name.clone(), def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length, value: 2.0, display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform { lo: -half, hi: half }) }) });
            let bundle = Placed::of(&doc, Vec::new(), Vec::new()).bundle();
            let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
            let frame = doc.output(datum, 0).unwrap();
            let line = |to: [f64; 2]| ProgramStep::LineTo(ProgramTarget::Point(len2(to)));
            let prism = |doc, steps, h: Formula| {
                let (doc, profile) = insert(doc, Node::Profile(ProfileProgram { loops: vec![LoopProgram::Chain(steps).into()], ids: Vec::new(), on: Some(DrawnOn { frame: Operand::Var(frame), faces: Vec::new() }) }));
                insert(doc, Node::Extrude { profile: profile.into(), distance: h, slide: straight() })
            };
            let (doc, disc) = prism(doc, vec![ProgramStep::Start(len2([0.0, 0.0])), line([1.0, 0.0]),
                ProgramStep::ArcTo(ProgramArcData::Bulge { target: ProgramTarget::Point(len2([0.0, 1.0])), b: scl((PI / 8.0).tan()) }),
                ProgramStep::LineTo(ProgramTarget::Start)], Formula::named(name.clone(), Dimension::Length));
            let (doc, block) = prism(doc, vec![ProgramStep::Start(len2([0.0, 0.0])), line([1.0, 0.0]), line([1.0, 2.0]), line([0.0, 2.0]), ProgramStep::LineTo(ProgramTarget::Start)], len(1.0));
            let axis = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]][turn / 4];
            let (doc, block) = xform(doc, block, [0.0, -0.5, 0.5], axis, PI / 2.0 * (turn % 4) as f64);
            let body = |node| BodyRead::plain(Operand::output(node, 0));
            let pair = if swap { [block, disc] } else { [disc, block] };
            let doc = insert(doc, Node::Union { members: Bodies::spelled(pair.map(body).into()) }).0;
            let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
            let config = DriveConfig { max_leaves: 1, parallel: false, ..DriveConfig::default() };
            match drive(&doc, &analyzed, &config, &Stop::default(), Tol::witness()) {
                Ok(v) => { eprintln!("N5 half {half:e} swap {swap}: certified {} refused {}", v.certified().len(), v.refused().len());
                    for r in v.refused().iter().take(1) { eprintln!("   {:.900}", format!("{:?}", r.reason)); } }
                Err(e) => eprintln!("N5 half {half:e} swap {swap}: no witness {:.500}", format!("{e:?}")),
            }
        }
    }
}
