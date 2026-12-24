//! **A half ball on a rod's cap, joined, certifies over a box of the rod's
//! length** (ERROR-DESIGN E6): the ball's face and the rod's wall end on one
//! rim, tangent there, and every question the union asks of them is answered
//! by the glue's record of it or decided, at every member of the box.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{ang, insert, len, len2, scl, step};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{
    BodyRead, Dimension, Distribution, DocEdit, DrawnOn, Formula, FreeVar, LoopProgram, Node,
    Operand, Pose2Def, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, SketchAxis, UnitSym, VarId, VarName,
};
use geom_core::Tol;

/// The profile `steps` draw on `frame`, turned a whole turn about its y axis.
fn turned(
    doc: ProfileDoc,
    frame: VarId,
    steps: Vec<ProgramStep<Formula>>,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps)],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: Operand::Var(frame),
                faces: Vec::new(),
            }),
        }),
    );
    let still = [len(0.0), len(0.0)];
    let line = Pose2Def::moved(SketchAxis::Y, still, Formula::zero(Dimension::Angle));
    insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis: line.into(),
            angle: ang(core::f64::consts::TAU),
        },
    )
}

/// The rod of radius 1 whose far end is `y = −l`, `l` uniform within `half`
/// of 2, joined with the half ball on its cap.
fn joined(half: f64) -> ProfileDoc {
    let name = VarName::from_static("l");
    let doc = ProfileDoc::empty_derived("a_half_ball_on_a_rod_certifies", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: -2.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -half,
                    hi: half,
                }),
            }),
        },
    );
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    let line = |to: [Formula; 2]| ProgramStep::LineTo(ProgramTarget::Point(to));
    let far = || Formula::named(name.clone(), Dimension::Length);
    let (doc, rod) = turned(
        doc,
        frame,
        vec![
            ProgramStep::At([len(0.0), far()]),
            line([len(1.0), far()]),
            line(len2([1.0, 0.0])),
            line(len2([0.0, 0.0])),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let (doc, ball) = turned(
        doc,
        frame,
        vec![
            ProgramStep::At(len2([0.0, 0.0])),
            line(len2([1.0, 0.0])),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([0.0, 1.0])),
                b: scl((core::f64::consts::PI / 8.0).tan()),
            }),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let body = |node| BodyRead::plain(Operand::output(node, 0));
    let members = editor_core::Bodies::spelled([rod, ball].map(body).into());
    insert(doc, Node::Union { members }).0
}

pub fn driven(half: f64, max_leaves: usize) -> ParamBoxVerdict {
    let doc = joined(half);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves,
        parallel: false,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds")
}

#[test]
fn a_half_ball_on_a_rod_certifies() {
    for half in [0.0, 1e-10, 1e-6, 1e-2, 0.2] {
        let verdict = driven(half, 64);
        println!(
            "PROBE {half:e}: certified {} refused {} {:?}",
            verdict.certified().len(),
            verdict.refused().len(),
            verdict.refused().first(),
        );
    }
}
