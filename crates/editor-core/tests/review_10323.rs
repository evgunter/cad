//! **Review rows for PR 10323**, a revolve's axis as a line of its
//! profile: the line of every straight piece against the outline it
//! draws, what becomes of a line through edits, a split and a file, and
//! who reads a moved axis's numbers.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::fixture::{self, ang, insert, len, len2, scl, step};
use editor_core::{
    AuthoredNode, Dimension, DocEdit, DrawnOn, DrawnPiece, EditError, EvalOptions, Evaluation,
    Formula, FreeVar, LineMove, LoopEntry, LoopProgram, Maintenance, Node, NodeErrorKind, Operand,
    OperandSlot, PieceRole, Pose2Def, Pose2Fault, ProfileDoc, ProfileProgram, ProgramArcData,
    ProgramStep, ProgramTarget, RecipeNodeId, SketchAxis, SlotId, SlotValue, StepId, VarDecl,
    VarId, VarName, load, save,
};
use geom_core::Tol;

type Step = ProgramStep<Formula>;
type Loop = LoopProgram<Formula>;
type Entry = LoopEntry<Formula>;

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("review-10323", Tol::witness())
}

fn drawn(loops: Vec<Entry>, frame: Option<VarId>) -> AuthoredNode {
    Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: frame.map(|frame| DrawnOn {
            frame: Operand::Var(frame),
            faces: Vec::new(),
        }),
    })
}

fn to(p: [f64; 2]) -> Step {
    ProgramStep::LineTo(ProgramTarget::Point(len2(p).into()))
}

fn bulge(target: ProgramTarget<Formula>, b: f64) -> Step {
    ProgramStep::ArcTo(ProgramArcData::Bulge { target, b: scl(b) })
}

fn revolve(profile: RecipeNodeId, line: Pose2Def<Formula>, angle: f64) -> AuthoredNode {
    Node::Revolve {
        profile: profile.into(),
        axis: line.into(),
        angle: ang(angle),
    }
}

const TURN: f64 = core::f64::consts::TAU;

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

fn why(ev: &Evaluation<f64>, node: RecipeNodeId) -> Option<String> {
    ev.usable(node).err().map(|standing| {
        fixture::own_failure(ev, node)
            .map_or_else(|| format!("{standing:?}"), |e| format!("{:?}", e.kind))
    })
}

fn ids(doc: &ProfileDoc, profile: RecipeNodeId, l: usize) -> Vec<StepId> {
    match doc.node(profile) {
        Some(Node::Profile(p)) => p.ids[l].clone(),
        other => panic!("a profile: {other:?}"),
    }
}

fn leg(doc: &ProfileDoc, profile: RecipeNodeId, l: usize, at: usize) -> DrawnPiece {
    DrawnPiece {
        step: ids(doc, profile, l)[at],
        role: PieceRole::Leg,
        member: Vec::new(),
    }
}

fn profile_value(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
) -> &editor_core::eval::ProfileValue<f64> {
    match &ev
        .usable(node)
        .unwrap_or_else(|_| panic!("{:?}", why(ev, node)))
        .payload
    {
        editor_core::ValuePayload::Profile(p) => p,
        _ => panic!("a profile"),
    }
}

