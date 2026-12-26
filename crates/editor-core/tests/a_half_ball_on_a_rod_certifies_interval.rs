//! **A half ball on a rod's cap, joined, certifies over a box of the rod's
//! length** (ERROR-DESIGN E6): the ball's face and the rod's wall end on one
//! rim, tangent there, and every question the union asks of them is answered
//! by the glue's record of it or decided, at every member of the box.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{ang, insert, len, len2, scl, step};
use core::f64::consts::{PI, TAU};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{
    BodyRead, Dimension, Distribution, DocEdit, DrawnOn, Formula, FreeVar, LoopProgram, Node,
    Operand, Pose2Def, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, SketchAxis, UnitSym, VarId, VarName,
};
use geom_core::Tol;

/// The profile `steps` draw on `frame`, turned by `turn` about its y axis.
fn turned(
    doc: ProfileDoc,
    frame: VarId,
    steps: Vec<ProgramStep<Formula>>,
    turn: f64,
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
            angle: ang(turn),
        },
    )
}

fn line(to: [Formula; 2]) -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Point(to))
}

fn arc(to: [f64; 2], bulge: f64) -> ProgramStep<Formula> {
    ProgramStep::ArcTo(ProgramArcData::Bulge {
        target: ProgramTarget::Point(len2(to)),
        b: scl(bulge),
    })
}

/// The rod of radius 1 up to `top`, whose far end is `y = −l`, `l` uniform
/// within `half` of 2, on the frame it is drawn on.
fn rod(half: f64, top: f64) -> (ProfileDoc, VarId, RecipeNodeId) {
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
    let far = || Formula::named(name.clone(), Dimension::Length);
    let steps = vec![
        ProgramStep::Start([len(0.0), far()]),
        line([len(1.0), far()]),
        line(len2([1.0, top])),
        line(len2([0.0, top])),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let (doc, rod) = turned(doc, frame, steps, TAU);
    (doc, frame, rod)
}

/// `a` and `b` joined.
fn joined(doc: ProfileDoc, bodies: [RecipeNodeId; 2]) -> ProfileDoc {
    let body = |node| BodyRead::plain(Operand::output(node, 0));
    let members = editor_core::Bodies::spelled(bodies.map(body).into());
    insert(doc, Node::Union { members }).0
}

/// The rod joined with the half ball on its cap.
fn rod_and_half_ball(half: f64) -> ProfileDoc {
    let (doc, frame, rod) = rod(half, 0.0);
    let steps = vec![
        ProgramStep::Start(len2([0.0, 0.0])),
        line(len2([1.0, 0.0])),
        arc([0.0, 1.0], (PI / 8.0).tan()),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let (doc, ball) = turned(doc, frame, steps, TAU);
    joined(doc, [rod, ball])
}

/// The rod cut to three heights round its turn, at the rim, `4.2e-5` past it and
/// well under it, joined with a part turn of a bell over the first and the last.
/// The straight edges that the cuts leave on the wall stand on one ruling with
/// corners of it, whose places the box holds to a rounding.
fn stepped_rod_and_bell(half: f64) -> ProfileDoc {
    let (mut doc, frame, mut stepped) = rod(half, 4.2e-5);
    for (y, turn) in [(0.0, TAU - 1.9), (-0.2, 0.35), (-0.2, -0.5)] {
        let steps = vec![
            ProgramStep::Start(len2([0.0, y])),
            line(len2([3.0, y])),
            line(len2([3.0, 2.0])),
            line(len2([0.0, 2.0])),
            ProgramStep::LineTo(ProgramTarget::Start),
        ];
        let (next, cut) = turned(doc, frame, steps, turn);
        let one = |node| BodyRead::plain(Operand::output(node, 0));
        let less = Node::Subtract {
            from: one(stepped),
            tool: editor_core::Bodies::spelled(vec![one(cut)]),
        };
        (doc, stepped) = insert(next, less);
    }
    let (sin, cos) = (PI / 3.0).sin_cos();
    let steps = vec![
        ProgramStep::Start(len2([0.0, 0.0])),
        line(len2([1.0, 0.0])),
        arc([1.5 - 0.5 * cos, 0.5 * sin], -(PI / 12.0).tan()),
        line(len2([0.0, 0.5 * sin])),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let (doc, bell) = turned(doc, frame, steps, 0.7);
    joined(doc, [stepped, bell])
}

/// `doc` driven over its box, in `max_leaves` leaves at most.
fn driven(doc: &ProfileDoc, max_leaves: usize) -> ParamBoxVerdict {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves,
        parallel: false,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    drive(doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds")
}

/// One leaf certifies the whole box, and none is refused, at a half-width whose
/// square is a tenth of ε (`1e-5` at the default): some readings are off by the
/// box's width squared, and past this width they split it. Red where one reading
/// of the union is left open, which refuses the leaf or splits it.
#[test]
fn a_half_ball_on_a_rod_certifies_in_one_leaf() {
    let doc = rod_and_half_ball((0.1 * Tol::witness().eps()).sqrt());
    let verdict = driven(&doc, 1);
    let refused = verdict.refused().first();
    assert!(refused.is_none(), "{refused:?}");
    assert_eq!(verdict.certified().len(), 1, "the whole box is one leaf");
}

/// **A rod with a step in its wall, under a bell, certifies in one leaf** within a
/// micrometre. A ring's side is read there up a ruling from one corner to another
/// over it, whose turn round the wall is a rounding either way over the box. Red
/// where that turn is read as an arc: its two ways round part the leaf.
#[test]
fn a_stepped_rod_and_a_bell_certify_in_one_leaf() {
    let verdict = driven(&stepped_rod_and_bell(1e-6), 1);
    let refused = verdict.refused().first();
    assert!(refused.is_none(), "{refused:?}");
    assert_eq!(verdict.certified().len(), 1, "the whole box is one leaf");
}
