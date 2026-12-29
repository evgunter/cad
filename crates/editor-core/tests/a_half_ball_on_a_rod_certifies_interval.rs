//! **A half ball on a rod's cap, joined, certifies over a box of the rod's
//! length** (ERROR-DESIGN E6): the ball's face and the rod's wall end on one
//! rim, tangent there, and every question the union asks of them is answered
//! by the glue's record of it or decided, at every member of the box.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{ang, insert, len, len2, scl, step};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::{
    BodyRead, Dimension, Distribution, DocEdit, DrawnOn, Formula, FreeVar, LoopProgram, Node,
    Operand, Pose2Def, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, SketchAxis, UnitSym, VarId, VarName,
};
use geom_core::Tol;

/// The profile `steps` draw on `frame`, turned a whole turn about its y axis.
fn turned(
    doc: ProfileDoc,
    frame: &Operand,
    steps: Vec<ProgramStep<Formula>>,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: frame.clone(),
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
/// of 2, joined with the half ball on its cap, both drawn on one frame: the
/// world's, or the world's turned about its z by `turn` radians.
fn joined(half: f64, turn: Option<f64>) -> ProfileDoc {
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
    let frame = Operand::Var(frame);
    let frame = &match turn {
        None => frame,
        Some(by) => Operand::Pose(Box::new(PoseDef::Spin {
            pose: RoleRead::plain(frame.clone()),
            about: RoleRead::through(frame, PoseRole::Z),
            by: ang(by),
        })),
    };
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
fn driven(half: f64, turn: Option<f64>, max_leaves: usize) -> ParamBoxVerdict {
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
fn certifies_in_one_leaf(turn: Option<f64>) {
    let verdict = driven((0.1 * Tol::witness().eps()).sqrt(), turn, 1);
    let refused = verdict.refused().first();
    assert!(refused.is_none(), "{refused:?}");
    assert_eq!(verdict.certified().len(), 1, "the whole box is one leaf");
}

#[test]
fn a_half_ball_on_a_rod_certifies_in_one_leaf() {
    certifies_in_one_leaf(None);
}

/// **So it does off the world's axes.** The rim and the meridian that ends on it
/// cross each other's planes alike, up to rounding: a member reads the one that
/// rounding names across the other, and a box, which tells no difference, the
/// first. In no frame may the record say which it was (the audit's F33).
#[test]
fn a_half_ball_on_a_turned_rod_certifies_in_one_leaf() {
    certifies_in_one_leaf(Some(0.4));
}

/// The solid that `steps` sweep about the world's y axis over the turn from
/// `from`, `by` round.
fn swept(
    doc: ProfileDoc,
    world: &Operand,
    (from, by): (f64, f64),
    steps: Vec<ProgramStep<Formula>>,
) -> (ProfileDoc, BodyRead<Formula>) {
    // Drawn on the world's own frame where there is no turn: one of zero leaves
    // another reading open
    // (`work/attempts/a-frame-turned-by-zero-leaves-an-edge-pairs-distance-open.md`).
    let frame = if from == 0.0 {
        world.clone()
    } else {
        Operand::Pose(Box::new(PoseDef::Spin {
            pose: RoleRead::plain(world.clone()),
            about: RoleRead::through(world.clone(), PoseRole::Y),
            by: ang(from),
        }))
    };
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame,
                faces: Vec::new(),
            }),
        }),
    );
    let still = [len(0.0), len(0.0)];
    let line = Pose2Def::moved(SketchAxis::Y, still, Formula::zero(Dimension::Angle));
    let (doc, solid) = insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis: line.into(),
            angle: ang(by),
        },
    );
    (doc, BodyRead::plain(Operand::output(solid, 0)))
}

