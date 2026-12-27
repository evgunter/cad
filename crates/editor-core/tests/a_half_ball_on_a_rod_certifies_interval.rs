//! **A half ball on a rod's cap, joined, certifies over a box of the rod's
//! length** (ERROR-DESIGN E6): the ball's face and the rod's wall end on one
//! rim, tangent there, and every question the union asks of them is answered
//! by the glue's record of it or decided, at every member of the box.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{ang, band, insert, len, len2, scl, step};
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
            loops: vec![LoopProgram::Chain(steps).into()],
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
/// of 2, joined with the half ball on its cap, both turned about an axis by an
/// angle where `turn` names them.
fn joined(half: f64, turn: Option<([f64; 3], f64)>) -> ProfileDoc {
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
    let moves = turn.map_or(Vec::new(), |(axis, angle)| {
        let to = editor_core::rotate_then_translate(axis, angle, [0.0; 3], band());
        editor_core::test_support::moves_at(&to.expect("a turn"))
    });
    let bundle = editor_core::Placed::of(&doc, Vec::new(), moves).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    let line = |to: [Formula; 2]| ProgramStep::LineTo(ProgramTarget::Point(to));
    let far = || Formula::named(name.clone(), Dimension::Length);
    let (doc, rod) = turned(
        doc,
        frame,
        vec![
            ProgramStep::Start([len(0.0), far()]),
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
            ProgramStep::Start(len2([0.0, 0.0])),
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

/// `joined` driven over its box, in `max_leaves` leaves at most.
fn driven(half: f64, turn: Option<([f64; 3], f64)>, max_leaves: usize) -> ParamBoxVerdict {
    let doc = joined(half, turn);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves,
        parallel: false,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds")
}

/// One leaf certifies the whole box, and none is refused, at a half-width whose
/// square is a tenth of ε (`1e-5` at the default): some readings are off by the
/// box's width squared, and past this width they split it. Red where one reading
/// of the union is left open, which refuses the leaf or splits it.
#[test]
fn a_half_ball_on_a_rod_certifies_in_one_leaf() {
    let verdict = driven((0.1 * Tol::witness().eps()).sqrt(), None, 1);
    let refused = verdict.refused().first();
    assert!(refused.is_none(), "{refused:?}");
    assert_eq!(verdict.certified().len(), 1, "the whole box is one leaf");
}

/// **Turned off every coordinate axis it certifies in one leaf too.** The ball's
/// poles stand on the axis of its rim, and in this frame doubles put them a
/// rounding off it: the nominal reads the nearest point of the rim by the angle
/// of that rounding, and the box, which holds the axis, reads none. Red where
/// either reading of an edge that the pole is off is left on the record: the
/// leaf then parts from its nominal, and no split helps.
#[test]
fn a_half_ball_on_a_turned_rod_certifies_in_one_leaf() {
    let half = (0.1 * Tol::witness().eps()).sqrt();
    let verdict = driven(half, Some(([1.0, 2.0, 3.0], 1.1)), 1);
    let refused = verdict.refused().first();
    assert!(refused.is_none(), "{refused:?}");
    assert_eq!(verdict.certified().len(), 1, "the whole box is one leaf");
}