/// Every loop the lattice has a straight piece in, each named.
fn outlines() -> Vec<(&'static str, Vec<Loop>)> {
    let chain = |steps| vec![LoopProgram::Chain(steps)];
    let start = || ProgramTarget::Start;
    vec![
        (
            "rectangle",
            vec![LoopProgram::rectangle(3.0, 0.5, 1.1, 0.7).unwrap()],
        ),
        (
            "rectangle with a clockwise chain hole",
            vec![
                LoopProgram::rectangle(3.0, 0.5, 2.1, 2.7).unwrap(),
                LoopProgram::Chain(vec![
                    ProgramStep::Start(len2([2.8, 0.3]).into()),
                    to([2.8, 0.9]),
                    to([3.3, 0.7]),
                    ProgramStep::LineTo(start()),
                ]),
            ],
        ),
        (
            "clockwise triangle",
            chain(vec![
                ProgramStep::Start(len2([0.1, 0.2]).into()),
                to([0.3, 1.1]),
                to([1.4, 0.4]),
                ProgramStep::LineTo(start()),
            ]),
        ),
        (
            "every corner filleted, the seam's last",
            chain(vec![
                ProgramStep::Start(len2([0.5, 0.0]).into()),
                to([1.0, 0.0]),
                ProgramStep::LineTo(ProgramTarget::Point(len2([1.1, 1.0]).into())),
                ProgramStep::LineTo(ProgramTarget::Point(len2([0.1, 1.2]).into())),
                ProgramStep::Toward {
                    dx: scl(-0.05),
                    dy: scl(-1.0),
                },
                ProgramStep::Fillet(len(0.2)),
                ProgramStep::CloseTo,
            ]),
        ),
        (
            "rays and fillets",
            chain(vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                ProgramStep::Toward {
                    dx: scl(1.0),
                    dy: scl(0.1),
                },
                ProgramStep::Fillet(len(0.2)),
                ProgramStep::Toward {
                    dx: scl(0.1),
                    dy: scl(1.0),
                },
                ProgramStep::FarEndTo(len2([1.3, 1.0]).into()),
                to([0.1, 1.2]),
                ProgramStep::LineTo(start()),
            ]),
        ),
        (
            "a tangent arc and its run out",
            chain(vec![
                ProgramStep::Start(len2([0.0, 0.0]).into()),
                to([1.0, 0.0]),
                ProgramStep::Tangent,
                ProgramStep::ArcTo(ProgramArcData::End {
                    target: ProgramTarget::Point(len2([1.0, 0.5]).into()),
                }),
                ProgramStep::Tangent,
                ProgramStep::Line(len(1.0)),
                ProgramStep::LineTo(start()),
            ]),
        ),
    ]
}

/// **The line along every straight piece is the segment the outline
/// draws for it**: from its start in the way it was drawn, to the bit,
/// with its end on the line; and exactly the arcs have none, as the edit
/// door says it.
#[test]
fn the_line_of_each_piece_is_the_segment_drawn() {
    for (name, loops) in outlines() {
        let applied = editor_core::apply(
            &empty(),
            &DocEdit::InsertNode {
                node: Box::new(drawn(loops.into_iter().map(Entry::from).collect(), None)),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        let (doc, profile) = (applied.doc, applied.record.minted.unwrap());
        let ev = eval(&doc);
        assert_eq!(why(&ev, profile), None, "{name}");
        let value = profile_value(&ev, profile);
        let mut straight = 0;
        for (l, lp) in value.validated.loops().enumerate() {
            let n = lp.vertices().len();
            for k in 0..n {
                let piece = value.pieces.edge(l, k).unwrap().drawn().unwrap();
                let (a, b) = (lp.vertices()[k], lp.vertices()[(k + 1) % n]);
                let (from, end) = if value.pieces.reversed[l] {
                    (b, a)
                } else {
                    (a, b)
                };
                let line = value.line_along(&piece);
                let is_line = lp.is_straight_at(k);
                assert_eq!(
                    line.is_some(),
                    is_line,
                    "{name}: loop {l} piece {k} {piece:?}"
                );
                let about = DocEdit::InsertNode {
                    node: Box::new(revolve(profile, Pose2Def::along(piece.clone()), 1.0)),
                    fresh: Vec::new(),
                };
                match editor_core::apply(&doc, &about, Tol::witness()) {
                    Ok(_) => assert!(is_line, "{name}: loop {l} piece {k} taken"),
                    Err(EditError::AxisLine {
                        fault: Pose2Fault::Arc { .. },
                        ..
                    }) => {
                        assert!(!is_line, "{name}: loop {l} piece {k} refused as an arc");
                    }
                    Err(other) => panic!("{name}: {other}"),
                }
                let Some((at, ray)) = line else { continue };
                straight += 1;
                assert_eq!(
                    [at.x.to_bits(), at.y.to_bits()],
                    [from.x.to_bits(), from.y.to_bits()],
                    "{name}: loop {l} piece {k} starts at {at:?}, drawn from {from:?}"
                );
                let (d, r) = (end - from, ray.get());
                assert!(
                    (d.x * r.y - d.y * r.x).abs() < 1e-14 && d.x * r.x + d.y * r.y > 0.0,
                    "{name}: loop {l} piece {k} runs {r:?}, drawn {d:?}"
                );
            }
        }
        assert!(straight > 0, "{name}");
    }
}

/// Whether segment `k` is straight.
trait Straight {
    fn is_straight_at(&self, k: usize) -> bool;
}
impl Straight for profile::ValidatedLoop<f64> {
    fn is_straight_at(&self, k: usize) -> bool {
        matches!(
            self.segments()[k].kind,
            profile::validate::SegmentKind::Line { .. }
        )
    }
}

/// The half discs, each with its straight side's piece: loops and
/// (loop, step, role).
fn half_discs() -> Vec<(&'static str, Loop, usize, PieceRole)> {
    let start = || ProgramTarget::Start;
    let (a, b) = ([0.1, 0.2], [0.4, 0.6]);
    vec![
        (
            "side first",
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2(a).into()),
                to(b),
                bulge(start(), 1.0),
            ]),
            1,
            PieceRole::Leg,
        ),
        (
            "side first, clockwise",
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2(a).into()),
                to(b),
                bulge(start(), -1.0),
            ]),
            1,
            PieceRole::Leg,
        ),
        (
            "side last",
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2(a).into()),
                bulge(ProgramTarget::Point(len2(b).into()), 1.0),
                ProgramStep::LineTo(start()),
            ]),
            2,
            PieceRole::Leg,
        ),
        (
            "side last, clockwise",
            LoopProgram::Chain(vec![
                ProgramStep::Start(len2(a).into()),
                bulge(ProgramTarget::Point(len2(b).into()), -1.0),
                ProgramStep::LineTo(start()),
            ]),
            2,
            PieceRole::Leg,
        ),
    ]
}

