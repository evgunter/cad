//! **LIB-SWITCH §4c/§4d: program slot addressing, and the doors that
//! read no value.**
//!
//! Profile nodes gained expression slots (behavior delta 3): the
//! `SlotId::Profile { loop_, step, arg }` address routes `SetParam`/
//! `SetExpression`/`Doc::expr_at` into the program. Neither a slot edit
//! nor `DefineVar` refuses for a value that breaks the program; it
//! surfaces as the node's typed evaluation error (V1 class 2, VQ9:
//! values bind once, at evaluation). Both doors pinned here.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::AuthoredNode;

use editor_core::test_support::evaluate;
use editor_core::{
    AssertionRelation, CancelToken, CapEnd, ContentPin, Dimension, DocEdit, DocRef, DocumentId,
    EditError, EvalOptions, ExprPath, Formula, FreeVar, InterfaceRecord, LoopProgram, Node,
    NodeErrorKind, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget,
    RecipeNodeId, RoleSeg, SlotId, StepArg, TubeWindow, ValuePayload, VarName,
};
use fixture::{ang, len, scl};
use geom_core::Tol;

// Every document below holds its profile as its first node:
// `doc.ids()[0]`.

fn circle_doc(r: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("switch_slots", Tol::witness());
    doc.apply(
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::circle(0.0, 0.0, r).unwrap().into()],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap()
    .doc
}

fn radius_slot() -> SlotId {
    SlotId::Profile {
        loop_: 0,
        step: 0,
        arg: StepArg::Radius,
    }
}

/// Delta 3, pinned: the formerly slot-free profile node enumerates its
/// program slots, in deterministic (loop, step, arg) order, dimensions
/// per V2's table, none structural.
#[test]
fn profile_nodes_enumerate_program_slots() {
    let doc = circle_doc(0.5);
    let Some(node) = doc.node(doc.ids()[0]) else {
        panic!("profile node");
    };
    let slots = node.own_slots();
    assert_eq!(
        slots,
        vec![
            SlotId::Profile {
                loop_: 0,
                step: 0,
                arg: StepArg::CenterX
            },
            SlotId::Profile {
                loop_: 0,
                step: 0,
                arg: StepArg::CenterY
            },
            radius_slot(),
        ]
    );
    for s in slots {
        assert!(
            !s.is_structural(),
            "a circle's arguments are none structural (§4c); a block's index alone is"
        );
        assert!(node.expr(s).is_some(), "slots() is expr()'s domain");
    }
    assert_eq!(radius_slot().dimension(), Some(Dimension::Length));
}