/// A rod cut to three heights round its turn, a little past the rim (where the
/// bell falls off the wall by some two ε), at it and well under it, and a part turn of a bell on it whose top `h` is uniform
/// within `half` of 2.
fn bell_on_a_stepped_rod(half: f64) -> ProfileDoc {
    let tau = core::f64::consts::TAU;
    let name = VarName::from_static("h");
    let doc = ProfileDoc::empty_derived("a_bell_on_a_stepped_rod", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 2.0,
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
    let world = Operand::Var(doc.output(datum, 0).expect("a datum defines its frame"));
    let line = |to: [Formula; 2]| ProgramStep::LineTo(ProgramTarget::Point(to));
    let round = |r: f64, (low, high): (f64, f64)| {
        vec![
            ProgramStep::Start(len2([0.0, low])),
            line(len2([r, low])),
            line(len2([r, high])),
            line(len2([0.0, high])),
            ProgramStep::LineTo(ProgramTarget::Start),
        ]
    };
    let (mut doc, rod) = swept(
        doc,
        &world,
        (0.0, tau),
        round(1.0, (-1.0, 1.33 * Tol::witness().eps().sqrt())),
    );
    let mut cuts = Vec::new();
    for (from, by, low) in [
        (0.0, 0.9, 0.0),
        (0.0, 0.3, -0.2),
        (2.3 - tau, tau - 2.3, -0.2),
    ] {
        let (next, cut) = swept(doc, &world, (from, by), round(3.0, (low, 2.0)));
        doc = next;
        cuts.push(cut);
    }
    let tool = editor_core::Bodies::spelled(cuts);
    let (doc, rod) = insert(doc, Node::Subtract { from: rod, tool });
    let top = || Formula::named(name.clone(), Dimension::Length);
    let (doc, bell) = swept(
        doc,
        &world,
        (0.0, 0.7),
        vec![
            ProgramStep::Start(len2([0.0, 0.0])),
            line(len2([1.0, 0.0])),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([1.5, 0.5])),
                b: scl(-(core::f64::consts::PI / 8.0).tan()),
            }),
            line([len(1.5), top()]),
            line([len(0.0), top()]),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let rod = BodyRead::plain(Operand::output(rod, 0));
    let members = editor_core::Bodies::spelled(vec![rod, bell]);
    insert(doc, Node::Union { members }).0
}

/// `doc` built over the box of its `h` within `half`: every node builds, and
/// none leaves a reading of a cone (`topo::LinkRead`) open.
fn the_cones_leave_nothing(doc: &ProfileDoc, half: f64) {
    use editor_core::analysis::{BoxAxis, ParamBox};
    let h = VarName::from_static("h");
    let h = doc.resolve_var(&h.into()).expect("the bell's top");
    let axis = BoxAxis::Varying {
        lo: -half,
        hi: half,
    };
    let boxed = ParamBox::from_axes([(h, axis)].into_iter().collect());
    let options = editor_core::EvalOptions {
        param_box: Some(std::sync::Arc::new(boxed)),
        ..Default::default()
    };
    crate::fixture::in_session(|| {
        let cancel = editor_core::CancelToken::new();
        let tol = Tol::witness();
        let built: editor_core::Evaluation<geom_core::Sym<geom_core::Interval>> =
            editor_core::test_support::evaluate(doc, None, &cancel, &options, tol);
        for (node, stand) in built.stands() {
            let error = built.node_error(node).map(|e| e.kind.to_string());
            assert_eq!(error, None, "±{half:e}");
            let Ok(stand) = stand else { continue };
            for left in stand.escalations().iter() {
                let name = left.predicate().to_string();
                assert!(!name.contains("LinkRead"), "±{half:e}: {left:?}");
            }
        }
    });
}

/// **A bell on a stepped rod certifies whole over a box of its top**: at a
/// corner the two share, a flank is read against a cone one of whose references
/// is refused in band, and so is a ray of a wedge that the flank is out of by
/// its other ray. No member reads by either, and neither is left open. Red where
/// either is: the leaf is then refused for good, since no narrower box decides
/// them.
///
/// *Not yet* at the least ε: another reading is open there
/// (`work/attempts/a-frame-turned-by-zero-leaves-an-edge-pairs-distance-open.md`),
/// so what is asked is that the cones leave nothing.
fn a_bell_certifies(half: f64) {
    let read = move || {
        let doc = bell_on_a_stepped_rod(half);
        if Tol::witness().eps() < 1e-10 {
            return the_cones_leave_nothing(&doc, half);
        }
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let config = DriveConfig {
            max_leaves: 1,
            parallel: false,
            ..DriveConfig::default()
        };
        let stop = editor_core::Stop::default();
        let verdict = drive(&doc, &analyzed, &config, &stop, Tol::witness());
        let verdict = verdict.expect("the witness builds");
        let refused = verdict.refused().first();
        assert!(refused.is_none(), "±{half:e}: {refused:?}");
        assert_eq!(verdict.certified().len(), 1, "the whole box is one leaf");
    };
    // An unoptimised build's frames are deep.
    let thread = std::thread::Builder::new().stack_size(64 << 20);
    thread.spawn(read).unwrap().join().unwrap();
}

#[test]
fn a_bell_on_a_stepped_rod_certifies_in_one_leaf() {
    a_bell_certifies(1e-9);
}

#[test]
fn a_bell_on_a_stepped_rod_certifies_in_one_wide_leaf() {
    a_bell_certifies(1e-6);
}
