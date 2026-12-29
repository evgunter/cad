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

/// PROBE: the row's document.
#[test]
fn probe_the_rows_document() {
    let tau = core::f64::consts::TAU;
    let build = |half: f64| {
        let name = VarName::from_static("h");
        let doc = ProfileDoc::empty_derived("probe_the_rows_document", Tol::witness());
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
        let world = doc.output(datum, 0).unwrap();
        let world = Operand::Var(world);
        let spun = |by: f64| {
            Operand::Pose(Box::new(PoseDef::Spin {
                pose: RoleRead::plain(world.clone()),
                about: RoleRead::through(world.clone(), PoseRole::Y),
                by: ang(by),
            }))
        };
        let part = |doc: ProfileDoc, from: f64, by: f64, steps: Vec<ProgramStep<Formula>>| {
            let frame = if from == 0.0 {
                world.clone()
            } else {
                spun(from)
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
            insert(
                doc,
                Node::Revolve {
                    profile: profile.into(),
                    axis: line.into(),
                    angle: ang(by),
                },
            )
        };
        let line = |to: [Formula; 2]| ProgramStep::LineTo(ProgramTarget::Point(to));
        let rect = |x: f64, y0: f64, y1: f64| {
            vec![
                ProgramStep::Start(len2([0.0, y0])),
                line(len2([x, y0])),
                line(len2([x, y1])),
                line(len2([0.0, y1])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]
        };
        let body = |node| BodyRead::plain(Operand::output(node, 0));
        let (doc, rod) = part(doc, 0.0, tau, rect(1.0, -1.0, 4.2e-5));
        let (doc, c1) = part(doc, 0.0, 0.9, rect(3.0, 0.0, 2.0));
        let (doc, c2) = part(doc, 0.0, 0.3, rect(3.0, -0.2, 2.0));
        let from = 2.3 - tau;
        let (doc, c3) = part(doc, from, -from, rect(3.0, -0.2, 2.0));
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: body(rod),
                tool: editor_core::Bodies::spelled([c1, c2, c3].map(body).into()),
            },
        );
        let h = || Formula::named(name.clone(), Dimension::Length);
        let (doc, bell) = part(
            doc,
            0.0,
            0.7,
            vec![
                ProgramStep::Start(len2([0.0, 0.0])),
                line(len2([1.0, 0.0])),
                ProgramStep::ArcTo(ProgramArcData::Bulge {
                    target: ProgramTarget::Point(len2([1.5, 0.5])),
                    b: scl(-(core::f64::consts::PI / 8.0).tan()),
                }),
                line([len(1.5), h()]),
                line([len(0.0), h()]),
                ProgramStep::LineTo(ProgramTarget::Start),
            ],
        );
        insert(
            doc,
            Node::Union {
                members: editor_core::Bodies::spelled([cut, bell].map(body).into()),
            },
        )
        .0
    };
    for half in [1e-6] {
        let doc = build(half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let config = DriveConfig {
            max_leaves: 1,
            parallel: false,
            ..DriveConfig::default()
        };
        match drive(
            &doc,
            &analyzed,
            &config,
            &editor_core::Stop::default(),
            Tol::witness(),
        ) {
            Ok(v) => println!(
                "PROBE {half:e}: certified {} refused {:?}",
                v.certified().len(),
                v.refused()
                    .iter()
                    .map(|l| format!("{:?}", l.reason))
                    .collect::<Vec<_>>()
            ),
            Err(e) => println!("PROBE {half:e}: no drive {e:?}"),
        }
    }
}