/// The continuous-edit path: `SetParam` on a program slot re-evaluates
/// to NEW geometry (the whole point of the switch).
#[test]
fn set_param_on_a_program_slot_moves_geometry() {
    let doc = circle_doc(0.5);
    let grown = doc
        .apply(
            &DocEdit::SetParam {
                node: doc.ids()[0],
                slot: radius_slot(),
                value: len(0.75).into(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("a legal radius edit applies");
    assert!(
        !grown.record.structural,
        "a program slot edit is continuous"
    );
    let ev = evaluate::<f64>(
        &grown.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let Some(v) = ev.value(doc.ids()[0]) else {
        panic!("profile evaluates");
    };
    let ValuePayload::Profile(pv) = &v.payload else {
        panic!("profile payload");
    };
    let x = pv.validated.loops()[0].vertices()[0].x;
    assert_eq!(
        x.to_bits(),
        0.75_f64.to_bits(),
        "canonical vertex 0 is the circle's authored start, the +x pole, at the new radius"
    );
}

/// `SetExpression` descends INTO a program expression with the same
/// u8 sub-paths node slots use, and `Doc::expr_at` reads them back.
#[test]
fn set_expression_and_expr_at_route_into_programs() {
    let doc = circle_doc(0.5);
    // Replace the radius with (0.5 + 0.25), then re-point its LEFT
    // literal via a sub-path edit.
    let sum = Formula::add(len(0.5), len(0.25)).unwrap();
    let doc = doc
        .apply(
            &DocEdit::SetParam {
                node: doc.ids()[0],
                slot: radius_slot(),
                value: sum.into(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let path = ExprPath {
        node: doc.ids()[0],
        slot: radius_slot(),
        path: vec![0],
    };
    assert_eq!(
        doc.expr_at(&path).as_ref().and_then(Formula::literal_value),
        Some(0.5),
        "expr_at descends into the program slot"
    );
    let doc = doc
        .apply(
            &DocEdit::SetExpression {
                path: path.clone(),
                expr: len(0.375),
            },
            Tol::witness(),
        )
        .expect("sub-path edit applies")
        .doc;
    assert_eq!(
        doc.expr_at(&path).as_ref().and_then(Formula::literal_value),
        Some(0.375)
    );
}

/// The value a constant formula evaluates to: a written quantity's, or
/// a bare number's.
fn value_of(formula: &Formula) -> Option<f64> {
    editor_core::eval::<f64>(formula, &editor_core::VarEnv::default()).ok()
}

/// Dimension discipline at the door: a program slot refuses an
/// expression of the wrong dimension exactly as node slots do.
#[test]
fn program_slots_refuse_wrong_dimensions() {
    let doc = circle_doc(0.5);
    match doc.apply(
        &DocEdit::SetParam {
            node: doc.ids()[0],
            slot: radius_slot(),
            value: ang(0.5).into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    ) {
        Err(
            e @ EditError::SlotDimensionMismatch {
                expected: editor_core::SlotKind::Is(editor_core::VarKind::Length),
                found: Dimension::Angle,
                ..
            },
        ) => {
            let said = e.to_string();
            assert!(
                said.contains("write it from length literals and parameters declared length"),
                "the recourse names the dimension as a bare noun, not with its article: {said}"
            );
        }
        other => panic!("wrong dimension must refuse, got {other:?}"),
    }
}

/// **A slot edit that breaks the program at the current values is
/// admitted, and evaluation refuses it typed** — WHICH geometry refusal
/// fired read off the typed class, not the rendered sentence, so
/// rewording a `Display` arm cannot move this assertion.
#[test]
fn program_breaking_slot_edit_refuses_at_evaluation() {
    let doc = circle_doc(0.5);
    let node = doc.ids()[0];
    let broken = doc
        .apply(
            &DocEdit::SetParam {
                node,
                slot: radius_slot(),
                value: len(0.0).into(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("the slot door reads no value")
        .doc;
    let ev = evaluate::<f64>(
        &broken,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    match crate::fixture::own_failure(&ev, node) {
        Some(e) => match &e.kind {
            NodeErrorKind::ProfileReplay {
                loop_: 0,
                member: _,
                error:
                    error @ profile::ReplayError {
                        kind: profile::ReplayErrorKind::Path(path),
                        ..
                    },
            } if error.step() == 0 => {
                assert_eq!(path.kind(), profile::PathErrorKind::NonpositiveCircleRadius)
            }
            other => panic!("r = 0 refuses at the circle's own step, got {other:?}"),
        },
        None => panic!("r = 0 refuses at evaluation, got {:?}", ev.stand(node)),
    }
}

/// **`DefineVar` never refuses for downstream profile breakage** — the
/// broken binding surfaces as the NODE's typed evaluation error naming
/// (loop, step): V1 class 2, refusing programs exist at rest.
#[test]
fn define_var_never_refuses_for_downstream_profiles() {
    let doc = ProfileDoc::empty_derived("switch_slots", Tol::witness())
        .apply(
            &DocEdit::DeclareVar {
                name: VarName::from_static("r"),
                def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.5)),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let doc = doc
        .apply(
            &DocEdit::InsertNode {
                node: Box::new(Node::Profile(ProfileProgram {
                    loops: vec![
                        LoopProgram::Circle {
                            centre: [len(0.0), len(0.0)],
                            radius: Formula::named(VarName::from_static("r"), Dimension::Length),
                        }
                        .into(),
                    ],
                    ids: Vec::new(),
                    on: None,
                })),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    // The breaking param edit APPLIES (never refused here)…
    let broken = doc
        .apply(
            &DocEdit::DefineVar {
                var: VarName::from_static("r").into(),
                def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.0)),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .expect("DefineVar never refuses for downstream profile breakage")
        .doc;
    // …and the refusal surfaces at evaluation, typed, naming the loop.
    let ev = evaluate::<f64>(
        &broken,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    match crate::fixture::own_failure(&ev, doc.ids()[0]) {
        Some(e) => match &e.kind {
            NodeErrorKind::ProfileReplay {
                loop_: 0, error, ..
            } => {
                assert_eq!(error.step(), 0, "the circle step names itself");
            }
            other => panic!("expected ProfileReplay, got {other:?}"),
        },
        None => panic!(
            "the broken binding must fail the node, got {:?}",
            ev.stand(doc.ids()[0])
        ),
    }
}

/// The payload trait's check is also the door for hand-built
/// payloads carried by InsertNode: dimension faults refuse before the
/// program ever enters the document (the check_node_slots walk).
#[test]
fn insert_node_checks_program_dimensions() {
    // The frame goes in first. The insert door checks that a node's
    // INPUTS resolve before it walks the slot dimensions, so a profile
    // naming a plane the document does not have is turned away as an
    // unresolved input — which is not the refusal this row is about.
    let doc = ProfileDoc::empty_derived("switch_slots", Tol::witness());
    let bad = ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: [len(0.0), len(0.0)],
                // An Angle where the Radius role demands Length.
                radius: ang(0.5),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    };
    match doc.apply(
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(bad)),
            fresh: Vec::new(),
        },
        Tol::witness(),
    ) {
        Err(EditError::SlotDimensionMismatch {
            expected: editor_core::SlotKind::Is(editor_core::VarKind::Length),
            found: Dimension::Angle,
            ..
        }) => {}
        other => panic!("a wrong-dimension role must refuse at insert, got {other:?}"),
    }
}

/// **The arrival spec's `Sweep`/`ArcLen`/`Bulge` argument has a role of
/// its own** — `SweepVal2`, `ArcLenVal2`, `Bulge2`.
///
/// A fused step carries two specs, and `spec_roles` enumerates the
/// arrival's roles as the spec₂ twins. With a twin for every mode, a
/// hand-built `ArcFilletArc` whose two specs share a mode addresses
/// each spec's argument exactly once; the second clause here is the
/// bijection the census walks, read at one step.
///
/// **Where the reach ends**, and it is the lattice's answer rather than
/// addressing's: `profile`'s `family::ArrivalSpec` is implemented for
/// `Center`, `Via` and `Radius` alone, so replay refuses one of these
/// three modes in second position. A document holds the shape, and
/// evaluation refuses it at the step. The payload's `expr`/`expr_mut`,
/// the half of the route `SetParam`, `SetExpression` and `Doc::expr_at`
/// share, is what the clauses below exercise.
#[test]
fn the_arrival_specs_sweep_arclen_and_bulge_arguments_are_their_own_slots() {
    let sweep = |a: f64| ProgramArcData::Sweep {
        r: len(1.5),
        side: profile::ArcSide::Left,
        angle: ang(a),
    };
    let arclen = |l: f64| ProgramArcData::ArcLen {
        r: len(2.5),
        side: profile::ArcSide::Right,
        len: len(l),
    };
    let bulge = |b: f64| ProgramArcData::Bulge {
        target: ProgramTarget::Point([len(2.0), len(1.0)]),
        b: scl(b),
    };

    // (incoming spec, arrival spec, incoming role, arrival role, the
    // arrival argument's authored value, a replacement for it).
    type Arc = ProgramArcData<Formula>;
    let rows: Vec<(Arc, Arc, StepArg, StepArg, f64, Formula)> = vec![
        (
            sweep(0.25),
            sweep(0.6),
            StepArg::SweepVal,
            StepArg::SweepVal2,
            0.6,
            ang(0.7),
        ),
        (
            arclen(0.3),
            arclen(0.7),
            StepArg::ArcLenVal,
            StepArg::ArcLenVal2,
            0.7,
            len(0.8),
        ),
        (
            bulge(0.2),
            bulge(0.45),
            StepArg::Bulge,
            StepArg::Bulge2,
            0.45,
            scl(0.55),
        ),
    ];

    let doc = ProfileDoc::empty_derived("switch_slots", Tol::witness());

    for (spec, spec2, incoming, arrival, authored, replacement) in rows {
        let fused = SlotId::Profile {
            loop_: 0,
            step: 1,
            arg: arrival,
        };
        let mut program: ProfileNode = Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::Start([len(0.0), len(0.0)]),
                    ProgramStep::ArcFilletArc {
                        spec,
                        radius: len(0.5),
                        spec2,
                    },
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        });

        // Both roles are enumerated, once each.
        let slots = program.own_slots();
        for arg in [incoming, arrival] {
            let hits = slots
                .iter()
                .filter(|s| matches!(s, SlotId::Profile { step: 1, arg: a, .. } if *a == arg))
                .count();
            assert_eq!(
                hits, 1,
                "{arg:?} is enumerated {hits} times at the fused step"
            );
        }

        // …and the arrival role addresses the ARRIVAL spec's argument,
        // which is the whole of issue #829.
        assert_eq!(
            program.expr(fused).and_then(value_of),
            Some(authored),
            "{arrival:?} addresses the arrival spec's argument"
        );
        assert_eq!(fused.dimension(), Some(replacement.dim()));

        // The write half — the path `SetParam` takes once a node is in
        // hand — reaches the arrival argument and leaves the incoming
        // one alone.
        let incoming_before = program
            .expr(SlotId::Profile {
                loop_: 0,
                step: 1,
                arg: incoming,
            })
            .and_then(value_of);
        *program
            .expr_mut(fused)
            .expect("the arrival role is writable") = replacement.clone();
        assert_eq!(
            program.expr(fused).and_then(value_of),
            value_of(&replacement)
        );
        assert_eq!(
            program
                .expr(SlotId::Profile {
                    loop_: 0,
                    step: 1,
                    arg: incoming,
                })
                .and_then(value_of),
            incoming_before,
            "writing the arrival argument moved the incoming one"
        );

        // A document holds the shape, and evaluation refuses it at the
        // arriving step.
        let (held, id) = crate::fixture::insert(doc.clone(), program);
        let ev = crate::corpus::eval::<f64>(&held);
        let kind = crate::fixture::own_failure(&ev, id).map(|e| &e.kind);
        assert!(
            matches!(
                kind,
                Some(editor_core::NodeErrorKind::ProfileReplay { loop_: 0, error, .. })
                    if error.raised_at() == 1
                        && matches!(
                            error.kind,
                            profile::ReplayErrorKind::Transition {
                                verb: Some(profile::Verb::ArcFilletArc),
                                ..
                            }
                        )
            ),
            "{arrival:?}: the refusal names the arriving transition, got {kind:?}"
        );
    }
}

test_utils::f6_variants! {
    /// **Every node kind**, welded to `Node` by the match the macro
    /// writes: a variant added to the vocabulary leaves it
    /// non-exhaustive, and the row below reds until the new kind has a
    /// value in `one_of_every_node_shape`.
    const NODE_KIND: ProfileNode = [
        Profile,
        Path,
        Extrude,
        Revolve,
        Tube,
        HollowTube,
        Loft,
        Sweep,
        Fillet,
        Chamfer,
        Shell,
        Draft,
        Split,
        Mirror,
        Subtract,
        Union,
        Assemble,
        Intersect,
        Place,
        Datum,
        World,
        Space,
        InstantiatePart,
        Measure,
        Assertion,
    ];
}

type ProfileNode = AuthoredNode;

fn nid(n: u64) -> RecipeNodeId {
    RecipeNodeId::new(0, n)
}

/// A constraint holding `mate` under the id minted at `n`.
fn constraint(n: u64, mate: editor_core::Mate<Formula>) -> editor_core::Constraint<Formula> {
    editor_core::Constraint {
        id: editor_core::ConstraintId(editor_core::MintId::new(0, n)),
        kind: editor_core::ConstraintKind::Mate(mate),
    }
}

/// A constraint holding `value` under the id minted at `n`.
fn value(n: u64, value: editor_core::Value<Formula>) -> editor_core::Constraint<Formula> {
    editor_core::Constraint {
        id: editor_core::ConstraintId(editor_core::MintId::new(0, n)),
        kind: editor_core::ConstraintKind::Value(value),
    }
}

/// A `Spin(Z)` value turning by `turn` of a turn.
fn spin_z(n: u64, turn: f64) -> editor_core::Constraint<Formula> {
    value(
        n,
        editor_core::Value {
            coord: editor_core::Coord::Spin(Some(editor_core::TargetAxis::Z)),
            by: ang(turn),
        },
    )
}

/// A spin about the target's own direction turning by `turn` of a turn.
fn spin_mated(n: u64, turn: f64) -> editor_core::Constraint<Formula> {
    value(
        n,
        editor_core::Value {
            coord: editor_core::Coord::SPIN,
            by: ang(turn),
        },
    )
}

/// The leg step `step` draws.
fn drawn_leg(step: u64) -> editor_core::DrawnPiece {
    editor_core::DrawnPiece {
        step: editor_core::StepId::new(0, step),
        role: profile::PieceRole::Leg,
        member: Vec::new(),
    }
}

/// A `Slide(Z)` value sliding by `by`.
fn slide_z(n: u64, by: f64) -> editor_core::Constraint<Formula> {
    value(
        n,
        editor_core::Value {
            coord: editor_core::Coord::slide(editor_core::TargetAxis::Z),
            by: len(by),
        },
    )
}

/// One value per node SHAPE — every kind of the roster above, and
/// every payload shape that answers a different slot list: a tube
/// window open and closed, placements of values, of a mate and of one
/// member of a family.
pub(crate) fn one_of_every_node_shape() -> Vec<ProfileNode> {
    let mut nodes: Vec<ProfileNode> = Vec::new();
    let window = || TubeWindow::Arc {
        t0: ang(0.0),
        t1: ang(1.0),
    };
    let line = || {
        editor_core::Pose2Def::moved(
            editor_core::SketchAxis::X,
            [
                Formula::zero(Dimension::Length),
                Formula::zero(Dimension::Length),
            ],
            Formula::zero(Dimension::Angle),
        )
        .into()
    };
    let screw = |stance, extent| Node::Sweep {
        section: nid(1).into(),
        motion: editor_core::SweepMotion::Screw {
            stance,
            climb: len(-0.5),
            extent,
        },
    };
    let turns =
        || editor_core::ScrewExtent::Turns(Formula::scalar(1.5).expect("a finite number of turns"));
    nodes.extend([
        Node::Profile(fixture::desc(vec![fixture::square(0.0, 0.0, 0.5)])),
        editor_core::test_support::straight_path(1.0),
        Node::Extrude {
            profile: nid(1).into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
        Node::Revolve {
            profile: nid(1).into(),
            axis: line(),
            angle: ang(1.0),
        },
        Node::Tube {
            major_radius: len(1.0),
            window: TubeWindow::Full,
            minor_radius: len(0.5),
        },
        Node::Tube {
            major_radius: len(1.0),
            window: window(),
            minor_radius: len(0.5),
        },
        Node::HollowTube {
            major_radius: len(1.0),
            window: window(),
            minor_radius: len(0.5),
            wall: len(0.1),
        },
        Node::Loft {
            first: nid(1).into(),
            then: vec![editor_core::LoftSection {
                id: None,
                profile: nid(2).into(),
                station: vec![editor_core::StationMove::Slide {
                    along: editor_core::Axis3::Z,
                    by: len(1.0),
                }],
            }],
            points: Default::default(),
            matching: editor_core::LoftMatch::InOrder,
            v_degree: Formula::count(1),
            first_id: None,
        },
        Node::Loft {
            first: nid(1).into(),
            then: vec![editor_core::LoftSection {
                id: None,
                profile: nid(2).into(),
                station: vec![editor_core::StationMove::Slide {
                    along: editor_core::Axis3::Z,
                    by: len(1.0),
                }],
            }],
            points: Default::default(),
            matching: editor_core::LoftMatch::Struts(vec![editor_core::LoftStrut {
                ends: vec![
                    editor_core::LoftStrutEnd::Vertex {
                        piece: drawn_leg(1),
                    },
                    editor_core::LoftStrutEnd::Along {
                        piece: drawn_leg(2),
                        fraction: editor_core::test_support::scl(0.25),
                    },
                ],
                id: None,
            }]),
            v_degree: Formula::count(1),
            first_id: None,
        },
        Node::Loft {
            first: nid(1).into(),
            then: vec![],
            points: editor_core::LoftPoints {
                start: Some(editor_core::LoftPoint {
                    station: vec![
                        editor_core::StationMove::Spin {
                            about: editor_core::Axis3::X,
                            by: ang(0.25),
                        },
                        editor_core::StationMove::Slide {
                            along: editor_core::Axis3::Z,
                            by: len(-1.0),
                        },
                    ],
                }),
                end: Some(editor_core::LoftPoint {
                    station: vec![editor_core::StationMove::Slide {
                        along: editor_core::Axis3::Z,
                        by: len(1.0),
                    }],
                }),
            },
            matching: editor_core::LoftMatch::InOrder,
            v_degree: Formula::count(2),
            first_id: None,
        },
        Node::Sweep {
            section: nid(1).into(),
            motion: editor_core::SweepMotion::Path {
                path: nid(2).into(),
                heading: ang(0.25),
            },
        },
        screw(editor_core::ScrewStance::Beside { axis: line() }, turns()),
        screw(editor_core::ScrewStance::Around { axis: line() }, turns()),
        screw(
            editor_core::ScrewStance::Around { axis: line() },
            editor_core::ScrewExtent::Length(len(4.0)),
        ),
        screw(
            editor_core::ScrewStance::Across {
                at: [len(2.0), len(3.0)],
            },
            turns(),
        ),
        Node::Fillet {
            radius: len(0.1),
            selection: editor_core::Operand::select(nid(1), Vec::new()),
        },
        Node::Chamfer {
            distance: len(0.1),
            selection: editor_core::Operand::select(nid(1), Vec::new()),
        },
        Node::shell(nid(1), len(0.1), None),
        Node::shell(
            nid(1),
            len(0.1),
            fixture::flat(vec![fixture::fname(
                nid(1),
                editor_core::RoleSeg::Cap(editor_core::CapEnd::End),
            )]),
        ),
        Node::Draft {
            walls: editor_core::Operand::select(nid(1), Vec::new()),
            neutral: nid(2).into(),
            pull: nid(3).into(),
            angle: ang(0.1),
        },
        Node::Split {
            target: nid(1).into(),
            tool: nid(2).into(),
        },
        Node::Mirror {
            body: nid(1).into(),
            plane: nid(2).into(),
        },
        Node::Subtract {
            from: nid(1).into(),
            tool: nid(2).into(),
        },
        Node::Union {
            members: editor_core::Bodies::spelled(vec![nid(1).into(), nid(2).into()]),
        },
        Node::Intersect {
            members: editor_core::Bodies::spelled(vec![nid(1).into(), nid(2).into()]),
        },
        Node::Assemble {
            members: editor_core::Bodies::spelled(vec![nid(1).into(), nid(2).into()]),
        },
        // The identity bundle: no constraint, so no slot.
        Node::Place {
            source: nid(1).into(),
            target: editor_core::Operand::Var(editor_core::VarId::WORLD),
            constraints: Vec::new(),
        },
        // A bundle of values on the world's axes: a slide slot and a
        // spin slot, each under its own constraint's id.
        Node::Place {
            source: nid(1).into(),
            target: editor_core::Operand::Var(editor_core::VarId::WORLD),
            constraints: vec![slide_z(1, 2.0), spin_z(2, 0.25)],
        },
        // A datum on the world's axes: a slide slot under its id.
        Node::Datum {
            target: editor_core::Operand::Var(editor_core::VarId::WORLD),
            constraints: vec![slide_z(1, 2.0)],
        },
        // The world: no slot at all.
        Node::World,
        // A new space: no slot either.
        Node::Space,
    ]);
    nodes.extend([
        // A copy of one member of a family, `xs[0]`: its index is a
        // structural slot of the read's seat.
        Node::Place {
            source: editor_core::BodyRead::indexed(nid(1), vec![Formula::count(0)]),
            target: editor_core::Operand::Var(editor_core::VarId::WORLD),
            constraints: Vec::new(),
        },
        Node::InstantiatePart {
            doc_ref: DocRef {
                id: DocumentId::derive("switch-slots-census"),
                pin: ContentPin::of_bytes(b"switch-slots-census"),
            },
            interface: InterfaceRecord {
                crossings: Vec::new(),
            },
            target: editor_core::Operand::Var(editor_core::VarId::WORLD),
            constraints: vec![slide_z(1, 1.0)],
        },
        // A placement whose bundle is a mate onto a face and values
        // charted on its target: each constraint's slots carry its own
        // id.
        Node::Place {
            source: nid(2).into(),
            target: editor_core::Operand::Var(editor_core::VarId::WORLD),
            constraints: vec![
                constraint(
                    2,
                    fixture::same(
                        fixture::axis(fixture::head(fixture::fname(
                            nid(2),
                            RoleSeg::Cap(CapEnd::End),
                        ))),
                        fixture::axis(fixture::head(fixture::fname(
                            nid(1),
                            RoleSeg::Cap(CapEnd::Start),
                        ))),
                    ),
                ),
                spin_mated(3, 0.5),
                slide_z(4, 0.5),
            ],
        },
        Node::Measure {
            primitive: editor_core::MeasurePrimitive::Distance {
                a: fixture::cap_ref(nid(1), editor_core::CapEnd::Start).into(),
                b: fixture::cap_ref(nid(1), editor_core::CapEnd::End).into(),
            },
        },
        Node::Assertion(editor_core::Claim::Value {
            value: len(1.0),
            bound: len(1.0),
            relation: AssertionRelation::AtLeast,
        }),
    ]);
    nodes
}

/// **`slots()` is `expr()`'s domain, for every node kind, it lists no
/// slot twice, and each slot reads an expression of its own dimension**:
/// the one its address fixes, or, at a value claim's bound, the one of
/// the value it bounds. A slot listed twice is two rows that `expr`
/// answers from the first of.
///
/// `profile_nodes_enumerate_program_slots` pins the same thing for one
/// kind. This row is the whole vocabulary, welded by `NODE_KIND` so a
/// node kind added tomorrow cannot join it unpinned.
#[test]
fn every_node_kinds_slots_are_all_readable() {
    let nodes = one_of_every_node_shape();
    for node in &nodes {
        let slots = node.own_slots();
        let distinct: std::collections::BTreeSet<SlotId> = slots.iter().copied().collect();
        assert_eq!(
            distinct.len(),
            slots.len(),
            "{node:?} lists a slot twice: {slots:?}"
        );
        for slot in slots {
            let Some(expr) = node.expr(slot) else {
                panic!(
                    "{node:?} names the slot {} and `expr` does not answer for it",
                    slot.label(profile::ReadAs::Loops)
                )
            };
            // A bound's address fixes none: its claim does (E10).
            let expected = match (slot, node) {
                (
                    SlotId::Bound,
                    editor_core::Node::Assertion(editor_core::Claim::Value { value, .. }),
                ) => Some(value.dim()),
                _ => slot.dimension(),
            };
            assert_eq!(
                Some(expr.dim()),
                expected,
                "{node:?}'s {} carries another dimension than its address or its claim fixes",
                slot.label(profile::ReadAs::Loops)
            );
        }
    }

    let walked: Vec<String> = nodes
        .iter()
        .map(test_utils::f6::variant_identifier)
        .collect();
    let covered: Vec<&str> = walked.iter().map(String::as_str).collect();
    if let Some(report) = test_utils::census::set_difference(
        NODE_KIND.identifiers(),
        &covered,
        "the node roster and the shapes this row walks disagree",
        "walked here and absent from the roster — add it, spelled as `Debug` renders it",
        "in the roster and walked by no value — give it one in `one_of_every_node_shape`",
    ) {
        panic!("{report}");
    }
}

/// **`expr_mut` reaches the field `expr` reads, for every slot of every
/// node shape.** The edit door writes through `expr_mut` and every
/// reader reads through `expr`, so a slot the two resolve to different
/// fields is an edit that lands where no reader looks.
///
/// Each slot takes a sentinel through `expr_mut` on a fresh copy of its
/// node; the copy must read the sentinel back at that slot through
/// `expr` and read every other slot unchanged. Across the union of
/// every shape's slots, `expr_mut` answers exactly where `expr` does.
/// The shapes are `one_of_every_node_shape`'s, which
/// `every_node_kinds_slots_are_all_readable` welds to the roster.
#[test]
fn every_node_kinds_expr_mut_writes_the_field_expr_reads() {
    let nodes = one_of_every_node_shape();
    let sentinel = scl(-271.828);
    let every_slot: std::collections::BTreeSet<SlotId> =
        nodes.iter().flat_map(ProfileNode::own_slots).collect();
    for node in &nodes {
        let slots = node.own_slots();
        for &slot in &slots {
            let mut written = node.clone();
            let Some(target) = written.expr_mut(slot) else {
                panic!(
                    "{node:?} names the slot {} and `expr_mut` does not answer for it",
                    slot.label(profile::ReadAs::Loops)
                )
            };
            *target = sentinel.clone();
            assert_eq!(
                written.expr(slot),
                Some(&sentinel),
                "{node:?}: a write to {} through `expr_mut` is not what `expr` reads there",
                slot.label(profile::ReadAs::Loops)
            );
            for &other in slots.iter().filter(|&&other| other != slot) {
                assert_eq!(
                    written.expr(other),
                    node.expr(other),
                    "{node:?}: a write to {} through `expr_mut` moved {}",
                    slot.label(profile::ReadAs::Loops),
                    other.label(profile::ReadAs::Loops)
                );
            }
        }
        let mut probe = node.clone();
        for &slot in &every_slot {
            assert_eq!(
                probe.expr_mut(slot).is_some(),
                node.expr(slot).is_some(),
                "{node:?}: `expr_mut` and `expr` disagree on whether {} is carried",
                slot.label(profile::ReadAs::Loops)
            );
        }
    }
}

/// **The mint's preimage is pinned for every node shape**: the id each
/// shape draws from an empty document's mint. `mint.rs`'s pin freezes
/// one profile's bytes; a node shape whose serde form moves — a field
/// renamed, reordered or re-typed, a variant renamed, display units
/// reaching the bytes — re-mints every id a replayed edit mints, and
/// goes red here on the shape that moved. The shapes are
/// `one_of_every_node_shape`'s, which
/// `every_node_kinds_slots_are_all_readable` welds to the roster.
#[test]
fn every_node_shapes_mint_is_pinned() {
    use std::fmt::Write as _;
    let mut text = String::new();
    for node in one_of_every_node_shape() {
        let id = editor_core::test_support::first_node_id(&node, Tol::witness());
        let kind = test_utils::f6::variant_identifier(&node);
        writeln!(text, "{kind} {}", id.0).unwrap();
    }
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/mint_node_ids.txt");
    if std::env::var_os("PNCAD_BLESS").is_some() {
        std::fs::write(&path, &text).expect("the golden writes");
        return;
    }
    assert_eq!(
        text,
        include_str!("golden/mint_node_ids.txt"),
        "a node shape's mint preimage moved, and with it every id a replayed edit mints. \
         Read the diff and say in the PR body which shape moved and why (regenerate: \
         PNCAD_BLESS=1 cargo test -p editor-core --test all every_node_shapes_mint_is_pinned)"
    );
}

/// **Every node shape's slot table, pinned: its slots in order, and the
/// field each one addresses.** The golden is
/// `tests/golden/slot_tables.txt`: per shape, the node's `Debug` with
/// slot `#i`'s expression written in the field it lands in, then the
/// slots in `slots()` order.
///
/// Slot order is observable (the first faulting slot is the one
/// `Node::slot_dimension_fault` and the load re-check report, and the
/// property panel lists `slots()` in order), and so is the field a slot
/// addresses. The censuses above cannot see either kind of move when it
/// keeps every slot readable at its own dimension: two rows of one
/// dimension trading fields, or two rows trading places. Each slot is
/// written a distinct tag through `expr_mut` and read back through
/// `expr`, so the render names the field by what landed in it, whatever
/// the two fields held before.
#[test]
fn every_node_shapes_slot_table_is_pinned() {
    use std::fmt::Write as _;
    let mut text = String::new();
    for node in one_of_every_node_shape() {
        let node = editor_core::test_support::stored_reading(
            &mut editor_core::test_support::scratch(geom_core::Tol::witness()),
            &node,
            |id, _| editor_core::VarId(id.0),
        );
        let slots = node.own_slots();
        let tags: Vec<editor_core::VarId> = (0..slots.len())
            .map(|i| editor_core::VarId::new(0, 1000 + i as u64))
            .collect();
        let mut tagged = node.clone();
        for (&slot, tag) in slots.iter().zip(&tags) {
            *tagged
                .expr_mut(slot)
                .expect("a listed slot answers `expr_mut`") = *tag;
        }
        // The operands join the table: each read written a tag of its
        // own, named `@j` in the field it lands in.
        let operands: Vec<editor_core::OperandSlot> = node
            .operand_rows()
            .into_iter()
            .map(|(slot, _)| slot)
            .collect();
        let reads: Vec<editor_core::VarId> = (0..operands.len())
            .map(|j| editor_core::VarId::new(0, 2000 + j as u64))
            .collect();
        tag_operands(&mut tagged, &reads);
        let mut fields = format!("{tagged:?}");
        for (j, read) in reads.iter().enumerate() {
            let rendered = format!("{read:?}");
            assert_eq!(
                fields.matches(&rendered).count(),
                1,
                "{node:?}: the tag written through operand {j} is not in exactly one field"
            );
            fields = fields.replace(&rendered, &format!("@{j}"));
        }
        for (i, (&slot, tag)) in slots.iter().zip(&tags).enumerate() {
            assert_eq!(
                tagged.expr(slot),
                Some(tag),
                "{node:?}: {} does not read back the tag written through it",
                slot.label(profile::ReadAs::Loops)
            );
            let rendered = format!("{tag:?}");
            assert_eq!(
                fields.matches(&rendered).count(),
                1,
                "{node:?}: the tag written through {} is not in exactly one field",
                slot.label(profile::ReadAs::Loops)
            );
            fields = fields.replace(&rendered, &format!("#{i}"));
        }
        writeln!(text, "{fields}").unwrap();
        for (i, slot) in slots.iter().enumerate() {
            writeln!(text, "  #{i} {slot:?}").unwrap();
        }
        for (j, slot) in operands.iter().enumerate() {
            writeln!(text, "  @{j} Operand({slot:?})").unwrap();
        }
    }
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/slot_tables.txt");
    if std::env::var_os("PNCAD_BLESS").is_some() {
        std::fs::write(&path, &text).expect("the golden writes");
        return;
    }
    assert_eq!(
        text,
        include_str!("golden/slot_tables.txt"),
        "a node shape's slot order or slot-to-field mapping moved. Read the diff: slot order \
         is what fault reports and the property panel read, and a PR body says which move was \
         meant (regenerate: PNCAD_BLESS=1 cargo test -p editor-core --test all \
         every_node_shapes_slot_table_is_pinned)"
    );
}

/// Writes `reads` into `node`'s operands, in field order — the order
/// [`editor_core::Node::operand_rows`] lists them — through the one
/// door a row outside the crate has to them, a re-lowering.
fn tag_operands(
    node: &mut editor_core::Node<editor_core::ProfileProgram>,
    reads: &[editor_core::VarId],
) {
    let mut next = reads.iter().copied();
    let retagged = node.try_map_slots(
        |p, f, r| p.try_map_slots(&mut |e| f(e), r),
        &mut |e: &editor_core::VarId| Ok::<_, core::convert::Infallible>(*e),
        &mut |_, _| Ok(next.next().expect("one tag per operand")),
    );
    let Ok(retagged) = retagged;
    *node = retagged;
}
