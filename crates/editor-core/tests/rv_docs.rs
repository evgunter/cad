//! Review probe (PR 11855): documents driven, `RV_MUT=99` reading as main does.
#![allow(warnings, clippy::all, clippy::pedantic)]
mod blocks;
mod corpus;
mod fixture;
mod wire;
use crate::fixture::{ang, insert, len, scl, step};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    BodyRead, Dimension, Distribution, DocEdit, DrawnOn, Formula, FreeVar, LoopProgram, Node,
    Operand, Pose2Def, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, SketchAxis, UnitSym, VarId, VarName,
};
use geom_core::Tol;

/// A corner: x, y (`None` the variable), and the bulge of the edge into it.
type At = (Option<f64>, Option<f64>, f64);

fn revolved(doc: ProfileDoc, frame: VarId, pts: &[At], angle: f64) -> (ProfileDoc, RecipeNodeId) {
    let v = |c: Option<f64>| c.map_or_else(|| Formula::named(VarName::from_static("l"), Dimension::Length), len);
    let mut steps = vec![ProgramStep::Start([v(pts[0].0), v(pts[0].1)])];
    for &(x, y, b) in &pts[1..] {
        let to = ProgramTarget::Point([v(x), v(y)]);
        steps.push(if b == 0.0 { ProgramStep::LineTo(to) } else { ProgramStep::ArcTo(ProgramArcData::Bulge { target: to, b: scl(b) }) });
    }
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    let (doc, profile) = insert(doc, Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps).into()],
        ids: Vec::new(),
        on: Some(DrawnOn { frame: Operand::Var(frame), faces: Vec::new() }),
    }));
    let line = Pose2Def::moved(SketchAxis::Y, [len(0.0), len(0.0)], Formula::zero(Dimension::Angle));
    insert(doc, Node::Revolve { profile: profile.into(), axis: line.into(), angle: ang(angle) })
}

fn document(parts: &[&[At]], angle: f64, l: f64, half: f64, turn: Option<([f64; 3], f64)>) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("rv", Tol::witness());
    let (doc, _) = step(doc, DocEdit::DeclareVar {
        name: VarName::from_static("l"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length, value: l,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    });
    let moves = turn.map_or_else(Vec::new, |(axis, by)| {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let at = editor_core::placement::rotate_then_translate(axis, by, [0.3, -0.2, 0.7], band).unwrap();
        editor_core::test_support::moves_at(&at)
    });
    let bundle = editor_core::Placed::of(&doc, Vec::new(), moves).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).unwrap();
    let mut doc = doc;
    let mut nodes = Vec::new();
    for p in parts { let (d, n) = revolved(doc, frame, p, angle); doc = d; nodes.push(n); }
    if nodes.len() > 1 {
        let members = editor_core::Bodies::spelled(nodes.into_iter().map(|n| BodyRead::plain(Operand::output(n, 0))).collect());
        doc = insert(doc, Node::Union { members }).0;
    }
    doc
}

#[test]
fn rv_docs() {
    let q = (core::f64::consts::PI / 8.0).tan();
    let s = Some;
    let (cone, ball, bullet, sink, drill, lemon, cut_lemon, rod, tip);
    cone = [(s(0.0), s(0.0), 0.0), (None, s(0.0), 0.0), (s(0.0), s(1.5), 0.0)];
    ball = [(s(0.0), s(0.0), 0.0), (s(1.0), s(0.0), 0.0), (s(0.0), s(1.0), q)];
    bullet = [(s(0.0), None, 0.0), (s(1.0), None, 0.0), (s(1.0), s(0.0), 0.0), (s(0.0), s(1.0), q)];
    sink = [(s(0.5), s(0.0), 0.0), (s(3.0), s(0.0), 0.0), (s(3.0), s(1.0), 0.0), (None, s(1.0), 0.0), (s(0.5), s(0.5), 0.0)];
    drill = [(s(0.0), s(-1.0), 0.0), (s(2.0), s(-1.0), 0.0), (s(2.0), s(2.0), 0.0), (s(1.0), s(2.0), 0.0), (s(1.0), None, 0.0), (s(0.0), s(0.3), 0.0)];
    lemon = [(s(0.0), s(-1.0), 0.0), (s(0.0), s(1.0), 0.3)];
    cut_lemon = [(s(0.0), s(0.0), 0.0), (s(0.7), s(0.0), 0.0), (s(0.0), None, 0.2)];
    rod = [(s(0.0), None, 0.0), (s(1.0), None, 0.0), (s(1.0), s(0.0), 0.0), (s(0.0), s(0.0), 0.0)];
    tip = [(s(0.0), s(0.0), 0.0), (s(1.0), s(0.0), 0.0), (s(0.0), s(1.5), 0.0)];
    let docs: Vec<(&str, Vec<&[At]>, f64)> = vec![
        ("cone", vec![&cone], 1.0), 
        ("countersink", vec![&sink], 1.0), ("drill", vec![&drill], 1.0),
        ("cut_lemon", vec![&cut_lemon], 1.0),
        ("cone on a rod", vec![&rod, &tip], -2.0), ("ball on a rod", vec![&rod, &ball], -2.0),
    ];
    let only = std::env::var("RV_DOC").ok();
    for (name, parts, l) in docs {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) { continue; }
        for angle in [core::f64::consts::TAU, 1.0] {
            if parts.len() > 1 && angle == 1.0 { continue; }
            for turn in [None, Some(([1.0, 2.0, 3.0], 1.1))] {
                
                for half in [1e-7, 1e-4] {
                    let half = if parts.len() > 1 { if half == 1e-7 { 1e-5 } else { continue } } else { half };
                    let start = std::time::Instant::now();
                    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let doc = document(&parts, angle, l, half, turn);
                        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
                        let config = DriveConfig { max_leaves: 48, parallel: true, ..DriveConfig::default() };
                        match drive(&doc, &analyzed, &config, &editor_core::Stop::default(), Tol::witness()) {
                            Ok(v) => format!("certified {} refused {} {}", v.certified().len(), v.refused().len(),
                                v.refused().first().map_or(String::new(), |r| format!("{:?}", r.reason).chars().take(260).collect())),
                            Err(e) => format!("no witness: {}", format!("{e:?}").chars().take(260).collect::<String>()),
                        }
                    }));
                    println!("DOC {name} angle {angle:.1} turned {} half {half:e}: {} [{:.1}s]", turn.is_some(), out.unwrap_or_else(|_| "PANIC".into()), start.elapsed().as_secs_f64());
                }
            }
        }
    }
}