/// **A half disc about its straight side is the ball, or the part of it
/// turned, in every spelling, drawn on a frame or free, both ways.**
#[test]
fn every_half_disc_makes_its_ball() {
    let mut bad = Vec::new();
    for (name, lp, at, role) in half_discs() {
        for on_frame in [false, true] {
            for angle in [TURN, -TURN, 1.0, -1.0, 4.0, -4.0] {
                let (mut doc, mut frame) = (empty(), None);
                if on_frame {
                    let (d, f) = datum(doc);
                    (doc, frame) = (d, Some(f));
                }
                let (doc, half) = insert(doc, drawn(vec![lp.clone().into()], frame));
                let piece = DrawnPiece {
                    role,
                    ..leg(&doc, half, 0, at)
                };
                let (doc, turned) = insert(doc, revolve(half, Pose2Def::along(piece), angle));
                let ev = eval(&doc);
                if let Some(why) = why(&ev, turned) {
                    bad.push(format!("{name} frame {on_frame} {angle}: {why}"));
                    continue;
                }
                let editor_core::ValuePayload::Body(body) = &ev.usable(turned).unwrap().payload
                else {
                    panic!("a body")
                };
                let body =
                    topo::test_support::finished("ball", body.body().clone(), Tol::witness());
                let volume =
                    topo::test_support::pinned_volume("ball", &body, Tol::witness()).volume;
                let want =
                    4.0 / 3.0 * core::f64::consts::PI * 0.25_f64.powi(3) * angle.abs() / TURN;
                if (volume - want).abs() > 1e-9 {
                    bad.push(format!(
                        "{name} frame {on_frame} {angle}: volume {volume} not {want}"
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

fn datum(doc: ProfileDoc) -> (ProfileDoc, VarId) {
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a frame");
    (doc, frame)
}

fn square(x: f64) -> Loop {
    LoopProgram::rectangle(x, 0.5, 1.0, 1.0).unwrap()
}

/// A triangle whose first leg runs up the y axis.
fn mast() -> Loop {
    LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        to([0.0, 1.0]),
        to([-1.0, 0.5]),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

/// **A reader of a revolve's `axis` stands whichever profile its line is
/// of**: a ring of copies about the axis, where the line runs along the
/// frame's y axis and where it runs along the same line drawn as a piece
/// of another profile on that frame.
#[test]
fn a_ring_reads_the_axis_of_a_line_of_another_profile() {
    for other_profile in [false, true] {
        let (doc, f) = datum(empty());
        let (doc, turned) = insert(doc, drawn(vec![square(2.5).into()], Some(f)));
        let (doc, other) = insert(doc, drawn(vec![mast().into()], Some(f)));
        let line = if other_profile {
            Pose2Def::along(leg(&doc, other, 0, 1))
        } else {
            let zero = Formula::zero(Dimension::Length);
            Pose2Def::moved(
                SketchAxis::Y,
                [zero.clone(), zero],
                Formula::zero(Dimension::Angle),
            )
        };
        let (doc, rev) = insert(doc, revolve(turned, line, 0.5));
        assert_eq!(why(&eval(&doc), rev), None, "the revolve itself");
        let axis = editor_core::pose::RoleRead::plain(Operand::output(rev, 1));
        let (doc, _, ring) = fixture::circular(doc, rev, axis, 1.0, 3);
        let ev = eval(&doc);
        let said = ev
            .built(ring)
            .err()
            .map(|_| fixture::own_failure(&ev, ring).map(|e| format!("{:?}: {}", e.kind, e.kind)));
        assert_eq!(said, None, "line of another profile: {other_profile}");
    }
}

/// A triangle whose first leg runs up `x = 1`, all of it past it.
fn mast_beside() -> Loop {
    LoopProgram::Chain(vec![
        ProgramStep::Start(len2([1.0, 0.0]).into()),
        to([1.0, 1.0]),
        to([2.0, 0.5]),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

/// `w`, a named length of one, driving the slide of a square's axis: the
/// document, `w` and the revolve.
fn driven() -> (ProfileDoc, VarId, RecipeNodeId) {
    let name = VarName::new("w").unwrap();
    let (doc, _) = step(
        empty(),
        DocEdit::DeclareVar {
            name: name.clone(),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0)),
        },
    );
    let w = doc.var_named("w").unwrap();
    let (doc, profile) = insert(doc, drawn(vec![square(2.5).into()], None));
    let zero = Formula::zero(Dimension::Length);
    let line = Pose2Def::moved(
        SketchAxis::Y,
        [Formula::named(name, Dimension::Length), zero],
        ang(0.0),
    );
    let (doc, turned) = insert(doc, revolve(profile, line, TURN));
    (doc, w, turned)
}

/// **A variable an axis is moved by has the revolve for a reader**: the
/// graph marks it (`Doc::var_readers`), and deleting the variable is the
/// structural edit that leaves the revolve refusing.
#[test]
fn a_variable_moving_an_axis_is_read_by_the_revolve() {
    let (doc, w, turned) = driven();
    assert_eq!(doc.var_readers(w), vec![turned]);
}

/// The record half of the row above.
#[test]
fn deleting_a_variable_an_axis_reads_is_structural() {
    let (doc, w, turned) = driven();
    let applied =
        editor_core::apply(&doc, &DocEdit::DeleteVar { var: w.into() }, Tol::witness()).unwrap();
    assert!(
        why(&eval(&applied.doc), turned).is_some(),
        "the revolve now refuses"
    );
    assert!(applied.record.structural, "a reader is left unresolved");
}

/// **An unnamed number of an axis is spoken by its reader**, as any other
/// slot's is, and not by its tag.
#[test]
fn an_unnamed_axis_number_is_spoken_by_its_revolve() {
    let (doc, _, turned) = driven();
    let said = |slot| {
        doc.spoken_value(doc.slot(turned, slot).unwrap())
            .to_string()
    };
    let angle = said(SlotId::RevolveAngle);
    let slide = said(SlotId::AxisLine(LineMove::SlideY));
    assert_eq!(slide, angle, "both are the value the revolve reads");
}

/// **A range over an axis's slot is asked and answered.**
#[test]
fn a_range_reads_an_axis_slot() {
    let (doc, _, turned) = driven();
    for at in LineMove::ALL {
        let field = editor_core::range::RangeField::Slot {
            node: turned,
            slot: SlotId::AxisLine(at),
        };
        match editor_core::range::RangeSeed::of(&doc, &field) {
            Ok(_) => assert_ne!(
                at,
                LineMove::SlideY,
                "a slot written as a formula has no range"
            ),
            Err(editor_core::range::RangeRefusal::SlotIsDefined { .. }) => {
                assert_eq!(at, LineMove::SlideY);
            }
            Err(other) => panic!("{at:?}: {other:?}"),
        }
    }
}

fn cut(doc: &ProfileDoc, of: &[RecipeNodeId]) -> Result<editor_core::SplitOutcome, String> {
    let cut: BTreeSet<_> = of.iter().copied().collect();
    editor_core::split(
        doc,
        &cut,
        editor_core::DocumentId::derive("review-10323-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .map_err(|e| e.to_string())
}

/// **A split and an inline carry a line to its own steps**, both forms,
/// and a moved axis's drive with it.
#[test]
fn a_split_and_an_inline_carry_the_line() {
    let (doc, half) = insert(empty(), drawn(vec![half_discs()[0].1.clone().into()], None));
    let line = Pose2Def::along(leg(&doc, half, 0, 1));
    let (doc, ball) = insert(doc, revolve(half, line, TURN));
    let (driven_doc, _, washer) = driven();
    for (doc, turned) in [(doc, ball), (driven_doc, washer)] {
        let doc = fixture::place(doc, turned).0;
        let all: Vec<_> = doc.ids().to_vec();
        let out = cut(&doc, &all).expect("splits");
        let carried = out.node_map[&turned];
        assert_eq!(why(&eval(&out.part), carried), None, "in the part");
        let text = save(&out.part, Tol::witness()).expect("saves");
        assert!(
            load(&text, Tol::witness())
                .expect("loads")
                .bit_eq(&out.part)
        );
        let mut store = fixture::resolver::PartStore::default();
        store.insert(out.part.clone(), Tol::witness());
        let store: std::sync::Arc<dyn editor_core::PartResolver> = std::sync::Arc::new(store);
        let back = editor_core::inline(&out.remainder, out.instance, &store, Tol::witness())
            .expect("inlines");
        let ev = eval(&back.doc);
        assert_eq!(why(&ev, back.node_map[&carried]), None, "inlined");
        let text = save(&back.doc, Tol::witness()).expect("saves");
        assert!(
            load(&text, Tol::witness())
                .expect("loads")
                .bit_eq(&back.doc)
        );
    }
}

/// **A split that takes a revolve and leaves the profile its line is
/// of** refuses naming that profile, or carries it: it never panics.
#[test]
fn a_split_that_leaves_the_lines_profile_behind_is_said() {
    let (doc, f) = datum(empty());
    let (doc, turned) = insert(doc, drawn(vec![mast_beside().into()], Some(f)));
    let (doc, other) = insert(doc, drawn(vec![mast().into()], Some(f)));
    let line = Pose2Def::along(leg(&doc, other, 0, 1));
    let (doc, rev) = insert(doc, revolve(turned, line, TURN));
    let doc = fixture::place(doc, rev).0;
    let taken: Vec<_> = doc
        .ids()
        .iter()
        .copied()
        .filter(|&id| id != other)
        .collect();
    match cut(&doc, &taken) {
        Err(said) => assert!(said.contains("closed under inputs"), "{said}"),
        Ok(out) => {
            assert_eq!(why(&eval(&out.part), out.node_map[&rev]), None);
        }
    }
}

fn reload(doc: &ProfileDoc) -> Result<ProfileDoc, String> {
    let text = save(doc, Tol::witness()).map_err(|e| format!("save: {e}"))?;
    load(&text, Tol::witness()).map_err(|e| format!("load: {e}"))
}

/// **Every state the edit door reaches opens again**: a shared line whose
/// readers' profiles are deleted, re-pointed, re-framed and replaced, by
/// every ordered pair of a few edits (every triple was run once, by hand).
#[test]
fn every_state_the_doors_reach_opens_again() {
    let (doc, f) = datum(empty());
    let (doc, g) = datum(doc);
    let (doc, a) = insert(doc, drawn(vec![mast_beside().into()], Some(f)));
    let (doc, b) = insert(doc, drawn(vec![mast().into()], Some(f)));
    let (doc, free) = insert(doc, drawn(vec![mast_beside().into()], None));
    let zero = || Formula::zero(Dimension::Length);
    let moved = Pose2Def::moved(
        SketchAxis::Y,
        [zero(), zero()],
        Formula::zero(Dimension::Angle),
    );
    let (doc, r) = insert(doc, revolve(a, moved, TURN));
    let line = doc.axis_line(doc.node(r).unwrap()).unwrap().0;
    let shared = DocEdit::RenameVar {
        var: line.into(),
        name: Some(VarName::new("line").unwrap()),
    };
    let (doc, _) = step(doc, shared);
    let (doc, s) = insert(
        doc,
        Node::Revolve {
            profile: b.into(),
            axis: Operand::Var(line),
            angle: ang(1.0),
        },
    );
    let along = Pose2Def::along(leg(&doc, b, 0, 1));
    let (doc, t) = insert(doc, revolve(a, along, 1.0));
    let on = |node, frame: Option<VarId>| DocEdit::SetDrawnOn {
        node,
        on: frame.map(|v| DrawnOn {
            frame: Operand::Var(v),
            faces: Vec::new(),
        }),
    };
    let point = |node, slot, read: Operand| DocEdit::SetParam {
        node,
        slot: SlotId::Operand(slot),
        value: SlotValue::from(read),
        fresh: Vec::new(),
    };
    let edits = [
        DocEdit::DeleteNode { id: a },
        DocEdit::DeleteNode { id: b },
        DocEdit::DeleteNode { id: r },
        on(a, Some(g)),
        on(b, Some(g)),
        on(a, None),
        on(b, None),
        on(free, Some(f)),
        on(free, Some(g)),
        point(r, OperandSlot::Profile, free.into()),
        point(s, OperandSlot::Profile, free.into()),
        point(t, OperandSlot::Profile, free.into()),
        point(s, OperandSlot::Profile, a.into()),
        point(t, OperandSlot::AxisLine, Operand::Var(line)),
        point(
            r,
            OperandSlot::AxisLine,
            Pose2Def::along(leg(&doc, a, 0, 1)).into(),
        ),
    ];
    let (mut bad, mut reached) = (Vec::new(), 0);
    for i in 0..edits.len() {
        for j in 0..edits.len() {
            let mut at = doc.clone();
            for &e in &[i, j] {
                if let Ok(applied) = editor_core::apply(&at, &edits[e], Tol::witness()) {
                    at = applied.doc;
                }
            }
            reached += 1;
            match reload(&at) {
                Ok(back) if back.bit_eq(&at) => {}
                Ok(_) => bad.push(format!("{i} {j}: reads back another document")),
                Err(e) => bad.push(format!("{i} {j}: {e}")),
            }
        }
    }
    assert!(
        reached > 0 && bad.is_empty(),
        "{} of {reached}:\n{}",
        bad.len(),
        bad[..bad.len().min(12)].join("\n")
    );
}

/// **A file refuses a line the edit door refuses**: a piece
/// at a member of no block and a piece of a role its step never draws.
#[test]
fn a_file_refuses_what_the_door_refuses() {
    let (doc, half) = insert(empty(), drawn(vec![half_discs()[0].1.clone().into()], None));
    let line = Pose2Def::along(leg(&doc, half, 0, 1));
    let (doc, turned) = insert(doc, revolve(half, line, TURN));
    let member = DrawnPiece {
        member: vec![(VarId::new(77, 7), 0)],
        ..leg(&doc, half, 0, 1)
    };
    let edit = DocEdit::SetParam {
        node: turned,
        slot: SlotId::Operand(OperandSlot::AxisLine),
        value: Pose2Def::along(member.clone()).into(),
        fresh: Vec::new(),
    };
    let door = editor_core::apply(&doc, &edit, Tol::witness()).map(|_| ());
    assert!(
        matches!(
            door,
            Err(EditError::AxisLine {
                fault: Pose2Fault::NoSuchPiece { .. },
                ..
            })
        ),
        "a member of no block is no piece: {door:?}"
    );
    let text = save(&doc, Tol::witness()).unwrap();
    let at = text.find("\"Along\"").expect("a line along a piece");
    let forged = |from: &str, to: &str| {
        let (head, tail) = text.split_at(at);
        assert!(tail.contains(from), "{from}");
        load(
            &format!("{head}{}", tail.replacen(from, to, 1)),
            Tol::witness(),
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
    };
    for (what, from, to) in [
        ("another role", "\"Leg\"", "\"RunOut\""),
        (
            "a member no block has",
            "\"role\": \"Leg\"",
            "\"role\": \"Leg\", \"member\": [[\"7:0000000000000007\", 0]]",
        ),
    ] {
        let said = forged(from, to);
        assert!(said.is_err(), "{what} loads");
    }
}

/// **Undoing a delete restores the line, and a like profile put in its
/// place never takes it.**
#[test]
fn a_like_profile_never_takes_the_line() {
    let (doc, half) = insert(empty(), drawn(vec![half_discs()[0].1.clone().into()], None));
    let line = Pose2Def::along(leg(&doc, half, 0, 1));
    let (doc, turned) = insert(doc, revolve(half, line, TURN));
    let applied =
        editor_core::apply(&doc, &DocEdit::DeleteNode { id: half }, Tol::witness()).unwrap();
    assert!(
        applied
            .maintenance
            .iter()
            .any(|m| matches!(m, Maintenance::StrandedAxis { .. })),
        "the drop is reported"
    );
    let (now, twin) = insert(
        applied.doc,
        drawn(vec![half_discs()[0].1.clone().into()], None),
    );
    let swap = DocEdit::SetParam {
        node: turned,
        slot: SlotId::Operand(OperandSlot::Profile),
        value: twin.into(),
        fresh: Vec::new(),
    };
    let applied = editor_core::apply(&now, &swap, Tol::witness()).expect("re-pointed");
    let ev = eval(&applied.doc);
    assert!(
        matches!(
            fixture::own_failure(&ev, turned).map(|e| &e.kind),
            Some(NodeErrorKind::AxisPiece { .. })
        ),
        "{:?}",
        why(&ev, turned)
    );
    // Swapped while the old profile still stands: other coordinates.
    let (now, twin) = insert(doc, drawn(vec![half_discs()[0].1.clone().into()], None));
    let swap = DocEdit::SetParam {
        node: turned,
        slot: SlotId::Operand(OperandSlot::Profile),
        value: twin.into(),
        fresh: Vec::new(),
    };
    match editor_core::apply(&now, &swap, Tol::witness()) {
        Err(EditError::AxisLine {
            fault: Pose2Fault::OtherCoordinates { .. },
            ..
        }) => {}
        other => panic!("{:?}", other.map(|_| ())),
    }
}

/// **A stranded line says so once, whatever dropped it**, and a step
/// inserted before the piece moves nothing.
#[test]
fn a_step_inserted_before_the_piece_keeps_the_line() {
    let (doc, half) = insert(empty(), drawn(vec![mast().into()], None));
    let old = ids(&doc, half, 0);
    let line = Pose2Def::along(leg(&doc, half, 0, 2));
    let (doc, turned) = insert(doc, revolve(half, line, TURN));
    let was = profile_value(&eval(&doc), half)
        .line_along(&leg(&doc, half, 0, 2))
        .unwrap();
    let steps = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        to([0.2, 0.5]),
        to([0.0, 1.0]),
        to([-1.0, 0.5]),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    let applied = editor_core::apply(
        &doc,
        &DocEdit::SetProgram {
            node: half,
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: vec![vec![
                Some(old[0]),
                None,
                Some(old[1]),
                Some(old[2]),
                Some(old[3]),
            ]],
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap();
    assert!(
        !applied
            .maintenance
            .iter()
            .any(|m| matches!(m, Maintenance::StrandedAxis { .. }))
    );
    let doc = applied.doc;
    let ev = eval(&doc);
    // A warm evaluation keyed by the old one reads the same line.
    let warm = fixture::run_with_prior(&doc, &eval(&doc));
    for ev in [&ev, &warm] {
        let now = profile_value(ev, half).line_along(&DrawnPiece {
            step: old[2],
            role: PieceRole::Leg,
            member: Vec::new(),
        });
        assert_eq!(now.map(|l| (l.0.x, l.0.y)), Some((was.0.x, was.0.y)));
        assert_eq!(why(ev, turned), None);
    }
}

/// **A warm evaluation follows the line**: from a run where the revolve
/// turned about one piece, to a document whose kept steps trade places,
/// the memo never answers with the other piece's body.
#[test]
fn a_memo_never_answers_for_another_piece() {
    let (doc, half) = insert(empty(), drawn(vec![mast().into()], None));
    let old = ids(&doc, half, 0);
    let line = Pose2Def::along(leg(&doc, half, 0, 1));
    let (doc, turned) = insert(doc, revolve(half, line, 1.0));
    let prior = eval(&doc);
    // The same program, the ids of two like steps exchanged.
    let applied = editor_core::apply(
        &doc,
        &DocEdit::SetProgram {
            node: half,
            loops: vec![mast().into()],
            ids: vec![vec![Some(old[0]), Some(old[2]), Some(old[1]), Some(old[3])]],
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap();
    let (warm, cold) = (
        fixture::run_with_prior(&applied.doc, &prior),
        eval(&applied.doc),
    );
    let shown = |ev: &Evaluation<f64>| {
        assert_eq!(why(ev, turned), None, "the revolve stands");
        let editor_core::ValuePayload::Body(b) = &ev.usable(turned).unwrap().payload else {
            panic!("a body")
        };
        let mut at: Vec<_> = b.body().vertices().map(|(_, v)| format!("{v:?}")).collect();
        at.sort();
        at
    };
    assert_eq!(shown(&warm), shown(&cold));
    assert_ne!(
        shown(&cold),
        shown(&prior),
        "the line moved to the other leg"
    );
}

/// **An axis of a block's member follows that member, and is gone past
/// the count.**
#[test]
fn a_piece_of_a_blocks_member() {
    let (doc, k) = fixture::index(empty(), "k", 3);
    let x = |by: f64| {
        Formula::add(
            Formula::mul(fixture::scalar_of(k), len(2.0)).unwrap(),
            len(by),
        )
        .unwrap()
    };
    let body = LoopProgram::polygon_expr([
        [x(-3.0), len(0.0)],
        [x(-2.0), len(0.0)],
        [x(-2.0), len(1.0)],
        [x(-3.0), len(1.0)],
    ]);
    let loops = vec![
        LoopProgram::rectangle(0.0, 0.5, 10.0, 6.0).unwrap().into(),
        LoopEntry::Each {
            index: Formula::var(k, Dimension::Count),
            body,
        },
    ];
    let (doc, f) = datum(doc);
    let (doc, plate) = insert(doc, drawn(loops, Some(f)));
    let (doc, turned) = insert(doc, drawn(vec![square(20.0).into()], Some(f)));
    let member = |m: u32| DrawnPiece {
        member: vec![(k, m)],
        ..leg(&doc, plate, 1, 2)
    };
    for m in 0..3 {
        let (doc, rev) = insert(
            doc.clone(),
            revolve(turned, Pose2Def::along(member(m)), TURN),
        );
        assert_eq!(why(&eval(&doc), rev), None, "member {m}");
        assert!(reload(&doc).unwrap().bit_eq(&doc));
        let (got, _) = profile_value(&eval(&doc), plate)
            .line_along(&member(m))
            .unwrap();
        assert!(
            (got.x - (2.0 * f64::from(m) - 2.0)).abs() < 1e-12,
            "{got:?}"
        );
    }
    let (past, rev) = insert(
        doc.clone(),
        revolve(turned, Pose2Def::along(member(3)), TURN),
    );
    assert!(
        matches!(
            fixture::own_failure(&eval(&past), rev).map(|e| &e.kind),
            Some(NodeErrorKind::AxisPiece { .. })
        ),
        "past the count"
    );
    // No member said, of a step inside a block.
    let bare = DrawnPiece {
        member: Vec::new(),
        ..member(0)
    };
    let edit = DocEdit::InsertNode {
        node: Box::new(revolve(turned, Pose2Def::along(bare), TURN)),
        fresh: Vec::new(),
    };
    assert!(matches!(
        editor_core::apply(&doc, &edit, Tol::witness()),
        Err(EditError::AxisLine {
            fault: Pose2Fault::NoSuchPiece { .. },
            ..
        })
    ));
}
