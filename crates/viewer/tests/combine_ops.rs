//! **Combining bodies, replayed headlessly** (GAUTH-4): the Phase-B op
//! vocabulary driving the real `DocSession` with no renderer — the
//! boolean / split / transform / pattern doors with their typed
//! refusals, the tool values that feed them, and the rule that only
//! one modal tool is open.
//!
//! # The two boxes every geometric row is about
//!
//! [`two_boxes`] authors an overlapping pair through the creation
//! vocabulary alone (rectangle profile → extrude, and a second one
//! placed and moved by the Place tool, Place then the editor): a
//! 40 × 20 × 10 mm block and
//! a 20 × 10 × 6 mm block offset so that they overlap in a
//! 5 × 10 × 6 mm brick and share NO plane. The constants below are
//! that arrangement's closed form, and every boolean row asserts
//! against them rather than against a recorded number — a row goes red
//! when the kernel's answer stops being the arithmetic one, which is
//! the only thing worth pinning here.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common;
use pncad::document::AuthoredNode;
use pncad::document::Bodies;
use pncad::document::BodyRead;
use pncad::topo::BooleanOp;
use test_utils::refusal::tagged;
use viewer::session::BooleanSpec;

use common::{ang, body_volume, circle_at, len, near, session_insert};
use pncad::document::BooleanValue;
use pncad::document::Speaker;
use pncad::document::SplitSide;
use pncad::document::{
    Axis3, Dimension, DimensionError, Doc, DocEdit, EditError, Expr, Formula, LoopProgram, Node,
    NodeError, NodeErrorKind, NodeStanding, Operand, OperandSlot, ProfileProgram, RecipeNodeId,
    SlotId,
};
use pncad::geom_core::Tol;
use pncad::prelude::ValuePayload;
use pncad::select::SplitHalf;
use viewer::combine::{BooleanTool, PatternOutputChoice, PatternTool, SplitTool};
use viewer::pickindex::PickKinds;
use viewer::seats::{Seat, SeatError, SeatEvent, seat_line};
use viewer::session::{
    DocSession, GestureFrameFault, NodeKindWanted, PartSelectSpec, PatternRuleSpec, Refusal,
    Selection, SessionOp,
};
use viewer::tools::{ToolKind, Tools};

/// The big block: 40 × 20 × 10 mm, extruded up from the sketch plane.
const A: [f64; 3] = [0.04, 0.02, 0.01];
/// The small block: 20 × 10 × 6 mm, before it is placed.
const B: [f64; 3] = [0.02, 0.01, 0.006];
/// Where the small block is placed — chosen so the two overlap in a
/// brick and no face of one is coplanar with a face of the other.
const OFFSET: [f64; 3] = [0.025, 0.002, 0.002];
/// The volume of the overlap brick: 5 × 10 × 6 mm.
const OVERLAP: f64 = 0.005 * 0.01 * 0.006;

/// A session over a throwaway document.
fn session(tol: Tol) -> DocSession {
    crate::common::inline_without_door(Doc::empty_derived("combine-start", tol), tol)
}

/// The two overlapping blocks (module docs), the second moved by the
/// Place tool and its copy's "into" row set to the first block's
/// space (a combine moves no copy), each then given a world copy by
/// hand, the product left empty: a document these rows combine over,
/// which the product door would not write — it moves the Transform
/// tool's placement, which nothing reads, into the world rather than copy
/// it. Answers the session and the two BODY nodes, in the order the
/// module's constants name them.
fn two_boxes(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut session = session(tol);
    let a = common::xy_box_in(&mut session, A);
    let raw_b = common::xy_box_in(&mut session, B);
    let b = common::moved_to(&mut session, raw_b, OFFSET);
    let home = session
        .committed_doc()
        .node_space(a)
        .expect("a is in a space");
    common::into_space(&mut session, b, home);
    let (session, _) = common::world_copy_by_hand_in(&session, a, tol);
    let (session, _) = common::world_copy_by_hand_in(&session, b, tol);
    (session, a, b)
}

/// A split node's two sides, by volume, with the seam pumped — an
/// empty side reading as zero.
fn split_volumes(session: &mut DocSession, split: RecipeNodeId, tol: Tol) -> (f64, f64) {
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    let ValuePayload::Split { above, below } =
        &eval.value(split).expect("the split evaluated").payload
    else {
        panic!("a split evaluates to its two sides");
    };
    let volume_of = |side: &SplitSide<f64>| match side {
        SplitSide::Body(body) => {
            pncad::topo::test_support::pinned_volume(
                "mass properties",
                &pncad::topo::finish(topo::Built::of(pncad::topo::Body::clone(body.body())), tol)
                    .expect("the measured body passes tier 3"),
                tol,
            )
            .volume
        }
        SplitSide::Empty => 0.0,
    };
    (volume_of(above), volume_of(below))
}

/// A body's volume, with the closed form it must match.
fn assert_volume(session: &mut DocSession, node: RecipeNodeId, want: f64, tol: Tol) {
    let got = body_volume(session, node, tol);
    assert!(near(got, want), "volume {got} vs {want}");
}

/// **The acceptance row**: a two-body boolean authored from nothing,
/// evaluated, saved, reloaded and re-evaluated. The two boxes share no
/// plane, and the union lands as one insert.
#[test]
fn a_two_body_union_authors_evaluates_saves_and_reloads() {
    let tol = Tol::witness();
    let (mut session, a, b) = two_boxes(tol);
    let union = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![a.into(), b.into()]),
            relates: Vec::new(),
        },
    );
    assert!(matches!(
        session.committed_doc().node(union),
        Some(Node::Union { .. })
    ));
    let va = A[0] * A[1] * A[2];
    let vb = B[0] * B[1] * B[2];
    let volume = body_volume(&mut session, union, tol);
    assert!(near(volume, va + vb - OVERLAP), "union volume {volume}");

    let dir = common::tempdir("gauth4-union");
    let path = dir.join("union.pncad");
    assert!(
        session
            .perform(SessionOp::Save(path.clone()))
            .refusal
            .is_none(),
        "save"
    );
    let authored = session.committed_doc().clone();
    assert!(
        session.perform(SessionOp::Open(path)).refusal.is_none(),
        "open"
    );
    assert!(
        session.committed_doc().bit_eq(&authored),
        "the reloaded document is the authored one, bit for bit"
    );
    let reloaded = body_volume(&mut session, union, tol);
    assert_eq!(
        volume.to_bits(),
        reloaded.to_bits(),
        "same solid after reload"
    );
}

/// **Three picks, one union**: the boolean tool fed three body picks
/// through the selection stream commits ONE union node spelling all
/// three members, in pick order, each as the read of the body picked —
/// and it is the arithmetic union of the three.
#[test]
fn a_three_pick_union_commits_one_union_of_three_spelled_members() {
    let tol = Tol::witness();
    let (mut session, a, b) = two_boxes(tol);
    // A third block well clear of both.
    let raw_c = common::xy_box_in(&mut session, B);
    let c = common::moved_to(&mut session, raw_c, [0.0, 0.05, 0.0]);
    let home = session.committed_doc().node_space(a).expect("a's space");
    common::into_space(&mut session, c, home);
    let mut tools = Tools::new();
    tools.open(ToolKind::Boolean);
    let picks: Vec<_> = [a, b, c]
        .into_iter()
        .map(|node| SessionOp::Select(Selection::Node(node)))
        .collect();
    assert!(
        tools
            .feed(
                session.committed_doc(),
                Err(viewer::pickcache::NotIndexed::Absent),
                &picks
            )
            .is_empty(),
        "every pick landed"
    );
    let tool = tools.boolean().expect("the boolean tool is open");
    assert_eq!(
        tool.operation(),
        BooleanOp::Union,
        "the tool opens on union"
    );
    let op = tool.op().expect("three members are held");
    assert!(tools.commits_open_tool(&op), "the union is the tool's edit");
    let steps = session.history().len();
    let union = session_insert(&mut session, op);
    assert_eq!(session.history().len(), steps + 1, "one action, one step");
    let doc = session.committed_doc();
    let Some(Node::Union {
        members: Bodies::Spelled(members),
    }) = doc.node(union)
    else {
        panic!("one union node: {:?}", doc.node(union));
    };
    let members: Vec<_> = members.iter().map(|m| m.read().clone()).collect();
    assert_eq!(
        members.iter().map(|m| Some(m.read)).collect::<Vec<_>>(),
        [a, b, c].map(|n| doc.output(n, 0)),
        "three spelled members, the picks' reads in pick order"
    );
    assert_eq!(
        common::world(doc),
        [a, b],
        "the union of the bodies picked as themselves writes no placement"
    );
    assert_eq!(
        viewer::world::repoint_offer(
            doc,
            &session.run_standing(),
            union,
            pncad::geom_core::Tol::witness()
        )
        .map(|offer| offer.rows.iter().map(|row| row.body).collect::<Vec<_>>()),
        Some([a, b].map(|n| doc.output(n, 0).expect("a body")).to_vec()),
        "and offers to re-point a's and b's placements onto it"
    );
    let va = A[0] * A[1] * A[2];
    let vb = B[0] * B[1] * B[2];
    assert_volume(&mut session, union, va + 2.0 * vb - OVERLAP, tol);
}

/// **Nothing places as a side effect, and a combine of two copies
/// picked in the viewport is their union, where they stand** (spec §9
/// row 9, the viewer's half; Ev, PR 6353).
///
/// Two placed bodies `a`, `b` (`b` moved), their world copies picked:
/// the combine reads the two copies, so it is one union in the world and
/// nothing else — no placement re-pointed, none deleted — and the world
/// draws the union alone, its operands read: the union of the two as
/// they stand. One undo restores
/// `[a, b]` bit for bit. Breaks if the gesture reads through a copy to
/// its body, writes a placement, or records more than one action.
#[test]
fn a_combine_of_two_copies_is_their_union_and_writes_no_placement() {
    let tol = Tol::witness();
    let (mut session, a, b) = two_boxes(tol);
    session.pump();
    let before = session.committed_doc().clone();
    assert_eq!(common::world(&before), [a, b], "both operands are placed");
    let [a_placement, b_placement] = crate::common::drawn_copies(&before)[..] else {
        panic!("two copies: {:?}", crate::common::drawn_copies(&before));
    };
    let outcome = session.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Union(vec![a_placement.into(), b_placement.into()]),
        relates: Vec::new(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let union = outcome.minted[0];
    assert!(
        matches!(&outcome.committed[..], [DocEdit::InsertNode { .. }]),
        "the union alone: {:?}",
        outcome.committed
    );
    let doc = session.committed_doc();
    assert_eq!(
        viewer::world::drawn_nodes(doc, &session.run_standing()),
        [union],
        "the union is drawn, its operands read"
    );
    assert!(
        crate::common::drawn_copies(doc).is_empty(),
        "and no copy is drawn beside it"
    );
    let va = A[0] * A[1] * A[2];
    let vb = B[0] * B[1] * B[2];
    assert_volume(&mut session, union, va + vb - OVERLAP, tol);

    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(
        session.committed_doc().bit_eq(&before),
        "one undo restores [a, b], bit for bit"
    );
}

/// **A combine reads its operands in their spaces, not in the world's
/// picture of them.** `a`'s world placement is slid 0.1 m along `x`,
/// so `a`'s space stands off `b`'s in the world and the two drawn
/// copies no longer overlap. The union of the bodies picked as
/// themselves still takes `b` into `a`'s space with its values as
/// written — it stands on `a`'s axes as it stood on its own body's — so
/// the union overlaps as the two bodies do in their own coordinates.
/// Keeping `b`'s world position instead would compose the two world
/// bundles into numbers, a frame read back.
///
/// *Breaks if* the combine composes `a`'s world placement into `b`'s
/// values (the union would be disjoint).
#[test]
fn a_combine_takes_the_operand_into_the_first_ones_space_by_its_coordinates() {
    let tol = Tol::witness();
    let (mut session, a, b) = two_boxes(tol);
    session.pump();
    let [a_placement, _] = crate::common::drawn_copies(session.committed_doc())[..] else {
        panic!("two copies");
    };
    let slide_x = pncad::document::Coord::slide(pncad::document::TargetAxis::X);
    let moved = session.perform(SessionOp::SetSlot {
        node: a_placement,
        slot: SlotId::ValueSlide {
            constraint: session
                .committed_doc()
                .node(a_placement)
                .and_then(|node| match node {
                    Node::Place { constraints, .. } => constraints
                        .iter()
                        .find(|c| c.value().is_some_and(|v| v.coord == slide_x))
                        .map(|c| c.id),
                    _ => None,
                })
                .expect("a's placement writes a slide along x"),
        },
        value: viewer::props::SlotValue::of(Dimension::Length, 0.1)
            .expect("a finite length is a value"),
    });
    assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
    session.pump();
    let va = A[0] * A[1] * A[2];
    let vb = B[0] * B[1] * B[2];
    let drawn = drawn_volume(&mut session, tol);
    assert!(
        near(drawn, va + vb),
        "drawn apart, the copies are disjoint: {drawn}"
    );
    let union = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![a.into(), b.into()]),
            relates: Vec::new(),
        },
    );
    assert_volume(&mut session, union, va + vb - OVERLAP, tol);
}

/// **A combine of bodies picked as themselves places nothing, and
/// offers the re-point of the operand the world places**: `a`
/// unplaced and `b` placed, their union writes no placement, and offers
/// to re-point `b`'s placement onto it (Ev, PR 6353); accepted, the
/// world shows the union where `b`'s copy stood.
#[test]
fn a_combine_offers_the_re_point_of_the_operand_the_world_places() {
    let tol = Tol::witness();
    let (mut session, a, b) = two_boxes(tol);
    let a_placement = common::copy_of(session.committed_doc(), a);
    let unplaced = session.perform(SessionOp::DeleteNode { node: a_placement });
    assert!(unplaced.refusal.is_none(), "{:?}", unplaced.refusal);
    assert_eq!(
        common::world(session.committed_doc()),
        [b],
        "only b is placed"
    );
    let union = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![a.into(), b.into()]),
            relates: Vec::new(),
        },
    );
    let doc = session.committed_doc();
    assert_eq!(common::world(doc), [b], "the union writes no placement");
    let offer = viewer::world::repoint_offer(
        doc,
        &session.run_standing(),
        union,
        pncad::geom_core::Tol::witness(),
    )
    .expect("the union offers the re-point");
    assert_eq!(
        offer
            .rows
            .iter()
            .map(|row| Some(row.body))
            .collect::<Vec<_>>(),
        [doc.output(b, 0)],
        "of b's placement"
    );
    let out = session.perform(SessionOp::RepointPlacements {
        source: offer.rows[0].source,
        onto: union.into(),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert_eq!(
        common::world(session.committed_doc()),
        [union],
        "accepted, b's placement places the union"
    );
}

/// **A pattern of a body picked as itself re-points no placement**:
/// two identity placements of one body are two copies (A10); a pattern
/// of the body writes its index and its family and nothing else, and
/// both copies still place the body (Ev, PR 6353). A pattern is itself
/// a placement of the body, so it offers no re-point.
#[test]
fn a_pattern_of_a_body_picked_as_itself_re_points_no_placement() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("combine-two-copies", tol);
    let (doc, profile) = common::square_profile(&doc, A[0], tol);
    let (doc, body) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(A[2]),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, first) = common::placed(&doc, body, tol);
    let (doc, second) = common::placed(&doc, body, tol);
    let mut session = DocSession::inline(doc, tol);
    let row = || SessionOp::AddPattern {
        input: body.into(),
        count: 2,
        rule: PatternRuleSpec::Linear {
            direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
            spacing: len(A[0] * 2.0),
        },
    };
    let body_read = session.committed_doc().output(body, 0);
    for pass in ["first", "second"] {
        let outcome = session.perform(row());
        assert!(outcome.refusal.is_none(), "{pass}: {:?}", outcome.refusal);
        assert!(
            matches!(
                &outcome.committed[..],
                [
                    DocEdit::DeclareVar { .. },
                    DocEdit::InsertNode { .. },
                    DocEdit::SetYields { .. }
                ]
            ),
            "{pass}: its index declared, its family inserted and yielded: {:?}",
            outcome.committed
        );
        let doc = session.committed_doc();
        assert_eq!(
            [first, second].map(|copy| doc.copied_read(copy).map(|s| doc.through_sources(s).read)),
            [body_read; 2],
            "{pass}: the copies still place the body"
        );
        let family = outcome.made.expect("the family");
        assert_eq!(
            viewer::world::repoint_offer(
                doc,
                &session.run_standing(),
                family,
                pncad::geom_core::Tol::witness()
            ),
            None,
            "{pass}: a pattern offers no re-point"
        );
    }
}

/// **Difference is not commutative, and the door's operand order is
/// what decides it**: the same two picks in the two orders author two
/// different solids, each the arithmetic one.
#[test]
fn subtraction_is_not_commutative_in_the_authored_order() {
    let tol = Tol::witness();
    let (mut session, a, b) = two_boxes(tol);
    let va = A[0] * A[1] * A[2];
    let vb = B[0] * B[1] * B[2];

    let a_minus_b = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: a.into(),
                tool: vec![b.into()],
            },
            relates: Vec::new(),
        },
    );
    let b_minus_a = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: b.into(),
                tool: vec![a.into()],
            },
            relates: Vec::new(),
        },
    );
    let first = body_volume(&mut session, a_minus_b, tol);
    let second = body_volume(&mut session, b_minus_a, tol);
    assert!(near(first, va - OVERLAP), "a ∖ b volume {first}");
    assert!(near(second, vb - OVERLAP), "b ∖ a volume {second}");
    assert!(
        (first - second).abs() > OVERLAP,
        "the two orders are genuinely different solids"
    );

    // The intersection is the overlap brick either way — the operand
    // order is data for subtraction and for nothing else here.
    let meet = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Intersect(vec![a.into(), b.into()]),
            relates: Vec::new(),
        },
    );
    assert_volume(&mut session, meet, OVERLAP, tol);
}

/// Every operand wants a body, and a body may be listed twice: a
/// repeated read GLUES, so `A ∪ A` is `A` and `A ∖ A` the typed empty
/// body — documents the door commits like any other.
#[test]
fn the_boolean_door_refuses_a_non_body_operand_and_glues_a_repeated_body() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let a = common::xy_box_in(&mut session, A);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([0.0, 0.0], 0.01).into()],
        },
    );
    // A profile and an id the document never held are each "not a
    // body" at any operand.
    for wrong in [profile, RecipeNodeId::new(0, tagged(999))] {
        for spec in [
            BooleanSpec::Union(vec![wrong.into(), a.into()]),
            BooleanSpec::Intersect(vec![a.into(), a.into(), wrong.into()]),
            BooleanSpec::Subtract {
                from: a.into(),
                tool: vec![wrong.into()],
            },
        ] {
            let refused = session.perform(SessionOp::AddBoolean {
                spec,
                relates: Vec::new(),
            });
            assert!(
                matches!(
                    &refused.refusal,
                    Some(Refusal::WrongNodeKind { node, wanted: NodeKindWanted::Body, each: None })
                        if node.id() == wrong
                ),
                "{:?}",
                refused.refusal
            );
        }
    }
    // One body listed twice: accepted, and glued.
    let va = A[0] * A[1] * A[2];
    let doubled = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![a.into(), a.into()]),
            relates: Vec::new(),
        },
    );
    assert_volume(&mut session, doubled, va, tol);
    let nothing = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: a.into(),
                tool: vec![a.into()],
            },
            relates: Vec::new(),
        },
    );
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    assert!(
        matches!(
            eval.value(nothing).map(|v| &v.payload),
            Some(ValuePayload::Boolean(BooleanValue::Empty))
        ),
        "A ∖ A is the typed empty body"
    );
}

/// A split's target seat wants a body, its plane is read in the
/// target's own space, and what it authors cuts.
#[test]
fn the_split_door_takes_a_body_and_a_plane_in_its_space() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let cut = 0.004;
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([0.0, 0.0], 0.01).into()],
        },
    );
    let refused = session.perform(SessionOp::AddSplit {
        target: profile.into(),
        plane: common::cut_across(&session, profile, cut),
    });
    assert!(
        matches!(
            &refused.refusal,
            Some(Refusal::WrongNodeKind { node, wanted: NodeKindWanted::Body, each: None }) if node.id() == profile
        ),
        "{:?}",
        refused.refusal
    );
    // A plane read in another body's space refuses typed, before any
    // edit.
    let other = common::xy_box_in(&mut session, A);
    let states = session.history().len();
    let refused = session.perform(SessionOp::AddSplit {
        target: body.into(),
        plane: common::cut_across(&session, other, cut),
    });
    assert!(
        matches!(
            refused.refusal.as_ref(),
            Some(Refusal::Edit(error)) if matches!(**error, EditError::SpaceMismatch { .. })
        ),
        "{:?}",
        refused.refusal
    );
    assert_eq!(session.history().len(), states, "a refusal records nothing");

    let plane = common::cut_across(&session, body, cut);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let (up, down) = split_volumes(&mut session, split, tol);
    let face = A[0] * A[1];
    assert!(near(up, face * (A[2] - cut)), "above the cut: {up}");
    assert!(near(down, face * cut), "below the cut: {down}");
}

/// The L block's footprint, metres: a 40 × 10 mm leg along x and a
/// 10 × 10 mm leg standing on its left end, so its two inner walls are
/// the planes `y = 10 mm` and `x = 10 mm`, each cutting the other leg.
const L_FOOTPRINT: [(f64, f64); 6] = [
    (0.0, 0.0),
    (0.04, 0.0),
    (0.04, 0.01),
    (0.01, 0.01),
    (0.01, 0.02),
    (0.0, 0.02),
];
/// Its height.
const L_HEIGHT: f64 = 0.01;

/// **The split tool cuts along a picked face's plane, and its plane
/// re-picks** (`crates/viewer/README.md`, "The seated tools whose values
/// have a home"). An L block's inner wall at `y = 10 mm`, picked in the
/// viewport, seats the block and the plane at once, and the committed
/// split cuts the block there: 10 × 10 mm on one side, 40 × 10 mm on
/// the other. Re-picking the plane moves the cut to the inner wall at
/// `x = 10 mm` (20 × 10 and 30 × 10 mm): before commit, by the tool's
/// next face pick; after it, by the split's tool slot written through
/// the operand slot door (`DocEdit::SetParam`).
///
/// *Breaks if* a face pick stops seating the plane, the split stops
/// cutting along the face's plane, or the slot door stops re-pointing
/// it.
#[test]
fn the_split_tool_cuts_along_a_picked_face_and_its_plane_re_picks() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![
                LoopProgram::polygon(L_FOOTPRINT)
                    .expect("finite corners")
                    .into(),
            ],
        },
    );
    let block = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(L_HEIGHT),
        },
    );
    session.pump();
    let index = common::plate_index(&session);
    let mid = 0.5 * L_HEIGHT;
    let y_wall = common::displayed_face_at(&session, &index, &common::along_y(-1.0, 0.025, mid));
    let x_wall = common::displayed_face_at(&session, &index, &common::along_x(-1.0, 0.015, mid));
    let leg = 0.01 * 0.01 * L_HEIGHT;
    let feed = |tools: &mut Tools, session: &DocSession, face: &viewer::session::FaceSelection| {
        let declined = tools.feed(
            session.committed_doc(),
            Err(viewer::pickcache::NotIndexed::Absent),
            &[SessionOp::Select(Selection::Face(face.clone()))],
        );
        assert!(declined.is_empty(), "the pick is taken: {declined:?}");
    };

    let mut tools = Tools::new();
    tools.open(ToolKind::Split);
    feed(&mut tools, &session, &y_wall);
    let tool = tools.split().expect("the split tool is open");
    assert_eq!(tool.body(), Some(block), "the face pick seats its body");
    assert_eq!(tool.face(), Some(&y_wall), "and is the plane");
    let op = tool.op().expect("a target and a plane are held");
    assert!(tools.commits_open_tool(&op), "the split is the tool's edit");
    let split = session_insert(&mut session, op);
    // The face's plane faces out of the face: `above` (its port,
    // `SplitHalf::Above`) is the side the wall faces, the standing leg.
    let (above, below) = split_volumes(&mut session, split, tol);
    assert!(
        near(above, leg) && near(below, 4.0 * leg),
        "the cut is the inner wall at y = 10 mm, above it the standing leg: {above} / {below}"
    );

    // Re-picked before commit: the next face pick is the plane, and the
    // target stays.
    feed(&mut tools, &session, &x_wall);
    let tool = tools.split().expect("the split tool is open");
    assert_eq!(tool.body(), Some(block), "a re-pick keeps the target");
    assert_eq!(tool.face(), Some(&x_wall), "and moves the plane");

    // Re-picked after commit, through the operand slot door.
    let doc = session.committed_doc().clone();
    let plane = pncad::document::Operand::Pose(Box::new(pncad::document::pose::PoseDef::Plane {
        face: Operand::select(block, vec![x_wall.name.clone()]),
    }));
    let (doc, _) = common::edited(
        &doc,
        DocEdit::SetParam {
            node: split,
            slot: SlotId::Operand(OperandSlot::Tool),
            value: pncad::document::SlotValue::from(plane),
            fresh: Vec::new(),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    let (above, below) = split_volumes(&mut session, split, tol);
    assert!(
        near(above, 3.0 * leg) && near(below, 2.0 * leg),
        "the re-picked cut is the inner wall at x = 10 mm, above it the long leg's end: \
         {above} / {below}"
    );
}

/// The L block extruded ([`L_FOOTPRINT`]), landed: the session, the
/// block, and its two inner walls as the viewport picks them — at
/// `y = 10 mm`, then at `x = 10 mm`.
fn l_block_and_walls(
    tol: Tol,
) -> (
    DocSession,
    RecipeNodeId,
    [viewer::session::FaceSelection; 2],
) {
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![
                LoopProgram::polygon(L_FOOTPRINT)
                    .expect("finite corners")
                    .into(),
            ],
        },
    );
    let block = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(L_HEIGHT),
        },
    );
    session.pump();
    let index = common::plate_index(&session);
    let mid = 0.5 * L_HEIGHT;
    let y_wall = common::displayed_face_at(&session, &index, &common::along_y(-1.0, 0.025, mid));
    let x_wall = common::displayed_face_at(&session, &index, &common::along_x(-1.0, 0.015, mid));
    (session, block, [y_wall, x_wall])
}

/// **A live split's plane re-picks onto another face picked after the
/// insert, and the cut moves, in one undo step** (`crates/viewer/README.md`,
/// "The re-pick tool writes a live node's operand slot"). The L block
/// split along its inner wall at `y = 10 mm`. As drawn at the document's
/// end the wall at `x = 10 mm` is a face of the split's own fragment, a
/// pick of which the door would refuse as a cycle; with the re-pick tool
/// open on the split's tool slot the picture stands before the split
/// (`SessionOp::ShowBefore`), and the same ray meets the block's wall,
/// which the tool takes as the split tool takes a plane. Its commit is
/// one `SetParam` with the read: the cut moves to that wall (30 × 10
/// above, 20 × 10 below). One undo puts the cut back, one redo moves it
/// again.
///
/// *Breaks if* the picture does not stand before the node while the
/// tool is open, the tool stops holding a face as the plane, its commit
/// writes anything but the split's tool slot, or the write takes more
/// than one history step.
#[test]
fn a_live_splits_plane_re_picks_onto_another_face_in_one_undo_step() {
    let tol = Tol::witness();
    let (mut session, block, [y_wall, _]) = l_block_and_walls(tol);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: block.into(),
            plane: viewer::session::ToolPlane::Face(y_wall),
        },
    );
    let leg = 0.01 * 0.01 * L_HEIGHT;
    let cut_on_y = (leg, 4.0 * leg);
    let cut_on_x = (3.0 * leg, 2.0 * leg);
    let at =
        |(above, below): (f64, f64), want: (f64, f64)| near(above, want.0) && near(below, want.1);
    let inserted = split_volumes(&mut session, split, tol);
    assert!(
        at(inserted, cut_on_y),
        "inserted on the wall at y = 10 mm: {inserted:?}"
    );
    let x_ray = common::along_x(-1.0, 0.015, 0.5 * L_HEIGHT);
    let drawn = common::displayed_face_at(&session, &common::plate_index(&session), &x_ray);
    assert_ne!(
        drawn.node, block,
        "at the document's end the wall is drawn on what the split made"
    );

    let mut tools = Tools::new();
    tools.open_repick(
        viewer::combine::RepickTool::aimed(
            session.committed_doc(),
            split,
            OperandSlot::Tool,
            session.tol(),
        )
        .expect("a split's plane re-picks"),
    );
    common::stand_as_the_tool_does(&mut session, &tools);
    let x_wall = common::displayed_face_at(&session, &common::plate_index(&session), &x_ray);
    assert_eq!(
        x_wall.node, block,
        "standing before the split, the wall is the block's"
    );
    let declined = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Face(x_wall))],
    );
    assert!(
        declined.is_empty(),
        "the face is taken as the plane: {declined:?}"
    );
    let op = tools
        .repick()
        .expect("the re-pick tool is open")
        .op(session.committed_doc(), session.evaluation())
        .expect("a plane is held");
    assert!(
        tools.commits_open_tool(&op),
        "the re-pick is the tool's edit"
    );
    let steps = session.history().len();
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        matches!(
            &outcome.committed[..],
            [DocEdit::SetParam {
                node,
                slot: SlotId::Operand(OperandSlot::Tool),
                value: pncad::document::SlotValue::Read(_),
                ..
            }] if *node == split
        ),
        "one write of the split's tool slot: {:?}",
        outcome.committed
    );
    assert_eq!(session.history().len(), steps + 1, "one history step");
    tools.close();
    common::stand_as_the_tool_does(&mut session, &tools);
    let moved = split_volumes(&mut session, split, tol);
    assert!(
        at(moved, cut_on_x),
        "the cut is on the wall at x = 10 mm: {moved:?}"
    );

    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    let back = split_volumes(&mut session, split, tol);
    assert!(at(back, cut_on_y), "one undo puts the cut back: {back:?}");
    let redone = session.perform(SessionOp::Redo);
    assert!(redone.refusal.is_none(), "{:?}", redone.refusal);
    let again = split_volumes(&mut session, split, tol);
    assert!(at(again, cut_on_x), "one redo moves it again: {again:?}");
}

/// **The picture a re-pick stands before is drawn and picked with its
/// covers**: [`two_boxes`]' `b` split as `S`, the union `U` of `a` and `S`'s upper
/// half, and `U` split as `S3`. Standing before `S3`, `U` is drawn,
/// and `S` only where `U` does not read it — its lower half — exactly as
/// `world::Picture::before` draws it. So a pick on `U`'s top above
/// `S`'s upper half names the union, not an ambiguity of `U` and that
/// half drawn twice; a pick under it names `S`'s lower half, and the
/// target re-picked onto it lands in one step.
///
/// Red if the stand-before draws a node it shows whole (`S`'s upper
/// half under the union): the drawings differ from the picture's, and
/// the pick from above comes back ambiguous or names the half.
#[test]
fn a_re_pick_stands_before_its_node_with_each_upstream_bodys_covers() {
    let tol = Tol::witness();
    // `two_boxes` less its world copies, which draw `b` again where it
    // stands.
    let mut session = session(tol);
    let a = common::xy_box_in(&mut session, A);
    let raw_b = common::xy_box_in(&mut session, B);
    let b = common::moved_to(&mut session, raw_b, OFFSET);
    let home = session
        .committed_doc()
        .node_space(a)
        .expect("a is in a space");
    common::into_space(&mut session, b, home);
    let plane = common::cut_across(&session, b, 0.003);
    let s = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: b.into(),
            plane,
        },
    );
    let half = |h: SplitHalf| BodyRead::plain(Operand::output(s, h.port()));
    let u = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![a.into(), half(SplitHalf::Above)]),
            relates: Vec::new(),
        },
    );
    let plane = common::cut_across(&session, u, 0.004);
    let s3 = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: u.into(),
            plane,
        },
    );
    session.pump();
    let mut tools = Tools::new();
    tools.open_repick(
        viewer::combine::RepickTool::aimed(
            session.committed_doc(),
            s3,
            OperandSlot::Target,
            session.tol(),
        )
        .expect("a split's target re-picks"),
    );
    common::stand_as_the_tool_does(&mut session, &tools);

    let (doc, eval) = session.landed_pair().expect("landed");
    let before = viewer::world::Picture::before(
        doc,
        &viewer::world::RunStanding::of(eval),
        &BTreeSet::from([s3]),
    );
    let view = session.display_view();
    assert_eq!(
        view.shown_drawn, before.drawn,
        "the drawn picture is the one before the split, covers and all"
    );
    assert!(
        view.hidden_drawn.is_empty(),
        "nothing hidden: {:?}",
        view.hidden_drawn
    );
    let drawn_s: Vec<_> = before
        .drawn
        .iter()
        .filter(|drawn| drawn.node == s)
        .collect();
    assert!(
        matches!(
            &drawn_s[..],
            [viewer::world::Drawn { covers: viewer::world::Covers::AllBut(read), .. }]
                if !read.is_empty()
        ),
        "the split is drawn less the half the union reads: {drawn_s:?}"
    );

    let index = common::plate_index(&session);
    // Over `b`'s overhang past `a`: the union's top, `S`'s upper half
    // inside it.
    let (x, y) = (0.03, 0.002);
    let top = common::displayed_face_at(&session, &index, &common::down_at(x, y));
    assert_eq!(top.node, u, "from above, the union: {top:?}");
    let under = common::displayed_face_at(&session, &index, &common::up_at(x, y));
    assert_eq!(
        under.node, s,
        "from below, the split's lower half: {under:?}"
    );

    let declined = tools.feed(
        session.committed_doc(),
        Ok(&index),
        &[SessionOp::Select(Selection::Face(under))],
    );
    assert!(declined.is_empty(), "the half is taken: {declined:?}");
    let op = tools
        .repick()
        .expect("the re-pick tool is open")
        .op(session.committed_doc(), session.evaluation())
        .expect("a body is held");
    let steps = session.history().len();
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(session.history().len(), steps + 1, "one history step");
    let reads: Vec<_> = session
        .committed_doc()
        .operand_reads(s3)
        .into_iter()
        .filter(|read| read.seat == OperandSlot::Target)
        .flat_map(|read| read.reaches)
        .collect();
    assert_eq!(reads, [s], "the target reads the split");
    // `S`'s lower half is 2 mm of `b`'s 6 (z from 2 to 5 mm, less the
    // millimetre above the cut at 4 mm): the cut is now through it.
    let (above, below) = split_volumes(&mut session, s3, tol);
    let slab = B[0] * B[1];
    assert!(
        near(above, slab * 0.001) && near(below, slab * 0.002),
        "the split cuts the lower half: {above} over {below}"
    );
}

/// **A re-pick the slot door refuses is refused in its words, and
/// records nothing**: a live split's plane re-picked onto a plane read
/// in another body's space refuses `EditError::SpaceMismatch`, as the
/// insert refuses it, and the history is where it was; a body seat
/// re-picked onto a profile refuses by kind, as the split tool's target
/// does (`Refusal::WrongNodeKind`).
#[test]
fn a_refused_re_pick_says_the_doors_refusal_and_records_nothing() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let cut = 0.004;
    let plane = common::cut_across(&session, body, cut);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let steps = session.history().len();
    // A face of what the split made, as the picture draws it at the
    // document's end, reads the split itself: the door refuses the
    // cycle, which is why the tool stands the picture before the node.
    session.pump();
    let drawn = common::displayed_face_at(
        &session,
        &common::plate_index(&session),
        &common::down_at(0.0, 0.0),
    );
    let refused = session.perform(SessionOp::Repick {
        node: split,
        slot: OperandSlot::Tool,
        pick: viewer::session::Repicked::Plane(viewer::session::ToolPlane::Face(drawn)),
    });
    assert!(
        matches!(
            refused.refusal.as_ref(),
            Some(Refusal::Edit(error)) if matches!(**error, EditError::WouldCycle { .. })
        ),
        "a face of the split's own result: {:?}",
        refused.refusal
    );
    assert_eq!(session.history().len(), steps, "a refusal records nothing");
    let other = common::xy_box_in(&mut session, A);
    let profile = common::rectangle_in(&mut session, 0.01, 0.01);
    let steps = session.history().len();
    let refused = session.perform(SessionOp::Repick {
        node: split,
        slot: OperandSlot::Tool,
        pick: viewer::session::Repicked::Plane(common::cut_across(&session, other, cut)),
    });
    assert!(
        matches!(
            refused.refusal.as_ref(),
            Some(Refusal::Edit(error)) if matches!(**error, EditError::SpaceMismatch { .. })
        ),
        "a plane in another space: {:?}",
        refused.refusal
    );
    let refused = session.perform(SessionOp::Repick {
        node: split,
        slot: OperandSlot::Target,
        pick: viewer::session::Repicked::Read(BodyRead::plain(Operand::from(profile))),
    });
    assert!(
        matches!(
            &refused.refusal,
            Some(Refusal::WrongNodeKind { node, wanted: NodeKindWanted::Body, each: None })
                if node.id() == profile
        ),
        "a profile at the target: {:?}",
        refused.refusal
    );
    assert_eq!(session.history().len(), steps, "a refusal records nothing");
}

/// **A split's plane re-picks onto a datum**, read through its `xy` as a
/// split's insert reads one: the cut moves onto it in one step, the tool
/// opens on it afterwards, and one Undo puts the cut back. A datum in
/// another space is declined at the pick, in the words the commit is
/// refused in, holding nothing.
///
/// Red if the pick is refused by kind, which is the frame read without
/// its role.
#[test]
fn a_splits_plane_re_picks_onto_a_datum() {
    let aimed = aimed_tools();
    let mut tools = Tools::new();
    tools.open_repick(aimed.repick.clone());
    assert_eq!(
        tools.pick_kinds(),
        viewer::pickindex::PickKinds::FacesAndDatums,
        "what the split tool takes for its plane"
    );
    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, A);
    let plane = common::cut_across(&session, block, 0.005);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: block.into(),
            plane,
        },
    );
    let home = session
        .committed_doc()
        .node_space(block)
        .expect("the block's space");
    let mut datum_in = |space| {
        let seat = None;
        session_insert(&mut session, SessionOp::AddDatum { space, seat })
    };
    let (elsewhere, datum) = (datum_in(pncad::document::VarId::WORLD), datum_in(home));
    let raised = common::placed_with(&mut session, datum, &common::slides([0.0, 0.0, 0.004]));
    let raised = session.perform(raised);
    assert!(raised.refusal.is_none(), "{:?}", raised.refusal);
    let opened = |session: &DocSession| {
        viewer::combine::RepickTool::aimed(
            session.committed_doc(),
            split,
            OperandSlot::Tool,
            session.tol(),
        )
        .expect("a split's plane re-picks")
    };
    let feed = |tools: &mut Tools, session: &DocSession, datum| {
        tools.feed(
            session.committed_doc(),
            Err(viewer::pickcache::NotIndexed::Absent),
            &[SessionOp::Select(Selection::Node(datum))],
        )
    };
    let xy = |session: &DocSession, datum| {
        let frame = session.committed_doc().output(datum, 0).expect("a frame");
        viewer::session::Repicked::Plane(viewer::session::ToolPlane::Read(
            pncad::document::pose::RoleRead::through(
                Operand::Var(frame),
                pncad::document::pose::PoseRole::Xy,
            ),
        ))
    };

    // One of another space, declined.
    tools.open_repick(opened(&session));
    let notices = feed(&mut tools, &session, elsewhere);
    let [viewer::tools::ToolNotice::Repick(viewer::combine::RepickEvent::Refused(refusal), _)] =
        &notices[..]
    else {
        panic!("one notice, the door's refusal: {notices:?}")
    };
    assert!(
        matches!(**refusal, EditError::SpaceMismatch { .. }),
        "{refusal:?}"
    );
    let op = |tools: &Tools, session: &DocSession| {
        let tool = tools.repick().expect("still open");
        tool.op(session.committed_doc(), session.evaluation())
    };
    assert!(op(&tools, &session).is_err(), "nothing is held");
    let steps = session.history().len();
    let pick = xy(&session, elsewhere);
    let committed = session.perform(SessionOp::Repick {
        node: split,
        slot: OperandSlot::Tool,
        pick,
    });
    let Some(Refusal::Edit(door)) = committed.refusal.as_ref() else {
        panic!("the door refuses the commit: {:?}", committed.refusal)
    };
    assert_eq!(**refusal, **door, "the tool declines in the door's words");
    assert_eq!(session.history().len(), steps, "a refusal records nothing");

    // One of the block's own.
    let was = split_volumes(&mut session, split, tol);
    let said = feed(&mut tools, &session, datum);
    assert!(said.is_empty(), "the datum is taken: {said:?}");
    let commit = op(&tools, &session).expect("a plane is held");
    assert!(
        matches!(&commit, SessionOp::Repick { pick, .. } if *pick == xy(&session, datum)),
        "{commit:?}"
    );
    let outcome = session.perform(commit);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(session.history().len(), steps + 1, "one history step");
    let (above, below) = split_volumes(&mut session, split, tol);
    let base = A[0] * A[1];
    assert!(
        near(below, base * 0.004) && near(above, base * (A[2] - 0.004)),
        "cut at the datum: {above} / {below}"
    );
    tools.open_repick(opened(&session).reading(session.committed_doc(), session.evaluation()));
    assert_eq!(
        op(&tools, &session),
        Err(viewer::seats::SeatError::AsRead),
        "it opens on the datum it reads"
    );
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert_eq!(split_volumes(&mut session, split, tol), was);
}

/// **A body seat re-picks between a plain body and a member of a
/// family**, the read and as many indices as it has written whole: a
/// split's target moves from the box to member 1 of its pattern and back.
///
/// Red if the seat keeps the count of indices it had: the door refuses
/// each of the two writes.
#[test]
fn a_body_seat_re_picks_between_a_body_and_a_member() {
    let tol = Tol::witness();
    let (mut session, body, pattern) = box_and_pattern(tol);
    let plane = common::cut_across(&session, body, 0.004);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let own = |session: &DocSession, node| session.committed_doc().output(node, 0);
    for (read, family) in [(member(pattern, 1), pattern), (body.into(), body)] {
        let indices = read.at.len();
        let steps = session.history().len();
        let outcome = session.perform(SessionOp::Repick {
            node: split,
            slot: OperandSlot::Target,
            pick: viewer::session::Repicked::Read(read),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        assert_eq!(session.history().len(), steps + 1, "one history step");
        let held = (session.committed_doc().node(split))
            .and_then(|node| node.body_read(OperandSlot::Target))
            .expect("the target");
        assert_eq!(held.at.len(), indices);
        assert_eq!(Some(held.read), own(&session, family));
        let (above, below) = split_volumes(&mut session, split, tol);
        assert!(near(above + below, A[0] * A[1] * A[2]), "{above} / {below}");
    }
}

/// **A row's default spacing is the clearing step rounded up to a round
/// figure in the working unit** (`combine::row_spacing`): at least the
/// step, so the copies still clear, and one significant figure in the
/// unit the person works in, as a blend's default size is.
///
/// Red if the spacing is written as the raw measure, rounded down, or
/// rounded in another unit than the working one.
#[test]
fn a_rows_default_spacing_is_its_step_clear_of_rounded_up() {
    use pncad::quantity::{CM, IN, M, MM};
    let doc = Doc::<ProfileProgram>::empty_derived("row-spacing", Tol::witness());
    let at = |clears: f64, unit| {
        doc.unparse(&viewer::combine::row_spacing(clears, unit).expect("a finite step"))
    };
    let clears = 0.051_790_071_130_842_12;
    assert_eq!(
        [
            at(clears, MM),
            at(clears, CM),
            at(clears, M),
            at(clears, IN)
        ],
        ["60 mm", "6 cm", "0.06 m", "3 in"],
        "rounded up, at one significant figure in the working unit"
    );
    assert_eq!(at(0.05, MM), "50 mm", "a round step stays as it is");
    // A step just past a round figure goes to the next one: the round
    // figure would read back below it.
    for (clears, unit, want) in [
        (3.000_000_000_000_000_3e-4, MM, "0.4 mm"),
        (0.0762_f64.next_up(), IN, "4 in"),
        // `3 in` is the float nearest 0.0762 m, so that step is round.
        (0.0762, IN, "3 in"),
    ] {
        let spacing = viewer::combine::row_spacing(clears, unit).expect("a positive step");
        assert_eq!(doc.unparse(&spacing), want, "{clears} m in {unit:?}");
        assert!(
            spacing.literal_value().expect("a written length") >= clears,
            "{clears} m: never below the step"
        );
    }
    for clears in [0.0, -0.01, f64::NAN] {
        assert!(
            matches!(
                viewer::combine::row_spacing(clears, MM),
                Err(viewer::combine::RowSpacingFault::NotPositive { .. })
            ),
            "{clears} m is no step to space a row by"
        );
    }
}

/// **A split half splits** (`work/doors/a-split-half-cannot-be-split.md`):
/// the block split at half its height, its lower half split again at a
/// quarter, each side of the second split a quarter of the block. The
/// plane is the block's start cap slid up, which the half, in the
/// block's space, is cut along.
///
/// Red if a split refuses a half for a target, or reads the whole
/// split's value where the seat names one half.
#[test]
fn a_split_half_splits() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let plane = common::cut_across(&session, body, A[2] / 2.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let plane = common::cut_across(&session, body, A[2] / 4.0);
    let again = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: Operand::output(split, SplitHalf::Below.port()),
            plane,
        },
    );
    let quarter = A.iter().product::<f64>() / 4.0;
    let (above, below) = split_volumes(&mut session, again, tol);
    assert!(
        near(above, quarter) && near(below, quarter),
        "the lower half cut in two quarters: {above} / {below}"
    );
}

/// A split's OUTPUT is two bodies, so it is not a body seat's pick —
/// the door says so rather than letting the operand mismatch surface
/// after the edit lands. A family is not refused: a reader of it is
/// evaluated once per member, and a union's member seat reads it
/// whole.
#[test]
fn several_bodies_are_not_one_body_at_a_seat() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let plane = common::cut_across(&session, body, 0.004);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    {
        let wrong = split;
        for op in [
            SessionOp::AddBoolean {
                spec: BooleanSpec::Union(vec![wrong.into(), body.into()]),
                relates: Vec::new(),
            },
            SessionOp::place_where_it_stands(session.committed_doc(), wrong.into())
                .expect("a body in a space"),
            SessionOp::AddSplit {
                target: wrong.into(),
                plane: common::cut_across(&session, wrong, 0.004),
            },
        ] {
            let refused = session.perform(op);
            assert!(
                matches!(
                    &refused.refusal,
                    Some(Refusal::WrongNodeKind { node, wanted: NodeKindWanted::Body, each: None })
                        if node.id() == wrong
                ),
                "{:?}",
                refused.refusal
            );
        }
    }
}

/// **The Place tool places a body rigidly**: on a body nothing
/// places, Place with no mate, into the body's own space, and the editor
/// on the placement it made; the slides and the spin about `z` typed on
/// its value rows, the copy stands at the frame they make, and the
/// values are slots the property panel then owns.
#[test]
fn the_place_tool_places_a_body_with_values() {
    use pncad::document::{Coord, TargetAxis};
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let mut values = vec![(
        Coord::Spin(Some(TargetAxis::Z)),
        ang(core::f64::consts::FRAC_PI_2),
    )];
    values.extend(common::slides(OFFSET));
    let op = common::placed_with(&mut session, body, &values);
    let SessionOp::SetBundle {
        placement: placed,
        constraints,
        ..
    } = &op
    else {
        panic!("the editor on the placement Place made writes its bundle: {op:?}")
    };
    let placed = *placed;
    assert!(
        constraints.iter().all(|c| c.mate().is_none()),
        "no mate: {op:?}"
    );
    let doc = session.committed_doc();
    assert!(
        matches!(doc.node(placed), Some(Node::Place { source, target, .. })
            if Some(doc.through_sources(source.read).read) == doc.read_of_node(body)
                && Some(*target) == doc.operand_space(&body.into())),
        "Place placed the body into its own space"
    );
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    // A rigid placement preserves the volume, and the copy stands at
    // the frame the typed numbers make, in its body's own space.
    assert_volume(&mut session, placed, A[0] * A[1] * A[2], tol);
    let doc = session.committed_doc();
    assert!(
        matches!(doc.node(placed), Some(Node::Place { .. })),
        "the transform is a placement"
    );
    let want = pncad::document::rotate_then_translate(
        [0.0, 0.0, 1.0],
        core::f64::consts::FRAC_PI_2,
        OFFSET,
        common::band(),
    )
    .expect("a rotation axis with a direction");
    let poses = pncad::document::solve_document(
        doc,
        &pncad::document::EvalOptions::default(),
        &pncad::document::CancelToken::new(),
        tol,
    );
    let at = poses
        .relative(placed)
        .expect("the copy stands in its body's space");
    let close = |a: f64, b: f64| (a - b).abs() <= 1.0e-12;
    assert!(
        at.origin()
            .to_array()
            .iter()
            .zip(want.origin().to_array())
            .all(|(a, b)| close(*a, b))
            && at
                .linear()
                .to_cols_array()
                .iter()
                .flatten()
                .zip(want.linear().to_cols_array().iter().flatten())
                .all(|(a, b)| close(*a, *b)),
        "the copy stands at {at:?}, not {want:?}"
    );
    // Its values are the placement's slots: the spin about the space's
    // `z` the rotation axis names, and the three slides.
    for (coord, dim) in [
        (
            pncad::document::Coord::Spin(Some(pncad::document::TargetAxis::Z)),
            Dimension::Angle,
        ),
        (
            pncad::document::Coord::slide(pncad::document::TargetAxis::X),
            Dimension::Length,
        ),
        (
            pncad::document::Coord::slide(pncad::document::TargetAxis::Y),
            Dimension::Length,
        ),
        (
            pncad::document::Coord::slide(pncad::document::TargetAxis::Z),
            Dimension::Length,
        ),
    ] {
        let slot = crate::fixture::value_slot(doc, placed, coord);
        let expr = doc
            .slot_expansion(placed, slot)
            .expect("the value slot is there");
        assert_eq!(expr.dim(), dim, "{coord:?}");
    }

    // A non-finite field never reaches the document, and now cannot
    // reach the OP either: the literal door refuses it where the
    // expression is built, so the op has no spelling for it.
    assert!(matches!(
        Formula::literal(f64::NAN, Dimension::Length),
        Err(DimensionError::NonFiniteLiteral)
    ));

    // What a value row still refuses is a wrong-DIMENSION quantity —
    // an angle where a slide belongs — typed, before the draft holds it.
    assert!(matches!(
        viewer::placement::typed_value(
            session.committed_doc(),
            Coord::slide(TargetAxis::X),
            "turn/4"
        ),
        Err(viewer::placement::TypedValueError::Dimension {
            found: Dimension::Angle,
            ..
        })
    ));
}

/// **A graph pick opens the Place tool's placement editor**, with no
/// mate row and none focused: on a copy, that copy's placement, its
/// bundle as written; on a body picked as itself, Place —
/// whether nothing places it, one copy does, or two do — so a body shown
/// again beside its copy is placed a second time the way it was placed
/// the first.
#[test]
fn a_tree_pick_opens_the_place_tools_editor() {
    use viewer::placement::PlacementEditor;
    let tol = Tol::witness();
    let (mut session, a, _) = two_boxes(tol);
    let fresh = common::xy_box_in(&mut session, B);
    let doc = session.committed_doc().clone();
    let opened = |doc: &Doc<ProfileProgram>, node: RecipeNodeId| {
        let mut tools = Tools::new();
        tools.open(ToolKind::Place);
        let notices = tools.feed(
            doc,
            Err(viewer::pickcache::NotIndexed::Absent),
            &[SessionOp::Select(Selection::Node(node))],
        );
        (tools, notices)
    };
    let placed = |doc: &Doc<ProfileProgram>, body: RecipeNodeId| {
        let (mut tools, notices) = opened(doc, body);
        assert!(notices.is_empty(), "{notices:?}");
        let editor = tools.placement().expect("the editor is open");
        assert!(editor.door().is_none(), "no placement until Place lands");
        // A placed body's Place asks the shared source's name first.
        let place = tools.take_place(doc).or_else(|| {
            tools
                .placement_mut()?
                .place_named(pncad::document::VarName::from_static("bracket"))
        });
        assert_eq!(
            place,
            Some(common::place_named(doc, body, "bracket")),
            "a pick on {body:?} as itself asks for Place"
        );
    };

    placed(&doc, fresh);
    let copy = common::copy_of(&doc, a);
    let edit = PlacementEditor::edit(&doc, copy).expect("a copy is a placement");
    let (mut tools, notices) = opened(&doc, copy);
    assert!(notices.is_empty(), "{notices:?}");
    assert_eq!(
        tools.placement(),
        Some(&edit),
        "a pick on the copy opens its placement, its bundle as written"
    );
    assert_eq!(tools.take_place(&doc), None, "and asks for no Place");
    placed(&doc, a);
    // A second copy placed by hand reads a source of its own: a body two
    // sources read asks which one the Place shares.
    let (doc, _) = common::inserted(&doc, common::world_place(a.into()), tol);
    let (mut tools, notices) = opened(&doc, a);
    assert!(notices.is_empty(), "{notices:?}");
    assert_eq!(
        tools.take_place(&doc),
        None,
        "the Place waits on the choice"
    );
    assert!(
        matches!(
            tools.placement().and_then(PlacementEditor::asking),
            Some(viewer::placement::PlaceAsk::Source { sources, .. }) if sources.len() == 2
        ),
        "a button per source: {:?}",
        tools.placement().and_then(PlacementEditor::asking)
    );
}

/// **A graph pick on the Place tool opens no door on what is no body**,
/// typed: a profile is not placeable. A pattern's family opens the
/// pattern's placement, which the panel names as the pattern (the body
/// it reads, picked as itself, is a body and is placed), and a split
/// picked whole waits for the half that is the body, whose choice then
/// asks for that half's Place.
#[test]
fn a_tree_pick_refuses_what_is_no_body_opens_a_pattern_and_asks_a_split_for_its_half() {
    use viewer::placement::PlacementEvent;
    use viewer::tools::ToolNotice;
    let tol = Tol::witness();
    let mut session = session(tol);
    let (profile, body) = common::box_in(&mut session, A);
    let plane = common::cut_across(&session, body, A[2] / 2.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let patterned = common::xy_box_in(&mut session, B);
    let family = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: patterned.into(),
            count: 3,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(B[0] * 2.0),
            },
        },
    );
    let doc = session.committed_doc().clone();
    let picked = |node: RecipeNodeId| {
        let mut tools = Tools::new();
        tools.open(ToolKind::Place);
        let notices = tools.feed(
            &doc,
            Err(viewer::pickcache::NotIndexed::Absent),
            &[SessionOp::Select(Selection::Node(node))],
        );
        (tools, notices)
    };

    let (tools, notices) = picked(profile);
    assert!(
        matches!(&notices[..], [ToolNotice::Place(PlacementEvent::NotPlaceable { node })] if node.id() == profile),
        "a profile: {notices:?}"
    );
    assert_eq!(tools.open_kind(), Some(ToolKind::Place));

    let (tools, notices) = picked(family);
    assert!(notices.is_empty(), "{notices:?}");
    let editor = tools.placement().expect("the editor is open");
    assert_eq!(
        editor.door().map(|door| door.placement),
        Some(family),
        "the family opens the pattern's placement"
    );
    let prompt = editor.prompt(&doc);
    assert!(
        prompt.starts_with("editing the pattern of Extrude: ")
            && prompt.contains(": 3 members, its values read "),
        "the panel names it as the pattern: {prompt}"
    );
    // The body the pattern reads, picked as itself, is a body: Place.
    let (mut tools, notices) = picked(patterned);
    assert!(notices.is_empty(), "{notices:?}");
    // The pattern places the body through a source of its own: placing it
    // again shares that source, named first.
    let place = tools.take_place(&doc).or_else(|| {
        tools
            .placement_mut()?
            .place_named(pncad::document::VarName::from_static("bracket"))
    });
    assert_eq!(
        place,
        Some(common::place_named(
            session.committed_doc(),
            patterned,
            "bracket"
        )),
        "the patterned body picked as itself is placed"
    );

    let (mut tools, notices) = picked(split);
    assert!(notices.is_empty(), "{notices:?}");
    assert_eq!(
        tools
            .placement()
            .and_then(|tool| tool.awaiting_half())
            .map(|s| s.id()),
        Some(split),
        "the split waits for its half"
    );
    let notices = tools.place_half(&doc, SplitHalf::Below);
    assert!(notices.is_empty(), "{notices:?}");
    assert_eq!(
        tools.take_place(&doc),
        Some(
            SessionOp::place_where_it_stands(
                session.committed_doc(),
                Operand::output(split, SplitHalf::Below.port())
            )
            .expect("a body in a space")
        ),
        "the chosen half's Place"
    );
}

/// **A pattern's members are cleared together**
/// (`combine::step_clear_of`), so a pattern of it stands clear of it whole.
/// Red if the step clears one member, or the pattern is refused as no body.
#[test]
fn a_patterns_step_clears_all_of_it() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let pattern = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
    );
    session.pump();
    let (doc, eval) = session.landed_pair().expect("the pattern landed");
    let step = |of: Operand| {
        viewer::combine::step_clear_of(doc, eval, &of, tol).expect("it has a width to clear")
    };
    let (alone, row) = (step(body.into()), step(pattern.into()));
    // Two boxes 50 mm apart: the row is one box and that step wide.
    let wide = A[0] + 0.05;
    assert!(alone > A[0] && alone < 0.05 + A[0], "one box: {alone}");
    assert!(
        row > wide && row < 1.5 * wide,
        "the row, {wide} wide: {row}"
    );
}

/// **∅ has no material to step clear of, and the step says so**
/// (`combine::step_clear_of`): `A ∖ A` is the empty value, which is
/// `StepClearFault::Empty`, worded as the empty value, never
/// `NotOneBody`'s "several bodies". Red if ∅ falls to the several-bodies
/// fault, or its sentence stops naming the empty value.
#[test]
fn the_empty_values_step_clear_says_it_is_the_empty_value() {
    use viewer::combine::StepClearFault;
    let tol = Tol::witness();
    let (mut session, a, _) = two_boxes(tol);
    let empty = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: a.into(),
                tool: vec![a.into()],
            },
            relates: Vec::new(),
        },
    );
    session.pump();
    let (doc, eval) = session.landed_pair().expect("the cut landed");
    let fault = viewer::combine::step_clear_of(doc, eval, &empty.into(), tol)
        .expect_err("∅ is no body to step clear of");
    assert!(
        matches!(&fault, StepClearFault::Empty { .. }),
        "∅ is its own fault: {fault:?}"
    );
    let said = fault.to_string();
    assert!(
        said.contains("is the empty value") && !said.contains("several bodies"),
        "the fault says ∅, not several bodies: {said}"
    );
}

/// The pattern door declares an index of the count it was handed, and
/// both rules author what they say: a row a placement with no mate, a
/// ring one with one ([`pncad::pattern::recognise`]).
#[test]
fn the_pattern_door_declares_an_index_of_its_count() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let linear = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 3,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
    );
    // The count is the index's, an exact Count literal, and the rule is
    // the one the form offered.
    let count = common::family_count(session.committed_doc(), linear);
    assert_eq!(count.dim(), Dimension::Count);
    assert!(count.bit_eq(&Formula::count(3)));
    assert!(matches!(
        pncad::pattern::recognise(session.committed_doc(), linear),
        Some(pncad::pattern::Recognised::Linear { .. })
    ));
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    let instances = crate::fixture::gathered(eval, linear);
    assert_eq!(instances.len(), 3, "three members, unfused");

    // The circular rule's axis is one of the space's axes, or picked
    // geometry's; a flat face picked for a ring's axis has none, and
    // refuses typed.
    let circular = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 4,
            rule: PatternRuleSpec::Circular {
                axis: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Z),
                step: ang(core::f64::consts::FRAC_PI_2),
            },
        },
    );
    assert!(matches!(
        pncad::pattern::recognise(session.committed_doc(), circular),
        Some(pncad::pattern::Recognised::Circular { .. })
    ));
    let refused = session.perform(SessionOp::AddPattern {
        input: body.into(),
        count: 4,
        rule: PatternRuleSpec::Circular {
            axis: viewer::PatternDirection::Face(end_cap(session.committed_doc(), body)),
            step: ang(1.0),
        },
    });
    assert!(
        matches!(
            refused.refusal.as_ref(),
            Some(Refusal::Frame(fault)) if matches!(**fault, GestureFrameFault::NoHeading { .. })
        ),
        "{:?}",
        refused.refusal
    );
}

/// The end cap of the extrude `body`, as a viewport pick on it selects
/// it.
fn end_cap(doc: &editor_core::ProfileDoc, body: RecipeNodeId) -> viewer::session::FaceSelection {
    viewer::session::FaceSelection {
        name: pncad::prelude::StableName {
            kind: pncad::prelude::EntityKind::Face,
            node: body,
            path: vec![editor_core::test_support::cap_role(
                doc,
                body,
                pncad::select::CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: body,
        body: 0,
    }
}

/// The end cap of a `body` no document here holds.
fn unminted_end_cap(body: RecipeNodeId) -> viewer::session::FaceSelection {
    viewer::session::FaceSelection {
        name: pncad::prelude::StableName {
            kind: pncad::prelude::EntityKind::Face,
            node: body,
            path: vec![editor_core::test_support::synthetic_cap(
                pncad::select::CapEnd::End,
            )],
        },
        node: body,
        body: 0,
    }
}

/// Each member's offset from member 0 of the family `pattern`
/// evaluated to, in the space the family stands in.
fn member_offsets(session: &mut DocSession, pattern: RecipeNodeId) -> Vec<[f64; 3]> {
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    let instances = crate::fixture::gathered(eval, pattern);
    let instances = common::every_body(&instances);
    instances
        .iter()
        .map(|member| {
            instances[0]
                .relative(member)
                .expect("members of one space relate")
                .map_or([0.0; 3], |motion| {
                    let o = motion.origin();
                    [o.x, o.y, o.z]
                })
        })
        .collect()
}

/// A row of `count` members of a fresh block, stepped `spacing` along
/// the target axis `along`, and the session holding it; `declare` names
/// a length variable declared first, at 50 mm, for `spacing` to read.
fn a_row(
    along: pncad::document::TargetAxis,
    declare: Option<&str>,
    spacing: Formula,
    count: i64,
) -> (DocSession, RecipeNodeId) {
    let mut session = session(Tol::witness());
    let body = common::xy_box_in(&mut session, A);
    if let Some(name) = declare {
        let declared = session.perform(SessionOp::DeclareVar {
            name: pncad::document::VarName::new(name).expect("a name"),
            value: pncad::document::FreeVar::continuous(Dimension::Length, 0.05),
        });
        assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    }
    let row = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(along),
                spacing,
            },
        },
    );
    (session, row)
}

/// Whether member `k` of the row `row` stands `k·pitch` from member 0
/// along the unit of `typed`, for every `k`; the message names the
/// first that does not.
fn stepped(session: &mut DocSession, row: RecipeNodeId, typed: [f64; 3], pitch: f64) {
    let norm = typed.iter().map(|c| c * c).sum::<f64>().sqrt();
    for (k, got) in (0u32..).zip(member_offsets(session, row)) {
        let want = typed.map(|c| c / norm * pitch * f64::from(k));
        assert!(
            got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-12),
            "direction {typed:?}, pitch {pitch}: member {k} stands at {got:?}, not {want:?}"
        );
    }
}

/// **A row along an axis steps its spacing, and its pitch reads the
/// variable it was typed as**: member `k` stands `k·pitch` along `x`,
/// and still does after `pitch` is set again.
#[test]
fn a_row_along_an_axis_steps_its_spacing_and_reads_its_variable() {
    use pncad::document::TargetAxis;
    let (mut session, row) = a_row(TargetAxis::X, None, len(0.05), 3);
    assert_eq!(member_offsets(&mut session, row).len(), 3, "three members");
    stepped(&mut session, row, [1.0, 0.0, 0.0], 0.05);

    let pitch_name = pncad::document::VarName::new("pitch").expect("a name");
    let (mut session, row) = a_row(
        TargetAxis::X,
        Some("pitch"),
        Formula::named(pitch_name, Dimension::Length),
        2,
    );
    let pitch = common::var_of(session.committed_doc(), "pitch");
    for at in [0.05, 0.08] {
        let moved = session.perform(SessionOp::SetVariable {
            var: pitch,
            value: viewer::props::SlotValue::Continuous(at),
        });
        assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
        stepped(&mut session, row, [1.0, 0.0, 0.0], at);
    }
}

/// A session over a prism `HEIGHT` tall on the parallelogram with a side
/// along `x` and a side along `(lean, 1)`, with `lean` a free length
/// variable in millimetres-per-millimetre (the side's top corner is
/// `lean` along `x` per unit up `y`), and the prism.
fn slanted_prism(lean: f64) -> (DocSession, RecipeNodeId) {
    use pncad::document::{Formula, LoopProgram, ProgramStep, ProgramTarget};
    const SIDE: f64 = 0.01;
    const HEIGHT: f64 = 0.004;
    let tol = Tol::witness();
    let mut session = session(tol);
    let declared = session.perform(SessionOp::DeclareVar {
        name: pncad::document::VarName::new("lean").expect("a name"),
        value: pncad::document::FreeVar::continuous(Dimension::Length, lean * SIDE),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    let lean_by = || {
        Formula::named(
            pncad::document::VarName::new("lean").expect("a name"),
            Dimension::Length,
        )
    };
    let at = |x: Formula, y: f64| ProgramTarget::Point([x, len(y)]);
    let plus = |a: f64| Formula::add(len(a), lean_by()).expect("two lengths");
    let outline = LoopProgram::Chain(vec![
        ProgramStep::Start(common::len2([0.0, 0.0])),
        ProgramStep::LineTo(at(len(SIDE), 0.0)),
        ProgramStep::LineTo(at(plus(SIDE), SIDE)),
        ProgramStep::LineTo(at(plus(0.0), SIDE)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![outline.into()],
        },
    );
    let prism = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(HEIGHT),
        },
    );
    (session, prism)
}

/// **The prism's straight edge running along `dir`**, as a viewport
/// pick on it selects it ([`edge_where`]).
fn edge_along(
    session: &mut DocSession,
    prism: RecipeNodeId,
    dir: [f64; 3],
) -> viewer::session::EdgeSelection {
    edge_where(session, prism, pncad::select::CurveKind::Line, dir, |_| {
        true
    })
}

/// A row of three of the prism, stepped 50 mm along its edge `edge`.
fn row_along(
    session: &mut DocSession,
    prism: RecipeNodeId,
    edge: viewer::session::EdgeSelection,
) -> RecipeNodeId {
    session_insert(
        session,
        SessionOp::AddPattern {
            input: prism.into(),
            count: 3,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Edge(edge),
                spacing: len(0.05),
            },
        },
    )
}

/// **A row steps its spacing along its direction, whatever the
/// direction**: picked as a prism's edge along `(1, 1, 0)`, member `k`
/// stands `k·spacing` along the unit direction, where a slide per
/// component stepped `spacing·√2`.
#[test]
fn a_row_steps_its_spacing_along_an_oblique_direction() {
    let (mut session, prism) = slanted_prism(1.0);
    let edge = edge_along(&mut session, prism, [1.0, 1.0, 0.0]);
    let row = row_along(&mut session, prism, edge);
    assert_eq!(member_offsets(&mut session, row).len(), 3, "three members");
    stepped(&mut session, row, [1.0, 1.0, 0.0], 0.05);
}

/// **A diagonal row follows the edge it was picked on when the edge is
/// edited**: the prism's slanted side re-leaned from `(1, 1)` to `(2, 1)`,
/// the row steps along the new side, its spacing unchanged.
#[test]
fn a_diagonal_row_follows_its_edited_edge() {
    let (mut session, prism) = slanted_prism(1.0);
    let edge = edge_along(&mut session, prism, [1.0, 1.0, 0.0]);
    let row = row_along(&mut session, prism, edge);
    stepped(&mut session, row, [1.0, 1.0, 0.0], 0.05);
    let lean = common::var_of(session.committed_doc(), "lean");
    let moved = session.perform(SessionOp::SetVariable {
        var: lean,
        value: viewer::props::SlotValue::Continuous(0.02),
    });
    assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
    stepped(&mut session, row, [2.0, 1.0, 0.0], 0.05);
}

/// **The edge of `node` the pick would select, as `keep` keeps one**:
/// the first of its edges whose carrier is of kind `kind`, runs along
/// `dir` and passes `keep`, read off the landed evaluation.
fn edge_where(
    session: &mut DocSession,
    node: RecipeNodeId,
    kind: pncad::select::CurveKind,
    dir: [f64; 3],
    keep: impl Fn(&pncad::select::Pose<f64>) -> bool,
) -> viewer::session::EdgeSelection {
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    let node = common::drawn_node(session.committed_doc(), node);
    let norm = dir.iter().map(|c| c * c).sum::<f64>().sqrt();
    let unit = dir.map(|c| c / norm);
    let name = pncad::select::all_edges(eval, node)
        .into_iter()
        .find(|name| {
            pncad::select::edge_carrier_kind(eval, node, name).is_ok_and(|k| k == kind)
                && pncad::select::edge_frame(eval, node, name).is_ok_and(|pose| {
                    let a = [pose.axis.x, pose.axis.y, pose.axis.z];
                    let n = a.iter().map(|c| c * c).sum::<f64>().sqrt();
                    let along: f64 = a.iter().zip(unit).map(|(c, u)| c / n * u).sum();
                    (along.abs() - 1.0).abs() < 1e-12 && keep(&pose)
                })
        })
        .unwrap_or_else(|| panic!("{node:?} has a {kind:?} edge along {dir:?}"));
    viewer::session::EdgeSelection {
        name,
        node,
        body: 0,
    }
}

/// Each member of the family `pattern`'s motion from member 0, as its
/// turn's columns and its origin, in the family's space.
fn member_motions(
    session: &mut DocSession,
    pattern: RecipeNodeId,
) -> Vec<pncad::geom_core::linalg::Affine3<f64>> {
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    let instances = crate::fixture::gathered(eval, pattern);
    let instances = common::every_body(&instances);
    instances
        .iter()
        .map(|member| {
            instances[0]
                .relative(member)
                .expect("members of one space relate")
                .map_or_else(pncad::geom_core::linalg::Affine3::identity, |m| {
                    m.to_affine()
                })
        })
        .collect()
}

/// **A ring about a tilted axis stands at one height along it**: the
/// prism ringed about its own slanted edge, along `(1, 1, 0)` and
/// missing the origin, turns each member about that line, so every
/// point of the prism keeps its height along the axis and its distance
/// from it — a ring, where a slide held on a target axis made a helix.
#[test]
fn a_ring_about_a_tilted_axis_stands_at_one_height() {
    let (mut session, prism) = slanted_prism(1.0);
    let edge = edge_where(
        &mut session,
        prism,
        pncad::select::CurveKind::Line,
        [1.0, 1.0, 0.0],
        |pose| {
            let o = pose.origin;
            (o.x - o.y).abs() > 1e-6
        },
    );
    let line = {
        let eval = session.evaluation().expect("the inline seam landed");
        pncad::select::edge_frame(eval, edge.node, &edge.name).expect("a line")
    };
    let ring = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: prism.into(),
            count: 4,
            rule: PatternRuleSpec::Circular {
                axis: viewer::PatternDirection::Edge(edge),
                step: ang(core::f64::consts::FRAC_PI_2),
            },
        },
    );
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let u = pncad::geom_core::linalg::Vec3::new(h, h, 0.0);
    let foot = line.origin;
    // A probe point of the prism off the axis: its corner at the origin.
    let p = pncad::geom_core::linalg::Point3::origin();
    let height = |q: pncad::geom_core::linalg::Point3<f64>| (q - foot).dot(u);
    let reach = |q: pncad::geom_core::linalg::Point3<f64>| {
        let d = q - foot;
        (d - u * d.dot(u)).norm()
    };
    let motions = member_motions(&mut session, ring);
    assert_eq!(motions.len(), 4, "four members");
    for (k, m) in motions.iter().enumerate() {
        let q = m.transform_point(p);
        assert!(
            (height(q) - height(p)).abs() < 1e-12,
            "member {k} stands {} along the axis, not {}",
            height(q),
            height(p)
        );
        assert!(
            (reach(q) - reach(p)).abs() < 1e-12,
            "member {k} stands {} from the axis, not {}",
            reach(q),
            reach(p)
        );
    }
    assert!(
        (motions[2].transform_point(p) - p).norm() > 1e-3,
        "the half-turned member moved: the probe is off the axis"
    );
}

/// **A bolt circle turns about another body's axis, with no mate**: a
/// bolt block beside a flange cylinder in its space, ringed about the
/// flange's round edge's axis — a spin about an axis read off the
/// flange — stands its members on a circle about the flange's centre.
#[test]
fn a_bolt_circle_turns_about_another_bodys_axis() {
    const CENTRE: [f64; 2] = [0.03, 0.01];
    let tol = Tol::witness();
    let mut session = session(tol);
    let flange_profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![common::circle_at(CENTRE, 0.02).into()],
        },
    );
    let flange = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile: flange_profile,
            distance: len(0.005),
        },
    );
    let raw_bolt = common::xy_box_in(&mut session, [0.002, 0.002, 0.008]);
    let space = session
        .committed_doc()
        .node_space(flange)
        .expect("the flange's space");
    // The bolt placed into the flange's space beside it, as written.
    let (doc, bolt) = common::inserted(
        session.committed_doc(),
        Node::place(
            pncad::document::BodyRead::plain(Operand::from(raw_bolt)),
            Operand::Var(space),
            pncad::document::Placed::unmated(common::slides([0.045, 0.01, 0.0])).bundle(),
        ),
        tol,
    );
    let mut session = crate::common::inline_without_door(doc, tol);
    let rim = edge_where(
        &mut session,
        flange,
        pncad::select::CurveKind::Circle,
        [0.0, 0.0, 1.0],
        |_| true,
    );
    let bolts = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: bolt.into(),
            count: 4,
            rule: PatternRuleSpec::Circular {
                axis: viewer::PatternDirection::Edge(rim),
                step: ang(core::f64::consts::FRAC_PI_2),
            },
        },
    );
    assert!(matches!(
        pncad::pattern::recognise(session.committed_doc(), bolts),
        Some(pncad::pattern::Recognised::Circular { .. })
    ));
    // Member 0's centre is the bolt's: 15 mm along x from the flange's.
    // A member's motion is from member 0 in the bolt's own coordinates,
    // which its placement slides to where it stands.
    let placed = pncad::geom_core::linalg::Vec3::new(0.045, 0.01, 0.0);
    let p = pncad::geom_core::linalg::Point3::new(0.0, 0.0, 0.004);
    let c = pncad::geom_core::linalg::Point3::new(CENTRE[0], CENTRE[1], 0.004);
    let quarter = |k: usize| {
        let (s, co) = (core::f64::consts::FRAC_PI_2 * k as f64).sin_cos();
        pncad::geom_core::linalg::Point3::new(c.x + 0.015 * co, c.y + 0.015 * s, c.z)
    };
    for (k, m) in member_motions(&mut session, bolts).iter().enumerate() {
        let q = m.transform_point(p) + placed;
        assert!(
            (q - quarter(k)).norm() < 1e-12,
            "bolt {k} stands at {q:?}, not {:?}",
            quarter(k)
        );
    }
}

/// **A ring of a moved body's copy reads its axis where the copy
/// stands**: the second block, moved by the Place tool and placed
/// into the world, ringed about its own vertical edge picked on the
/// world copy — the ring reads the copy it was picked on (Ev, PR 6353),
/// and the copy's axis in the copied block's own coordinates, those a
/// placement's values read its source in, so no mate reads a body the
/// placement does not copy.
#[test]
fn a_ring_of_a_moved_body_turns_about_its_picked_edge() {
    let (mut session, _, proto) = two_boxes(Tol::witness());
    let edge = edge_where(
        &mut session,
        proto,
        pncad::select::CurveKind::Line,
        [0.0, 0.0, 1.0],
        |_| true,
    );
    let edge_name = edge.name.clone();
    let copy = edge.node;
    let outcome = session.perform(SessionOp::AddPattern {
        input: copy.into(),
        count: 4,
        rule: PatternRuleSpec::Circular {
            axis: viewer::PatternDirection::Edge(edge),
            step: ang(core::f64::consts::FRAC_PI_2),
        },
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let ring = outcome.made.expect("the ring is made");
    // The picked line in the coordinates its members' motions are in:
    // the copied block's own, read off the block the copies copy.
    let mut raw = copy;
    while let Some(source) = viewer::world::copy_source(session.committed_doc(), raw, 0) {
        raw = source.operation;
    }
    let line = {
        let eval = session.evaluation().expect("the inline seam landed");
        pncad::select::edge_frame(eval, raw, &edge_name).expect("the picked edge's line")
    };
    let on_line = [line.origin, line.origin + line.axis];
    let motions = member_motions(&mut session, ring);
    assert_eq!(motions.len(), 4, "four members");
    for (k, m) in motions.iter().enumerate() {
        for p in on_line {
            assert!(
                (m.transform_point(p) - p).norm() < 1e-12,
                "member {k} keeps the picked line where it stands: {p:?}"
            );
        }
    }
    let centre = pncad::geom_core::linalg::Point3::origin();
    assert!(
        (motions[2].transform_point(centre) - centre).norm() > 1e-3,
        "the half-turned member moved: the block's centre is off the line"
    );
}

/// **The placement editor keeps a ring's slide along its axis on a
/// re-edit**: a ring of a cylinder about its own axis, written by the
/// pattern writer with one `Axis` mate and a slide along the mated
/// direction, opened in the editor, proposes the loaded slide along the
/// mated direction as it is, not a slide along a target axis, and drops
/// nothing.
#[test]
fn the_placement_editor_keeps_a_rings_mated_slide() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![common::circle_at([0.0, 0.0], 0.01).into()],
        },
    );
    let cylinder = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(0.005),
        },
    );
    session.pump();
    let doc = session.committed_doc().clone();
    let side = {
        let eval = session.evaluation().expect("the inline seam landed");
        pncad::select::all_faces(eval, cylinder)
            .into_iter()
            .find(|name| {
                pncad::select::face_carrier_kind(eval, cylinder, name)
                    .is_ok_and(|k| k == pncad::geom::SurfaceKind::Cylinder)
            })
            .expect("the cylinder has a round side")
    };
    let axis = pncad::document::Operand::Pose(Box::new(pncad::document::pose::PoseDef::Axis {
        of: pncad::document::Operand::select(pncad::document::Operand::Node(cylinder), vec![side]),
    }));
    let k = viewer::combine::fresh_index(&doc);
    let doc = pncad::document::apply(
        &doc,
        &pncad::pattern::index_decl(k.clone(), Formula::count(3), None),
        tol,
    )
    .expect("an index declares")
    .doc;
    let space = doc.node_space(cylinder).expect("the cylinder's space");
    let ring = pncad::pattern::circular_pattern(
        &doc,
        &k,
        pncad::document::BodyRead::plain(pncad::document::Operand::Node(cylinder)),
        pncad::document::Operand::Var(space),
        pncad::pattern::RingAxis::Mated {
            on: axis.clone(),
            to: axis,
            slide: len(0.002),
        },
        pncad::pattern::RingStep::Full(Formula::count(3)),
    )
    .expect("a ring");
    let (doc, ring) = common::inserted(&doc, ring, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    let draft = viewer::placement::PlacementEditor::edit(doc, ring)
        .expect("the ring is a placement")
        .proposal(doc, ev, tol)
        .expect("the loaded bundle proposes");
    let coords: Vec<pncad::document::Coord<pncad::document::Operand>> =
        draft.values.iter().map(|row| row.coord.clone()).collect();
    assert!(
        coords.contains(&pncad::document::Coord::SLIDE)
            && !coords
                .iter()
                .any(|c| matches!(c, pncad::document::Coord::Slide(Some(_)))),
        "the slide along the mated direction is kept as it is: {coords:?}"
    );
    assert!(
        draft.dropped.is_empty(),
        "nothing drops: {:?}",
        draft.dropped
    );
}

/// **A skewed grid is a parallelogram lattice**: two indices, each
/// stepping along one of the prism's two sides, `x` and `(1, 1, 0)`,
/// written by the pattern writer the gesture writes through, each
/// member the sum of its two steps.
#[test]
fn a_skewed_grid_steps_along_both_its_picked_sides() {
    let (mut session, prism) = slanted_prism(1.0);
    let edge = edge_along(&mut session, prism, [1.0, 1.0, 0.0]);
    let doc = session.committed_doc();
    let (body, name) = (
        pncad::document::Operand::output(edge.node, 0),
        edge.name.clone(),
    );
    let read = pncad::document::pose::RoleRead::plain(pncad::document::Operand::Pose(Box::new(
        pncad::document::pose::PoseDef::Axis {
            of: pncad::document::Operand::select(body, vec![name]),
        },
    )));
    let (i, j) = (
        pncad::document::VarName::new("i").expect("a name"),
        pncad::document::VarName::new("j").expect("a name"),
    );
    let mut doc = doc.clone();
    for (name, count, within) in [(&i, 2, None), (&j, 3, Some(&i))] {
        doc = pncad::document::apply(
            &doc,
            &pncad::pattern::index_decl(name.clone(), Formula::count(count), within),
            Tol::witness(),
        )
        .expect("an index declares")
        .doc;
    }
    let space = doc.node_space(prism).expect("the prism's space");
    let grid = pncad::pattern::grid(
        (
            &i,
            (
                pncad::pattern::RowDirection::Axis(pncad::document::TargetAxis::X),
                len(0.03),
            ),
        ),
        (&j, (pncad::pattern::RowDirection::Read(read), len(0.05))),
        pncad::document::BodyRead::plain(pncad::document::Operand::from(prism)),
        pncad::document::Operand::Var(space),
        Some(pncad::document::slides_across(&[
            pncad::geom_core::linalg::Vec3::new(1.0, 0.0, 0.0),
            pncad::geom_core::linalg::Vec3::new(1.0, 1.0, 0.0),
        ])),
    )
    .expect("length pitches");
    let (doc, grid) = common::inserted(&doc, grid, Tol::witness());
    // The grid's binder yields its copies (D10 `[repetition]`).
    let doc = {
        let binder = doc.var_named(i.as_str()).expect("the outer index");
        let copies = doc.output(grid, 0).expect("the grid's copies");
        pncad::document::apply(
            &doc,
            &pncad::pattern::yields_edit(binder, &[copies]),
            Tol::witness(),
        )
        .expect("the binder yields the grid")
        .doc
    };
    let mut session = DocSession::inline(doc, Tol::witness());
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    let members = crate::fixture::gathered(eval, grid);
    let members = common::every_body(&members);
    assert_eq!(members.len(), 6, "two by three members");
    let h = core::f64::consts::FRAC_1_SQRT_2;
    for (n, member) in members.iter().enumerate() {
        let (a, b) = ((n / 3) as f64, (n % 3) as f64);
        let want = [0.03 * a + 0.05 * b * h, 0.05 * b * h, 0.0];
        let o = members[0]
            .relative(member)
            .expect("members of one space relate")
            .map_or([0.0; 3], |m| {
                let o = m.origin();
                [o.x, o.y, o.z]
            });
        assert!(
            o.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-12),
            "member {n} stands at {o:?}, not {want:?}"
        );
    }
}

/// **The fused door is the affordance the boolean's refusal points
/// at**: the same form as the pattern door — same prototype, same
/// count, same rule — minting the family and a `Union` over it, ONE
/// body a boolean seat consumes where a family's several members are
/// refused.
#[test]
fn the_fused_door_mints_one_body_a_boolean_seat_takes() {
    let tol = Tol::witness();
    let (mut session, part, proto) = two_boxes(tol);
    let fused = session_insert(
        &mut session,
        SessionOp::AddFusedPattern {
            input: proto.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
    );
    // The union reads the family whole, and the family's count is the
    // index's.
    let Some(Node::Union {
        members: Bodies::Family(family),
    }) = session.committed_doc().node(fused)
    else {
        panic!("the fused door mints a union over the family");
    };
    let family = session
        .committed_doc()
        .operation_of(family.read)
        .expect("the family is a node");
    let count = common::family_count(session.committed_doc(), family);
    assert!(count.bit_eq(&Formula::count(2)));
    assert!(matches!(
        pncad::pattern::recognise(session.committed_doc(), family),
        Some(pncad::pattern::Recognised::Linear { .. })
    ));

    // ONE body out, and it is the union of the prototype at both
    // placements — where the same form's other door answers with two
    // separate members.
    session.pump();
    {
        let eval = session.evaluation().expect("the inline seam landed");
        let value = eval.value(fused).expect("the union evaluated");
        assert!(
            matches!(
                value.payload,
                ValuePayload::Boolean(BooleanValue::Body { .. })
            ),
            "a union of a family evaluates to one body, not to members"
        );
    }
    let vb = B[0] * B[1] * B[2];
    let fused_volume = body_volume(&mut session, fused, tol);
    assert!(
        near(fused_volume, 2.0 * vb),
        "two disjoint copies of the prototype: {fused_volume}"
    );

    // And the seat that refuses a family takes this: the fused group
    // merges into the part through the ordinary boolean door.
    let union = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![part.into(), fused.into()]),
            relates: Vec::new(),
        },
    );
    let va = A[0] * A[1] * A[2];
    let volume = body_volume(&mut session, union, tol);
    assert!(
        near(volume, va + 2.0 * vb - OVERLAP),
        "the part with the group fused into it: {volume}"
    );
}

/// **Overlapping copies fuse**: the union judges the pairs of members
/// that meet, so a step shorter than the prototype is wide builds one
/// body — the copies' hull along the step — exactly as the unfused
/// family over the same rule builds its members.
#[test]
fn overlapping_copies_fuse_into_one_body() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let proto = common::xy_box_in(&mut session, B);
    // A step shorter than the prototype is wide: every pair of copies
    // meets.
    let crowded = session_insert(
        &mut session,
        SessionOp::AddFusedPattern {
            input: proto.into(),
            count: 3,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(B[0] / 4.0),
            },
        },
    );
    let loose = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: proto.into(),
            count: 3,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(B[0] / 4.0),
            },
        },
    );
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    assert!(
        eval.built(loose).is_ok(),
        "the unfused family over the same rule evaluates"
    );
    let volume = body_volume(&mut session, crowded, tol);
    assert!(
        near(volume, 1.5 * B[0] * B[1] * B[2]),
        "three copies a quarter-width apart span one and a half widths: {volume}"
    );
}

/// **The new op round-trips**: authored, saved, reopened through the
/// session's own doors, the document is the same one bit for bit and
/// the same solid comes back out of it.
///
/// A `SessionOp` joins the REPLAY vocabulary, so this is the row that
/// says the file carries the fused node rather than only the session
/// that authored it.
#[test]
fn a_fused_pattern_round_trips_through_save_and_open() {
    let tol = Tol::witness();
    let mut authoring = session(tol);
    let proto = common::xy_box_in(&mut authoring, B);
    let fused = session_insert(
        &mut authoring,
        SessionOp::AddFusedPattern {
            input: proto.into(),
            count: 3,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
    );
    let volume = body_volume(&mut authoring, fused, tol);
    let authored = authoring.committed_doc().clone();

    let dir = common::tempdir("gauth4-placed-union");
    let path = dir.join("fused.pncad");
    assert!(
        authoring
            .perform(SessionOp::Save(path.clone()))
            .refusal
            .is_none(),
        "save"
    );
    // A FRESH session, so nothing of the authoring one is carried
    // into the answer.
    let mut reopened = session(tol);
    assert!(
        reopened.perform(SessionOp::Open(path)).refusal.is_none(),
        "open"
    );
    assert!(
        reopened.committed_doc().bit_eq(&authored),
        "the reopened document is the authored one, bit for bit"
    );
    let reloaded = body_volume(&mut reopened, fused, tol);
    assert_eq!(
        volume.to_bits(),
        reloaded.to_bits(),
        "same solid after reload"
    );
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **Undo then redo returns the document to the same state**, bit for
/// bit, with the fused node in it and its solid unchanged — the other
/// half of joining the replay vocabulary.
#[test]
fn undo_and_redo_walk_the_fused_pattern_out_and_back() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let proto = common::xy_box_in(&mut session, B);
    let before = session.committed_doc().clone();
    let states = session.history().len();
    let fused = session_insert(
        &mut session,
        SessionOp::AddFusedPattern {
            input: proto.into(),
            count: 3,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
    );
    let after = session.committed_doc().clone();
    let volume = body_volume(&mut session, fused, tol);
    assert_eq!(session.history().len(), states + 1, "one op, one state");

    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(
        session.committed_doc().node(fused).is_none(),
        "the undo took the fused node out"
    );
    assert!(
        session.committed_doc().bit_eq(&before),
        "and left the document it was inserted into, bit for bit"
    );
    assert!(session.perform(SessionOp::Redo).refusal.is_none());
    assert!(
        session.committed_doc().bit_eq(&after),
        "the redo puts back exactly what the op committed"
    );
    let again = body_volume(&mut session, fused, tol);
    assert_eq!(volume.to_bits(), again.to_bits(), "the same solid, redone");
    assert_eq!(
        session.history().len(),
        states + 1,
        "the walk destroyed nothing and minted nothing"
    );
}

/// The pattern form's output choice read as a value: both labels, the
/// default, and which op each one commits — the chrome's radio row
/// checked without a window.
#[test]
fn the_output_choice_names_both_doors_and_defaults_to_instances() {
    assert_eq!(
        PatternOutputChoice::ALL.map(|(output, label)| (output, label)),
        [
            (PatternOutputChoice::Instances, "instances"),
            (PatternOutputChoice::Fused, "fused"),
        ]
    );
    assert_eq!(
        PatternOutputChoice::default(),
        PatternOutputChoice::Instances
    );

    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, B);
    let mut tool = PatternTool::new();
    tool.pick(session.committed_doc(), body);
    for (output, label) in PatternOutputChoice::ALL {
        let op = tool
            .linear_op(
                output,
                2,
                viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                len(0.05),
            )
            .expect("the body seat is filled");
        let minted = matches!(
            (output, &op),
            (PatternOutputChoice::Instances, SessionOp::AddPattern { .. })
                | (
                    PatternOutputChoice::Fused,
                    SessionOp::AddFusedPattern { .. }
                )
        );
        assert!(minted, "{label} commits its own op: {op:?}");
    }
}

/// Every door that takes an existing BODY refuses mid-gesture and
/// records nothing when it refuses — the creation vocabulary's rule,
/// held by GAUTH-4's four arms and GAUTH-5's two.
///
/// The list below is hand-written, which is the reason it is worth
/// saying what it is a list OF: every `SessionOp` arm whose seat is a
/// node that must already exist. A door added to that family and not
/// added here is a door with no gesture row and no
/// nothing-was-recorded row, which is exactly how the blend doors
/// first shipped.
#[test]
fn a_refusal_at_any_body_seated_door_leaves_no_history_state() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    // A node of the wrong kind at every body seat: a profile.
    let plane = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![common::rectangle_loop([0.0, 0.0], 0.01, 0.01).into()],
        },
    );
    let other = common::xy_box_in(&mut session, B);
    // Real edge names for the two blend doors: their seat refusals are
    // about the TARGET, so the selection has to be the kind of thing a
    // user would actually have picked rather than an empty vector that
    // could refuse for its own reason.
    let edges = {
        session.pump();
        let eval = session.evaluation().expect("the inline seam landed");
        let edges = pncad::select::all_edges(eval, body);
        assert!(!edges.is_empty(), "the box has edges");
        edges
    };
    let states = session.history().len();
    let doc = session.committed_doc().clone();

    // A gesture in flight closes every door here.
    assert!(
        session
            .perform(SessionOp::BeginGesture {
                node: body,
                slot: SlotId::Distance,
            })
            .refusal
            .is_none(),
        "the gesture opened"
    );
    for op in [
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![body.into(), other.into()]),
            relates: Vec::new(),
        },
        SessionOp::AddSplit {
            target: body.into(),
            plane: common::cut_across(&session, body, 0.0),
        },
        SessionOp::place_where_it_stands(session.committed_doc(), body.into())
            .expect("a body in a space"),
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
        SessionOp::AddFusedPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
        SessionOp::AddFillet {
            target: body,
            radius: len(0.001),
            selection: edges.clone(),
        },
        SessionOp::AddChamfer {
            target: body,
            distance: len(0.001),
            selection: edges.clone(),
        },
    ] {
        let refused = session.perform(op);
        assert!(
            matches!(refused.refusal, Some(Refusal::GestureInFlight)),
            "{:?}",
            refused.refusal
        );
    }
    assert!(session.perform(SessionOp::CancelGesture).refusal.is_none());

    // The SEAT refusals record nothing either — a wrong-kind pick at
    // any of the doors, a union member and a subtraction's tool among
    // them — nor does an axis that names no direction.
    for op in [
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![plane.into(), body.into()]),
            relates: Vec::new(),
        },
        SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: body.into(),
                tool: vec![plane.into()],
            },
            relates: Vec::new(),
        },
        SessionOp::AddSplit {
            target: plane.into(),
            plane: common::cut_across(&session, plane, 0.0),
        },
        SessionOp::Place {
            body: plane.into(),
            target: Operand::Var(pncad::document::VarId::WORLD),
            name: None,
        },
        SessionOp::AddPattern {
            input: plane.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Circular {
                axis: viewer::PatternDirection::Face(end_cap(&doc, body)),
                step: ang(1.0),
            },
        },
        SessionOp::AddFusedPattern {
            input: plane.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
        SessionOp::AddFusedPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Circular {
                axis: viewer::PatternDirection::Face(end_cap(&doc, body)),
                step: ang(1.0),
            },
        },
        SessionOp::AddFillet {
            target: plane,
            radius: len(0.001),
            selection: edges.clone(),
        },
        SessionOp::AddChamfer {
            target: plane,
            distance: len(0.001),
            selection: edges.clone(),
        },
    ] {
        let refused = session.perform(op);
        assert!(
            matches!(
                refused.refusal,
                Some(Refusal::WrongNodeKind { .. } | Refusal::Edit(_) | Refusal::Frame(_))
            ),
            "{:?}",
            refused.refusal
        );
        assert!(refused.committed.is_empty(), "and commits nothing");
    }
    assert_eq!(session.history().len(), states, "nothing was recorded");
    assert!(session.committed_doc().bit_eq(&doc), "and nothing changed");
}

/// **The authored path admits any count, and the evaluation judges it**
/// — the door does not judge the count: the form declines to offer a
/// count below zero, and the op vocabulary is not narrowed to what the
/// form offers, because the index's count can be written to the same
/// number afterwards. A count of zero is a family of no member, which
/// evaluates; a count below zero refuses typed on the family's own
/// badge (`IndexCountOutOfRange`).
#[test]
fn a_zero_count_is_a_family_of_no_member_and_a_negative_one_refuses() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    for count in [0, -3] {
        let pattern = session_insert(
            &mut session,
            SessionOp::AddPattern {
                input: body.into(),
                count,
                rule: PatternRuleSpec::Linear {
                    direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                    spacing: len(0.05),
                },
            },
        );
        session.pump();
        let eval = session.evaluation().expect("the inline seam landed");
        if count == 0 {
            let members = eval
                .stand(pattern)
                .ok()
                .and_then(pncad::document::Stand::family)
                .unwrap_or_else(|| panic!("a family of count {count} evaluates"))
                .members
                .members
                .len();
            assert_eq!(members, 0, "a family of count {count} has no member");
        } else {
            assert!(
                matches!(
                    own_failure(eval, pattern),
                    Some(pncad::document::NodeError {
                        kind: pncad::document::NodeErrorKind::IndexCountOutOfRange {
                            count: -3,
                            ..
                        },
                        ..
                    })
                ),
                "a family of count {count} refuses typed: {:?}",
                eval.stand(pattern)
            );
        }
    }
}

/// Each tool holds its picks by ROLE, refuses typed until its seats
/// are filled, and drops a pick whose node vanished — naming the seat
/// it emptied.
#[test]
fn each_combining_tool_holds_its_picks_and_survives_a_vanished_one() {
    let tol = Tol::witness();
    let (mut session, a, b) = two_boxes(tol);

    // A union holds members in pick order, refuses typed until one is
    // held, and commits whatever it holds from one member on.
    let mut boolean = BooleanTool::new();
    assert!(matches!(
        boolean.op(),
        Err(SeatError::Empty { seat: Seat::Member })
    ));
    boolean.pick(session.committed_doc(), a);
    assert!(matches!(
        boolean.op(),
        Ok(SessionOp::AddBoolean { spec: BooleanSpec::Union(members), .. }) if members == [BodyRead::from(a)]
    ));
    boolean.pick(session.committed_doc(), b);
    boolean.pick(session.committed_doc(), a);
    assert_eq!(boolean.picks(), [a, b, a], "every pick appends");

    // The subtraction's seats: the first is the body KEPT, and every
    // further pick appends a tool, so the kept body stays where it was
    // put. Changing the operation re-seats the members in pick order.
    boolean.set_operation(BooleanOp::Subtract);
    assert_eq!(
        boolean.picks(),
        [a, b, a],
        "re-seated: the first member kept, the rest tools"
    );
    boolean.clear();
    boolean.pick(session.committed_doc(), a);
    boolean.pick(session.committed_doc(), b);
    assert!(matches!(
        boolean.op(),
        Ok(SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: first,
                tool: second,
            }, .. }) if first == BodyRead::from(a) && second == [BodyRead::from(b)]
    ));

    // Deleting the REMOVED body's node drops that tool and leaves the
    // kept one where it is — no promotion between roles.
    assert!(
        session
            .perform(SessionOp::DeleteNode { node: b })
            .refusal
            .is_none()
    );
    let events = boolean.reconcile(session.committed_doc());
    assert!(
        matches!(
            events.as_slice(),
            [SeatEvent::PickLost {
                seat: Seat::SubtractTool,
                node
            }] if node.id() == b
        ),
        "{events:?}"
    );
    assert_eq!(boolean.picks(), [a]);
    assert!(matches!(
        boolean.op(),
        Err(SeatError::Empty {
            seat: Seat::SubtractTool
        })
    ));
    // The next pick is a tool rather than displacing the held body.
    boolean.pick(session.committed_doc(), a);
    assert_eq!(boolean.picks(), [a, a]);

    // The split tool's one seat is its target, and its plane a pick.
    let mut split = SplitTool::new();
    assert!(matches!(
        split.op(),
        Err(SeatError::Empty {
            seat: Seat::SplitTarget
        })
    ));
    split.pick(session.committed_doc(), a);
    assert!(matches!(
        split.op(),
        Err(SeatError::NoPlane {
            role: viewer::seats::PlaneRole::Split
        })
    ));
    split.pick_plane(session.committed_doc(), end_cap(session.committed_doc(), a));
    assert!(matches!(
        split.op(),
        Ok(SessionOp::AddSplit {
            plane: viewer::session::ToolPlane::Face(_),
            ..
        })
    ));

    // The pattern tool's one seat is its body, whichever rule; its
    // direction, or its ring's axis, is a target axis or a pick.
    let mut pattern = PatternTool::new();
    pattern.pick(session.committed_doc(), a);
    assert!(matches!(
        pattern.linear_op(
            PatternOutputChoice::Instances,
            3,
            viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
            len(0.05)
        ),
        Ok(SessionOp::AddPattern { count: 3, .. })
    ));
    assert!(matches!(
        pattern.circular_op(
            PatternOutputChoice::Instances,
            3,
            viewer::PatternDirection::Axis(pncad::document::TargetAxis::Z),
            ang(1.0)
        ),
        Ok(SessionOp::AddPattern { count: 3, .. })
    ));
    // The output choice picks the op and changes nothing else: the
    // same seat, the same count, the same rule — so an empty seat is
    // the error whichever node the form would have minted.
    assert!(matches!(
        pattern.linear_op(
            PatternOutputChoice::Fused,
            3,
            viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
            len(0.05)
        ),
        Ok(SessionOp::AddFusedPattern { count: 3, .. })
    ));
    pattern.clear();
    assert_eq!(pattern.input(), None);
    for output in [PatternOutputChoice::Instances, PatternOutputChoice::Fused] {
        assert!(matches!(
            pattern.circular_op(
                output,
                3,
                viewer::PatternDirection::Axis(pncad::document::TargetAxis::Z),
                ang(1.0)
            ),
            Err(SeatError::Empty {
                seat: Seat::PatternBody
            })
        ));
    }
}

/// Which tools are actually holding state, read through the per-tool
/// accessors rather than through `open_kind`.
///
/// `open_kind` answers with the ONE open tool's kind, so it cannot
/// tell a leftover from the tool that displaced it: it reads the
/// single `Option<OpenTool>`, and a second tool left behind has no
/// spelling in that value at all. The per-tool accessors are the door
/// the chrome uses and each answers about its own state, so a leftover
/// shows up here as a second `true`. The exclusivity row asserts on
/// this instead.
///
/// The array is `ToolKind::ALL`-wide and its position per kind is the
/// kind's position in `ALL`, so the exclusivity row covers every pair
/// with no count and no order written out twice.
fn open_flags(tools: &Tools) -> [bool; ToolKind::ALL.len()] {
    ToolKind::ALL.map(|kind| match kind {
        ToolKind::Place => tools.placement().is_some(),
        ToolKind::Boolean => tools.boolean().is_some(),
        ToolKind::Split => tools.split().is_some(),
        ToolKind::Pattern => tools.pattern().is_some(),
        ToolKind::Blend => tools.blend().is_some(),
        ToolKind::Part => tools.part().is_some(),
        ToolKind::Mirror => tools.mirror().is_some(),
        ToolKind::Assertion => tools.assertion().is_some(),
        ToolKind::Loft => tools.loft().is_some(),
        ToolKind::Sweep => tools.sweep().is_some(),
        ToolKind::Shell => tools.shell().is_some(),
        ToolKind::Draft => tools.draft().is_some(),
        ToolKind::Repick => tools.repick().is_some(),
        ToolKind::RevolveAxis | ToolKind::ScrewAxis => {
            tools.axis().is_some() && tools.open_kind() == Some(kind)
        }
        ToolKind::ProfileOnFace => tools.on_face().is_some(),
    })
}

/// **The kinds [`Tools::open`] does not open**, each opened on what it
/// picks for: the re-pick tool on a live split's plane
/// ([`Tools::open_repick`]), and a revolve's and a screw's axis tool on a
/// profile ([`Tools::open_axis`]).
struct Aimed {
    repick: viewer::combine::RepickTool,
    axis: viewer::axispick::AxisTool,
    screw: viewer::axispick::AxisTool,
}

fn aimed_tools() -> Aimed {
    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, A);
    let plane = common::cut_across(&session, block, 0.005);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: block.into(),
            plane,
        },
    );
    let doc = session.committed_doc();
    let repick = viewer::combine::RepickTool::aimed(doc, split, OperandSlot::Tool, session.tol())
        .expect("a split's plane re-picks");
    let profile = (doc.ids().into_iter())
        .find(|&id| matches!(doc.node(id), Some(Node::Profile(_))))
        .expect("the box's profile");
    Aimed {
        repick,
        axis: viewer::axispick::AxisTool::revolving(doc, profile),
        screw: viewer::axispick::AxisTool::making(doc, viewer::axispick::By::Screw, profile),
    }
}

/// Open `kind`, on what `aimed` holds for it.
fn open_kind(tools: &mut Tools, kind: ToolKind, aimed: &Aimed) {
    match kind {
        ToolKind::Repick => tools.open_repick(aimed.repick.clone()),
        ToolKind::RevolveAxis => tools.open_axis(aimed.axis.clone()),
        ToolKind::ScrewAxis => tools.open_axis(aimed.screw.clone()),
        _ => tools.open(kind),
    }
}

/// **One modal tool at a time**, and the rule is the tool set's rather
/// than each activation site's: opening any tool closes every other,
/// whichever was open.
#[test]
fn only_one_modal_tool_is_open_at_a_time() {
    let aimed = aimed_tools();
    let mut tools = Tools::new();
    assert_eq!(
        open_flags(&tools),
        [false; ToolKind::ALL.len()],
        "nothing is open to start"
    );
    for opened in ToolKind::ALL {
        for previous in ToolKind::ALL {
            open_kind(&mut tools, previous, &aimed);
            open_kind(&mut tools, opened, &aimed);
            assert_eq!(
                tools.open_kind(),
                Some(opened),
                "opening {opened:?} over {previous:?}"
            );
            let want = ToolKind::ALL.map(|kind| kind == opened);
            assert_eq!(
                open_flags(&tools),
                want,
                "opening {opened:?} over {previous:?} leaves ONLY {opened:?} holding state"
            );
        }
    }
    tools.close();
    assert_eq!(
        open_flags(&tools),
        [false; ToolKind::ALL.len()],
        "close empties every seat"
    );
}

/// **Every seat's wanted kind is the one its own door refuses by.**
///
/// The routing in `viewer::seats` and the gate in `viewer::session`
/// share a CLASSIFIER (`session::admits`) but not a table: which kind
/// a seat wants is stated at `Seat::wants` and again at each door's
/// `require_kind` call. This row is what holds them together — for
/// every seat, its op is driven with a node of the wrong kind and the
/// refusal has to name exactly `seat.wants()`.
///
/// It catches drift in both directions. A `wants()` that disagreed
/// with its door would either pick a "wrong" node the door happily
/// accepts (no refusal, and the row fails) or draw a refusal naming a
/// different kind (and the row fails). `Seat::ALL` is what makes it a
/// sweep rather than a list somebody remembers to extend — and it is
/// projected from `Seat`'s own declaration, so a seat this loop misses
/// is a seat the enum does not have.
#[test]
fn every_seats_wanted_kind_is_the_one_its_door_refuses_by() {
    let tol = Tol::witness();
    let (mut session, body, other) = two_boxes(tol);
    let profile = common::rectangle_in(&mut session, 0.01, 0.01);
    // The live nodes the re-pick seats write a slot of: an extrude's
    // profile, and a clearance's first reference.
    let extrude = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(0.01),
        },
    );
    let clearance = session_insert(
        &mut session,
        SessionOp::AddAssertion {
            a: viewer::session::AssertedSeat::Body(body.into()),
            b: viewer::session::AssertedSeat::Body(other.into()),
            claim: viewer::session::AssertedClaim::Clearance(
                pncad::document::ClearanceBounds::AtLeast(Formula::zero(Dimension::Length)),
            ),
        },
    );
    // The two multi-body values the part selectors read. Each is a
    // legal node of SOME kind, so what the part seats refuse is the
    // kind and never the absence — and each is the OTHER's near miss.
    let plane = common::cut_across(&session, body, 0.005);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let pattern = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
    );
    let right = |wanted: NodeKindWanted| match wanted {
        NodeKindWanted::Body => body,
        NodeKindWanted::Profile => profile,
        NodeKindWanted::Path => unreachable!("no op here seats a path beside another seat"),
        NodeKindWanted::Instances => pattern,
    };
    let wrong = |wanted: NodeKindWanted| match wanted {
        NodeKindWanted::Body | NodeKindWanted::Path => profile,
        NodeKindWanted::Profile => body,
        // The near miss the part selector has is a split: both are
        // several bodies, and a split's are read by port, not picked.
        NodeKindWanted::Instances => split,
    };

    for seat in Seat::ALL {
        // Every OTHER seat of the same op is filled correctly, so the
        // refusal can only be about the seat under test.
        let filled = |other: Seat| {
            if other == seat {
                wrong(other.wants())
            } else {
                right(other.wants())
            }
        };
        let op = match seat {
            // A member beside one filled correctly, so the refusal is
            // about the member under test.
            Seat::Member => SessionOp::AddBoolean {
                spec: BooleanSpec::Union(vec![body.into(), (filled(Seat::Member)).into()]),
                relates: Vec::new(),
            },
            Seat::SubtractFrom | Seat::SubtractTool => SessionOp::AddBoolean {
                spec: BooleanSpec::Subtract {
                    from: (filled(Seat::SubtractFrom)).into(),
                    tool: vec![(filled(Seat::SubtractTool)).into()],
                },
                relates: Vec::new(),
            },
            Seat::SplitTarget => SessionOp::AddSplit {
                target: filled(Seat::SplitTarget).into(),
                plane: common::cut_across(&session, filled(Seat::SplitTarget), 0.005),
            },
            Seat::PartInstance => SessionOp::AddPart {
                of: filled(Seat::PartInstance),
                select: PartSelectSpec::Instance(0),
            },
            // The plane a face of the right body, so the refusal is
            // about the body seat.
            Seat::MirrorBody => SessionOp::AddMirror {
                body: filled(Seat::MirrorBody).into(),
                plane: viewer::session::ToolPlane::Face(viewer::session::FaceSelection {
                    name: pncad::prelude::StableName {
                        kind: pncad::prelude::EntityKind::Face,
                        node: body,
                        path: vec![editor_core::test_support::cap_role(
                            session.committed_doc(),
                            body,
                            pncad::select::CapEnd::End,
                            geom_core::Tol::witness(),
                        )],
                    },
                    node: body,
                    body: 0,
                }),
            },
            // The other seat a body of the right kind, so the refusal
            // is about the seat under test.
            Seat::AssertedFirst | Seat::AssertedSecond => SessionOp::AddAssertion {
                a: viewer::session::AssertedSeat::Body(filled(Seat::AssertedFirst).into()),
                b: viewer::session::AssertedSeat::Body(filled(Seat::AssertedSecond).into()),
                claim: viewer::session::AssertedClaim::Clearance(
                    pncad::document::ClearanceBounds::AtLeast(Formula::zero(Dimension::Length)),
                ),
            },
            // The first section a profile and the LAST the one under
            // test, so the refusal is about a later section: the door
            // checks every section, not only the first (the first's
            // check is the row after this loop).
            Seat::LoftSection => SessionOp::AddLoft {
                first: profile,
                then: vec![
                    (profile, slid(0.01)),
                    (filled(Seat::LoftSection), slid(0.02)),
                ],
                matching: pncad::document::LoftMatch::InOrder,
                v_degree: Formula::count(1),
            },
            // No face opened: the sealed hollow, so the refusal is
            // about the body alone.
            Seat::ShelledBody => SessionOp::AddShell {
                target: filled(Seat::ShelledBody),
                thickness: len(0.001),
                open: None,
            },
            // One wall and the plane of a face of the right body, so the
            // refusal is about the body alone.
            Seat::DraftedBody => {
                let end = viewer::session::FaceSelection {
                    name: pncad::prelude::StableName {
                        kind: pncad::prelude::EntityKind::Face,
                        node: body,
                        path: vec![editor_core::test_support::synthetic_cap(
                            pncad::select::CapEnd::End,
                        )],
                    },
                    node: body,
                    body: 0,
                };
                SessionOp::AddDraft {
                    target: filled(Seat::DraftedBody),
                    walls: vec![end.name.clone()],
                    neutral: viewer::session::ToolPlane::Face(end),
                    pull: viewer::session::PullSense::AgainstTheNormal,
                    angle: ang(0.03),
                }
            }
            // The plane of a face of the right body, for the same reason.
            Seat::MouldedBody => {
                let end = viewer::session::FaceSelection {
                    name: pncad::prelude::StableName {
                        kind: pncad::prelude::EntityKind::Face,
                        node: body,
                        path: vec![editor_core::test_support::synthetic_cap(
                            pncad::select::CapEnd::End,
                        )],
                    },
                    node: body,
                    body: 0,
                };
                SessionOp::AssertMould {
                    of: filled(Seat::MouldedBody),
                    claim: viewer::session::MouldClaim::Releases {
                        on: end.name.clone(),
                    },
                    pull: viewer::session::ToolPlane::Face(end),
                }
            }
            Seat::PatternBody => SessionOp::AddPattern {
                input: filled(Seat::PatternBody).into(),
                count: 3,
                rule: PatternRuleSpec::Circular {
                    axis: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Z),
                    step: ang(1.0),
                },
            },
            Seat::Profile => SessionOp::Repick {
                node: extrude,
                slot: OperandSlot::Profile,
                pick: viewer::session::Repicked::Read(BodyRead::plain(Operand::from(filled(
                    Seat::Profile,
                )))),
            },
            // The pick is judged by the slot's kind before the node is
            // asked for its slot.
            Seat::Path => SessionOp::Repick {
                node: extrude,
                slot: OperandSlot::Path,
                pick: viewer::session::Repicked::Read(BodyRead::plain(Operand::from(filled(
                    Seat::Path,
                )))),
            },
            Seat::Referenced => SessionOp::Repick {
                node: clearance,
                slot: OperandSlot::Cleared(0),
                pick: viewer::session::Repicked::Seat(viewer::session::AssertedSeat::Body(
                    filled(Seat::Referenced).into(),
                )),
            },
        };
        let out = session.perform(op);
        match out.refusal {
            Some(Refusal::WrongNodeKind {
                node,
                wanted,
                each: None,
            }) => {
                assert_eq!(
                    wanted,
                    seat.wants(),
                    "the {} door refuses by {wanted:?}, but the seat says {:?}",
                    seat.name(),
                    seat.wants(),
                );
                assert_eq!(
                    node.id(),
                    wrong(seat.wants()),
                    "it names the node it refused"
                );
            }
            other => panic!(
                "the {} seat took a {:?} without refusing: {other:?}",
                seat.name(),
                seat.wants(),
            ),
        }
    }
    // A loft's FIRST section is checked too, by the same kind.
    let out = session.perform(SessionOp::AddLoft {
        first: body,
        then: vec![(profile, slid(0.01))],
        matching: pncad::document::LoftMatch::InOrder,
        v_degree: Formula::count(1),
    });
    assert!(
        matches!(
            &out.refusal,
            Some(Refusal::WrongNodeKind { node, wanted: NodeKindWanted::Profile, each: None }) if node.id() == body
        ),
        "a loft's first section refuses a body: {:?}",
        out.refusal
    );
}

/// A loft station a single legal slide of `by` metres along the first
/// section's `z`, the move the loft tool commits.
fn slid(by: f64) -> Vec<pncad::document::StationMove<Formula>> {
    vec![pncad::document::StationMove::Slide {
        along: pncad::document::Axis3::Z,
        by: len(by),
    }]
}

/// The routing is NARROW: a pick both seats admit follows the plain
/// rule, so a subtraction's operands fill in order and a third pick is
/// a second tool — which is what makes `A ∖ B`'s kept body stay where
/// it was put.
///
/// The other half of the same narrowness: a pick NEITHER seat admits
/// is not steered anywhere. It lands where the plain rule puts it and
/// refuses typed at the commit door, which is the refusal's job.
#[test]
fn a_pick_both_seats_admit_and_a_pick_neither_does_follow_the_plain_rule() {
    let tol = Tol::witness();
    let (mut session, a, b) = two_boxes(tol);
    let doc = session.committed_doc();

    let mut boolean = BooleanTool::new();
    boolean.set_operation(BooleanOp::Subtract);
    boolean.pick(doc, a);
    boolean.pick(doc, b);
    boolean.pick(doc, a);
    assert_eq!(
        boolean.picks(),
        [a, b, a],
        "the body kept, then a tool per pick",
    );

    // A profile is no body, so the split tool has no seat to steer it
    // to: it replaces the one pick, as the plain rule says.
    let profile = common::rectangle_in(&mut session, 0.01, 0.01);
    let doc = session.committed_doc();
    let mut split = SplitTool::new();
    split.pick_plane(doc, end_cap(doc, a));
    split.pick(doc, profile);
    assert_eq!(
        split.body(),
        Some(profile),
        "an unroutable pick lands where the plain rule puts it",
    );
    let op = split.op().expect("the seat and the plane are filled");
    let refused = session.perform(op);
    assert!(
        matches!(
            &refused.refusal,
            Some(Refusal::WrongNodeKind { node, wanted: NodeKindWanted::Body, each: None }) if node.id() == profile
        ),
        "and is refused at the commit door, not here: {:?}",
        refused.refusal
    );
}

/// **A one-seat tool has ONE seat.** Its role is named twice so the
/// pick rule degenerates to "replace", and this is the row that holds
/// it there: the rule underneath fills the first EMPTY slot, so
/// without the arity arm a second pick lands in a slot nothing reads
/// and the pattern tool's own door ("a second pick replaces the
/// first") stops being true.
#[test]
fn a_second_pick_replaces_a_one_seat_tools_body() {
    let tol = Tol::witness();
    let (session, a, b) = two_boxes(tol);
    let doc = session.committed_doc();

    let mut pattern = PatternTool::new();
    pattern.pick(doc, a);
    assert_eq!(pattern.input(), Some(a));
    pattern.pick(doc, b);
    assert_eq!(pattern.input(), Some(b), "the second pick replaces");

    // The survival step sees one seat, so a vanished pick is reported
    // once rather than twice.
    let mut session = session;
    let out = session.perform(SessionOp::DeleteNode { node: b });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let events = pattern.reconcile(session.committed_doc());
    assert_eq!(events.len(), 1, "one seat, one drop: {events:?}");
}

/// The open tool consumes the ordinary selection stream at the
/// vocabulary it was written against, and a closed one consumes
/// nothing.
#[test]
fn the_open_tool_consumes_the_selection_stream() {
    let tol = Tol::witness();
    let (session, a, b) = two_boxes(tol);
    let picks = vec![
        SessionOp::Select(Selection::Node(a)),
        SessionOp::Select(Selection::Node(b)),
    ];

    let mut tools = Tools::new();
    // Nothing open: the stream reaches nothing.
    assert!(
        tools
            .feed(
                session.committed_doc(),
                Err(viewer::pickcache::NotIndexed::Absent),
                &picks
            )
            .is_empty(),
        "every pick landed"
    );
    assert_eq!(tools.open_kind(), None);

    tools.open(ToolKind::Boolean);
    assert!(
        tools
            .feed(
                session.committed_doc(),
                Err(viewer::pickcache::NotIndexed::Absent),
                &picks
            )
            .is_empty(),
        "every pick landed"
    );
    let boolean = tools.boolean().expect("the boolean tool is open");
    assert_eq!(boolean.picks(), [a, b]);

    // Opening another tool starts it EMPTY — the picks belonged to
    // the tool that held them.
    tools.open(ToolKind::Pattern);
    assert_eq!(tools.pattern().and_then(|tool| tool.input()), None);
    assert!(
        tools
            .feed(
                session.committed_doc(),
                Err(viewer::pickcache::NotIndexed::Absent),
                &picks[..1]
            )
            .is_empty(),
        "the pick landed"
    );
    assert_eq!(tools.pattern().and_then(|tool| tool.input()), Some(a));

    // The survival step reaches whichever tool is open, from the
    // document alone.
    let mut session = session;
    assert!(
        session
            .perform(SessionOp::DeleteNode { node: a })
            .refusal
            .is_none()
    );
    // `session.doc()` — the SHOWN document, which is what the
    // application hands this call every frame. It is the committed one
    // except under a gesture, and a tool holding picks under a gesture
    // must still see a delete the gesture's scratch does not contain.
    let notices = tools.reconcile(session.doc(), session.landed_pair());
    assert_eq!(notices.len(), 1, "{notices:?}");
    let sentence = notices[0].to_string();
    assert!(
        sentence.starts_with("pattern tool: "),
        "a notice names its tool: {sentence}"
    );
    assert!(
        sentence.contains("patterned body"),
        "and the seat it emptied: {sentence}"
    );
    assert_eq!(tools.pattern().and_then(|tool| tool.input()), None);
}

/// The seat line names WHICH pick is which — the fact that decides
/// what a subtraction removes — and says so before anything is picked.
///
/// Read off each tool's own seats, so the roles and their order are
/// the tool's: a one-seat tool says one item, not its role twice.
#[test]
fn the_seat_line_names_the_roles() {
    let doc = Doc::empty_derived("seat-line", Tol::witness());
    let mut boolean = BooleanTool::new();
    boolean.set_operation(BooleanOp::Subtract);
    assert_eq!(
        viewer::nodes::said(&boolean.line(Speaker::of(&doc))),
        "none picked"
    );
    boolean.pick(&doc, RecipeNodeId::new(0, tagged(3)));
    // The empty document holds neither pick, so each is said in words,
    // its tag on the line's hover (G4).
    assert_eq!(
        viewer::nodes::said(&boolean.line(Speaker::of(&doc))),
        "body kept: a node not in this document; body removed: none picked"
    );
    let mut pattern = PatternTool::new();
    pattern.pick(&doc, RecipeNodeId::new(0, tagged(7)));
    assert_eq!(
        viewer::nodes::said(&seat_line(pattern.seats(), Speaker::of(&doc))),
        "patterned body: a node not in this document"
    );
}

/// **A dropped pick is called what the panel called it**: the drop
/// notice names the seat and the pick in the words the seat line said
/// them in on the frame before — read off [`seat_line`]'s own output,
/// so a panel and a notice that came to call one held node two things
/// go red here — and a node the document does not hold is said in
/// words, `a node not in this document`, its tag on hover.
#[test]
fn a_lost_picks_notice_names_the_node_as_the_seat_line_does() {
    let doc = Doc::empty_derived("seat-drop", Tol::witness());
    let mut boolean = BooleanTool::new();
    boolean.set_operation(BooleanOp::Subtract);
    boolean.pick(&doc, RecipeNodeId::new(0, tagged(3)));
    boolean.pick(&doc, RecipeNodeId::new(0, tagged(4)));
    let line = viewer::nodes::said(&boolean.line(Speaker::of(&doc)));
    let events = boolean.reconcile(&doc);
    assert_eq!(events.len(), 2, "neither node is in the empty document");
    for event in &events {
        let SeatEvent::PickLost { seat, .. } = event;
        let role = seat.name();
        let held = line
            .split("; ")
            .find_map(|item| item.strip_prefix(&format!("{role}: ")))
            .unwrap_or_else(|| panic!("the line names the {role} seat: {line:?}"));
        assert!(
            event
                .to_string()
                .starts_with(&format!("the {role} pick ({held}) ")),
            "the notice {event} calls the pick what the line {line:?} called it"
        );
    }
    assert_eq!(
        SeatEvent::PickLost {
            seat: Seat::SubtractTool,
            node: viewer::test_support::spoken(RecipeNodeId::new(0, tagged(4)), None),
        }
        .to_string(),
        "the body removed pick (a node not in this document) is no longer in the document; the tool \
         dropped it"
    );
}

/// **A tool closes on the COMMIT, not on the click**, and the rule is
/// asked of the OPEN TOOL rather than of the op alone: an op a
/// different tool authors — or one no tool does — closes nothing.
#[test]
fn a_tool_closes_on_its_own_committed_edit() {
    let aimed = aimed_tools();
    let a_line = viewer::axispick::ProfileLine::Axis(pncad::document::SketchAxis::X);
    let edits = [
        (
            ToolKind::Boolean,
            SessionOp::AddBoolean {
                spec: BooleanSpec::Union(vec![
                    (RecipeNodeId::new(0, tagged(1))).into(),
                    (RecipeNodeId::new(0, tagged(2))).into(),
                ]),
                relates: Vec::new(),
            },
        ),
        (
            ToolKind::Split,
            SessionOp::AddSplit {
                target: (RecipeNodeId::new(0, tagged(1))).into(),
                plane: viewer::session::ToolPlane::Face(unminted_end_cap(RecipeNodeId::new(
                    0,
                    tagged(1),
                ))),
            },
        ),
        (
            ToolKind::Pattern,
            SessionOp::AddPattern {
                input: (RecipeNodeId::new(0, tagged(1))).into(),
                count: 2,
                rule: PatternRuleSpec::Linear {
                    direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                    spacing: len(0.05),
                },
            },
        ),
        (
            ToolKind::ProfileOnFace,
            SessionOp::DrawOnFace {
                face: unminted_end_cap(RecipeNodeId::new(0, tagged(1))),
                traced: Vec::new(),
                chains: Vec::new(),
            },
        ),
        (
            ToolKind::ProfileOnFace,
            SessionOp::DrawOnDatum {
                datum: RecipeNodeId::new(0, tagged(1)),
            },
        ),
        // The re-pick tool opens aimed at a slot (`open_kind`), and its
        // edit is the re-pick of that slot.
        (
            ToolKind::Repick,
            SessionOp::Repick {
                node: aimed.repick.node(),
                slot: aimed.repick.slot(),
                pick: viewer::session::Repicked::Plane(viewer::session::ToolPlane::Face(
                    unminted_end_cap(RecipeNodeId::new(0, tagged(1))),
                )),
            },
        ),
        (
            ToolKind::RevolveAxis,
            SessionOp::AddRevolve {
                profile: RecipeNodeId::new(0, tagged(1)),
                axis: a_line.def(),
                angle: ang(1.0),
            },
        ),
        (
            ToolKind::ScrewAxis,
            SessionOp::AddScrew {
                section: RecipeNodeId::new(0, tagged(1)),
                about: viewer::session::ScrewAbout::Line(a_line.def()),
                climb: len(0.001),
                extent: pncad::document::ScrewExtent::Length(len(0.01)),
            },
        ),
        (
            ToolKind::RevolveAxis,
            SessionOp::Repick {
                node: RecipeNodeId::new(0, tagged(1)),
                slot: OperandSlot::AxisLine,
                pick: viewer::session::Repicked::Line(a_line.def()),
            },
        ),
    ];
    // A labelled creation is its creation's commit.
    let labelled = edits
        .iter()
        .filter_map(|(author, op)| {
            let creation = viewer::session::Creation::of(op.clone()).ok()?;
            let label = pncad::document::Label::new("named").expect("a label");
            Some((*author, SessionOp::CreateLabelled { creation, label }))
        })
        .collect::<Vec<_>>();
    assert!(
        !labelled.is_empty(),
        "the premise: some edits create a node"
    );
    let mut tools = Tools::new();
    for (author, op) in edits.iter().chain(&labelled) {
        // One op re-points an axis, whichever tool picked the line.
        let shared = matches!(
            op,
            SessionOp::Repick {
                slot: OperandSlot::AxisLine,
                ..
            }
        );
        for open in ToolKind::ALL {
            open_kind(&mut tools, open, &aimed);
            assert_eq!(tools.open_kind(), Some(open), "{open:?} is open");
            assert_eq!(
                tools.commits_open_tool(op),
                open == *author || shared && open == ToolKind::ScrewAxis,
                "{op:?} closes {author:?} and nothing else"
            );
        }
    }
    // A creation op no modal tool authors closes nothing, whatever is
    // open — the placement editor included, which closes at its own click.
    for op in [
        SessionOp::AddExtrude {
            profile: RecipeNodeId::new(0, tagged(1)),
            distance: len(0.01),
        },
        SessionOp::Undo,
    ] {
        for open in ToolKind::ALL {
            open_kind(&mut tools, open, &aimed);
            assert!(!tools.commits_open_tool(&op), "{op:?} with {open:?} open");
        }
    }
    tools.close();
    for (_, op) in &edits {
        assert!(
            !tools.commits_open_tool(op),
            "with nothing open there is nothing to close"
        );
    }
}

/// **One candidate per node kind `the_body_seat_is_the_operand_doors_body_slot`
/// can build**, every one in a single document beside the substrate it
/// is built out of: no candidate reads another, so none changes
/// another's answer. The document and each candidate by name.
fn body_seat_candidates(tol: Tol) -> (Doc<ProfileProgram>, Vec<(&'static str, RecipeNodeId)>) {
    let mut doc = Doc::empty_derived("operand-door", tol);
    // The substrate every candidate is built out of.
    let (next, profile) = common::inserted(&doc, common::square(0.02), tol);
    doc = next;
    let (next, profile_b) = common::inserted(&doc, common::square(0.02), tol);
    doc = next;
    let (next, path) = common::inserted(&doc, common::straight_path(0.05), tol);
    doc = next;
    let (next, ring) = common::inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::circle(0.05, 0.0, 0.01)
                    .expect("finite circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    doc = next;
    let (next, body) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    doc = next;
    // A SECOND independently minted body, stood clear of the first,
    // for the n-ary union candidate, so the union's members share no
    // contact and the row asks only the seat's question. They need not
    // be independently minted — a union keys its names on the member EDGE,
    // so a body and a placement of it are two members and name fine
    // (`docm3_union::two_placements_of_one_prototype_are_two_members`);
    // two extrudes are simply the clearest thing to stand apart.
    let (next, extruded_b) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile_b.into(),
            distance: common::len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    doc = next;
    let (next, body_b) = crate::fixture::slid(doc, body, extruded_b, [0.1, 0.0, 0.0]);
    doc = next;
    // Offset so the subtraction leaves walls a shell of them can hollow.
    let (next, other) = crate::fixture::slid(doc, body, body, [0.01, 0.005, 0.004]);
    doc = next;
    // The split's tool: a plane read off the body's own geometry.
    let plane = crate::fixture::plane_on(&doc, body, [0.0, 0.0, 0.005], [0.0, 0.0, 1.0]);
    // A family for the member-read candidate to read: SEVERAL bodies
    // (refused at the seat below, as a candidate in its own right), and
    // a read of one member of it is one.
    let (next, pattern_of_body) =
        common::row_of_copies(&doc, body, 2, (pncad::document::TargetAxis::X, 0.05), tol);
    doc = next;
    let pattern_index = common::family_index(&doc, pattern_of_body);
    let pattern_name = doc.var_name(pattern_index).cloned().expect("a named index");
    // A transform of the family, written as a binder over it,
    // `{k in xs: place(xs[k])}` (D10 `[repetition]`): a family under the
    // same index, evaluated once per member.
    let (next, moved_pattern) = crate::fixture::family_of_members(
        doc,
        pattern_of_body,
        vec![(
            pncad::document::Coord::slide(pncad::document::TargetAxis::Y),
            common::len(0.05),
        )],
    );
    doc = next;

    // A real edge of the box, for the two blends: an empty blend
    // selection is an AUTHORING refusal, so a minimal fillet has to
    // name an edge, and the shipped `all_edges` door is where a user
    // would get one too.
    // ALL of them: a blend of one box edge terminates at a trivalent
    // corner whose other two edges were not requested, which the
    // kernel refuses by name — the whole-body blend is the shape a
    // minimal instance has to take.
    let edges = {
        let mut probe = DocSession::inline(doc.clone(), tol);
        probe.pump();
        let eval = probe.evaluation().expect("the inline seam landed");
        let edges = pncad::select::all_edges(eval, body);
        assert!(!edges.is_empty(), "the box has edges");
        edges
    };

    // One candidate per node kind this row can build, with the seat's
    // answer beside it. The seat's answer is READ, never restated: a
    // kind that moves sides moves in one place.
    let candidates: Vec<(&'static str, AuthoredNode)> = vec![
        ("profile", common::square(0.01)),
        (
            "extrude",
            Node::Extrude {
                profile: profile.into(),
                distance: common::len(0.004),
                slide: pncad::document::straight(),
            },
        ),
        (
            "revolve",
            Node::Revolve {
                profile: ring.into(),
                // The revolve's axis is its own: a line in the ring's
                // plane, its +y through (0, 0).
                axis: pncad::document::Pose2Def::moved(
                    pncad::document::SketchAxis::X,
                    [
                        Formula::zero(Dimension::Length),
                        Formula::zero(Dimension::Length),
                    ],
                    Formula::turn_over(4).expect("a quarter turn"),
                )
                .into(),
                angle: common::ang(core::f64::consts::TAU),
            },
        ),
        (
            "subtract",
            Node::Subtract {
                from: body.into(),
                tool: other.into(),
            },
        ),
        // The n-ary union at its minimal size. Its two members are
        // `body` and the SECOND extrude's placement rather than `other`
        // because those two stand CLEAR of each other, so the candidate
        // asks only the seat's question. `other` is a placement of
        // `body`, which a union names perfectly well — the member edge
        // tells the two apart — but it sits where `body` is.
        (
            "union",
            Node::Union {
                members: Bodies::spelled(vec![body.into(), body_b.into()]),
            },
        ),
        // Its members stand clear of each other, so it is the typed
        // empty boolean: a body at the seat, ∅ under these values.
        (
            "empty intersect",
            Node::Intersect {
                members: Bodies::spelled(vec![body.into(), body_b.into()]),
            },
        ),
        (
            "placement",
            crate::fixture::stood(pncad::document::BodyRead::plain(Operand::from(body))),
        ),
        (
            "split",
            Node::Split {
                target: body.into(),
                tool: plane.clone(),
            },
        ),
        (
            "pattern",
            pncad::pattern::linear_pattern(
                &pattern_name,
                pncad::document::BodyRead::plain(Operand::from(body)),
                Operand::Var(doc.node_space(body).expect("the body's space")),
                &[(
                    pncad::pattern::RowDirection::Axis(pncad::document::TargetAxis::X),
                    common::len(0.05),
                )],
                None,
            )
            .expect("a length pitch"),
        ),
        // ONE body out of a family: the indexed read is what makes one
        // of several bodies a body at a seat.
        (
            "part of a pattern",
            viewer::combine::part_node(&doc, pattern_of_body, PartSelectSpec::Instance(1))
                .expect("the pattern is in its body's space"),
        ),
        (
            "loft",
            Node::Loft {
                first: profile.into(),
                then: vec![pncad::document::LoftSection {
                    id: None,
                    profile: profile_b.into(),
                    station: vec![pncad::document::StationMove::Slide {
                        along: Axis3::Z,
                        by: common::len(0.01),
                    }],
                }],
                matching: pncad::document::LoftMatch::InOrder,
                v_degree: Formula::count(1),
                first_id: None,
            },
        ),
        (
            "fillet",
            Node::fillet(body, common::len(0.001), edges.clone()),
        ),
        (
            "chamfer",
            Node::chamfer(body, common::len(0.001), edges.clone()),
        ),
        (
            "family union",
            Node::Union {
                members: Bodies::Family(pncad::document::BodyRead::plain(Operand::from(
                    pattern_of_body,
                ))),
            },
        ),
        (
            "sweep",
            Node::Sweep {
                section: profile.into(),
                motion: pncad::document::SweepMotion::Path {
                    path: path.into(),
                    heading: common::ang(0.0),
                },
            },
        ),
    ];

    let mut named: Vec<(&'static str, RecipeNodeId)> = candidates
        .into_iter()
        .map(|(name, node)| (name, common::insert_into(&mut doc, node, tol)))
        .collect();
    named.push(("transform of a pattern", moved_pattern));
    (doc, named)
}

/// **The body seat is the operand door's body slot**, and this row is
/// what holds that rather than the prose at
/// [`viewer::session::admits`].
///
/// The check drives the REAL door: each candidate node is offered as a
/// `Node::Shell`'s target, a slot that reads one `Body`, and the edit
/// door's answer is the verdict — a kind refusal (`SlotVarKind`, or
/// `AmbiguousOutput` for a node of two bodies named alone) means the
/// door refused the candidate as an operand, and acceptance means it
/// did not. Both directions are asserted as one equality: a kind the
/// seat admits that the door refuses is a lie the user meets at the
/// commit, and a kind the seat refuses that the door would take is
/// silent capability loss. Evaluation is held to the same answer by
/// `the_body_seats_admissions_evaluate_as_bodies`.
///
/// **What it does not reach**, stated rather than implied: six of the
/// twenty-two node kinds are absent. `Mate`, `Measure` and `Assertion`
/// need substrate this row does not build (a solved assembly, a
/// measured expression) and define no body; `InstantiatePart` needs a
/// resolver with a sibling document on disk, so its body is exercised
/// by the assembly suites instead; the two tube kinds define a body
/// and evaluate through their own doors, exercised by
/// `lib_tube_node`. The sixteen that ARE here — `Part` counted once
/// for its two selectors — include every kind whose classification is
/// load-bearing for this unit.
#[test]
fn the_body_seat_is_the_operand_doors_body_slot() {
    let tol = Tol::witness();
    let (doc, candidates) = body_seat_candidates(tol);
    for (name, candidate) in candidates {
        let admitted = viewer::session::admits(&doc, candidate, NodeKindWanted::Body);
        let probe = shelled(&doc, candidate, tol);
        let refused_as_operand = matches!(
            probe,
            Err(EditError::SlotVarKind { .. } | EditError::AmbiguousOutput { .. })
        );
        assert_eq!(
            admitted,
            !refused_as_operand,
            "the seat and the operand door disagree about a {name}: {:?}",
            probe.err()
        );
    }
}

/// **What the body seat admits evaluates where a body slot reads it**:
/// each candidate of `the_body_seat_is_the_operand_doors_body_slot` the
/// seat admits is shelled, the document evaluated once without a panic,
/// and each candidate evaluates and its shell receives it as a body.
/// The one exception is the candidate's own, and exact: the empty
/// intersection is the typed ∅, which its shell refuses as an empty
/// operand. A shell that received a body may still refuse its own
/// geometry (`NodeErrorKind::Shell`, a loft's faces say); any other
/// refusal of a shell is a seat the evaluator disagrees with, the lie
/// that row names, met one step later.
#[test]
fn the_body_seats_admissions_evaluate_as_bodies() {
    let tol = Tol::witness();
    let (mut doc, candidates) = body_seat_candidates(tol);
    let mut shells = Vec::new();
    for (name, candidate) in candidates {
        if viewer::session::admits(&doc, candidate, NodeKindWanted::Body) {
            let applied =
                shelled(&doc, candidate, tol).expect("the door takes what the seat admits");
            let shell = applied.record.minted.expect("an insert mints its node");
            shells.push((name, candidate, shell));
            doc = applied.doc;
        }
    }
    for wanted in ["empty intersect", "sweep"] {
        assert!(
            shells.iter().any(|&(name, _, _)| name == wanted),
            "the seat admits the {wanted}"
        );
    }
    // A transform of a pattern is a family (D10 `[repetition]`): the body
    // seat refuses it, as the kernel's door refuses it by kind.
    assert!(
        !shells
            .iter()
            .any(|&(name, _, _)| name == "transform of a pattern"),
        "the seat refuses the transform of a pattern, a family"
    );
    let mut landed = DocSession::inline(doc, tol);
    let pumped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| landed.pump()));
    assert!(pumped.is_ok(), "evaluating what the seat admitted panicked");
    let eval = landed.evaluation().expect("the inline seam landed");
    let said = |id| match eval.stand(id) {
        Ok(pncad::document::Stand::Value(_)) => Some("Ok".to_string()),
        Ok(pncad::document::Stand::Family(_)) => Some("Members".to_string()),
        Err(NodeStanding::Failed { .. }) => {
            own_failure(eval, id).map(|error| format!("{:?}", error.kind))
        }
        Err(NodeStanding::Poisoned { through, .. }) => {
            Some(format!("poisoned through {through:?}"))
        }
        Err(_) => None,
    };
    for (name, candidate, shell) in shells {
        let (own, read) = (eval.stand(candidate), own_failure(eval, shell));
        let as_expected = match name {
            "empty intersect" => {
                matches!(own, Ok(pncad::document::Stand::Value(_)))
                    && matches!(
                        read,
                        Some(NodeError {
                            kind: NodeErrorKind::EmptyOperand { input },
                            ..
                        }) if *input == candidate
                    )
            }
            _ => {
                // A pattern is a family, evaluated once per member.
                own.is_ok()
                    && (eval.stand(shell).is_ok()
                        || matches!(
                            read,
                            Some(NodeError {
                                kind: NodeErrorKind::Shell { .. },
                                ..
                            })
                        ))
            }
        };
        assert!(
            as_expected,
            "the seat admits a {name} that evaluates as {:?}, its shell as {:?}",
            said(candidate),
            said(shell)
        );
    }
}

/// `candidate` offered to the edit door as a `Node::Shell`'s target, a
/// slot that reads one `Body`.
fn shelled(
    doc: &Doc<ProfileProgram>,
    candidate: RecipeNodeId,
    tol: Tol,
) -> Result<pncad::document::Applied<ProfileProgram>, EditError> {
    pncad::document::apply(
        doc,
        &pncad::document::DocEdit::InsertNode {
            node: Box::new(Node::shell(candidate, common::len(0.001), None)),
            fresh: Vec::new(),
        },
        tol,
    )
}

/// **An open tool narrows what the cursor may pick to what that tool
/// can actually use**, and a tool that can use either kind narrows
/// nothing.
///
/// Two tools narrow, in opposite directions: the placement editor's alignment
/// frames come off FACE geometry, and the blend tool blends EDGES. The
/// seated tools hold node picks, which a face and an edge answer
/// equally well, so they leave the bare cursor's rule alone.
///
/// The expectation is a match rather than a comparison against one
/// named kind: a new tool has to state which side of this it is on
/// before the row compiles.
#[test]
fn each_tool_narrows_the_cursor_to_what_it_can_use() {
    let aimed = aimed_tools();
    let mut tools = Tools::new();
    assert_eq!(tools.pick_kinds(), PickKinds::Any, "the bare cursor's rule");
    for kind in ToolKind::ALL {
        open_kind(&mut tools, kind, &aimed);
        let want = match kind {
            // The mirror's and the split's plane is a face or a datum,
            // and their body is picked by a face too; the placement
            // editor's far side may be a datum. The draft's walls are
            // faces, and its neutral plane a face or a datum.
            ToolKind::Place | ToolKind::Mirror | ToolKind::Split | ToolKind::Draft => {
                PickKinds::FacesAndDatums
            }
            // The assertion tool seats faces, and bodies from the graph.
            ToolKind::Assertion => PickKinds::FacesOnly,
            ToolKind::Blend => PickKinds::EdgesOnly,
            ToolKind::Boolean | ToolKind::Pattern | ToolKind::Part => PickKinds::FacesAndEdges,
            // Its sections are profiles, picked by their outlines.
            ToolKind::Loft => PickKinds::Any,
            // Its profile and its path, each by its outline.
            ToolKind::Sweep => PickKinds::OutlinesOnly,
            // It opens faces, and its body is theirs or a graph pick.
            ToolKind::Shell => PickKinds::FacesOnly,
            // Its slot's, here a split's plane.
            ToolKind::Repick => PickKinds::FacesAndDatums,
            // It measures its own lines, and holds no pick of these.
            ToolKind::RevolveAxis | ToolKind::ScrewAxis => PickKinds::Any,
            // A profile is drawn on a face or a datum.
            ToolKind::ProfileOnFace => PickKinds::FacesAndDatums,
        };
        assert_eq!(tools.pick_kinds(), want, "{kind:?}");
    }
    tools.close();
    assert_eq!(tools.pick_kinds(), PickKinds::Any);
}

// ---------------------------------------------------------------
// AUTH-4: projecting one body out of several.
// ---------------------------------------------------------------

/// The volume of what the product slot reads, gathered off the landed
/// document as it is.
fn product_volume(session: &mut DocSession, tol: Tol) -> f64 {
    session.pump();
    let (landed, ev) = session.landed_pair().expect("a run landed");
    let body = pncad::document::product(landed, ev, tol).expect("the product gathers");
    pncad::topo::test_support::pinned_volume(
        "mass properties",
        &pncad::topo::finish(topo::Built::of(pncad::topo::Body::clone(&body)), tol)
            .expect("the measured body passes tier 3"),
        tol,
    )
    .volume
}

/// The world's volume — the copies placed into the world, gathered as
/// one `⊔`, as one number.
///
/// **The world and not a node**, because every row below this line
/// is about what the world holds rather than about what one node
/// evaluates to, and the two differ as soon as a body is authored and
/// not placed.
/// The gather is of the landed document with its product set to the
/// world's copies, so the session's own document is not edited.
fn drawn_volume(session: &mut DocSession, tol: Tol) -> f64 {
    session.pump();
    let (landed, _) = session.landed_pair().expect("a run landed");
    let doc = crate::fixture::assemble_world_copies(landed.clone());
    let ev = editor_core::test_support::evaluate::<f64>(
        &doc,
        None,
        &pncad::document::CancelToken::new(),
        &pncad::document::EvalOptions::default(),
        tol,
    );
    let body = pncad::document::product(&doc, &ev, tol).expect("the world gathers");
    pncad::topo::test_support::pinned_volume(
        "mass properties",
        &pncad::topo::finish(topo::Built::of(pncad::topo::Body::clone(&body)), tol)
            .expect("the measured body passes tier 3"),
        tol,
    )
    .volume
}

/// A box, and a pattern of two of it stepped clear along +x.
fn box_and_pattern(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let pattern = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(A[0] * 2.0),
            },
        },
    );
    (session, body, pattern)
}

/// **A split's half is a body at a seat, read by its port**: the
/// Place tool's placement of the split's `below` output, picked on
/// that half, reads that output's variable, and its body is the lower
/// half.
#[test]
fn a_split_half_is_read_by_its_port_at_a_body_seat() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let plane = common::cut_across(&session, body, A[2] / 4.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let (above, below) = split_volumes(&mut session, split, tol);
    session.pump();
    let (doc, _) = session.landed_pair().expect("landed");
    let place = common::half_picked(doc, split, SplitHalf::Below)
        .expect("the half is a body")
        .take_place(doc)
        .expect("a half picked as itself is Place");
    let moved = common::placed_by(&mut session, place);
    let doc = session.committed_doc();
    assert!(
        matches!(
            doc.node(moved),
            Some(Node::Place { source, .. })
                if Some(doc.through_sources(source.read).read)
                    == doc.output(split, SplitHalf::Below.port())
        ),
        "the Place tool's placement reads the split's below output"
    );
    let read = body_volume(&mut session, moved, tol);
    assert!(near(read, below), "the lower half {read} vs {below}");
    assert!(
        !near(read, above),
        "and it is the lower half, not the upper {above}",
    );
}

/// **The index crosses the door as an `i64` and lands as an exact
/// Count literal** — [`SessionOp::AddPattern`]'s rule for a count, which
/// a member read's index is.
///
/// The assertion is on the LITERAL the door minted, not on the
/// arithmetic: a door that lowered the index through a continuous
/// expression could still select the right body and would still be
/// the thing spec D3 forbids.
#[test]
fn a_part_indexes_a_patterns_instances_by_an_exact_count() {
    let tol = Tol::witness();
    let (mut session, _body, pattern) = box_and_pattern(tol);
    let part = session_insert(
        &mut session,
        SessionOp::AddPart {
            of: pattern,
            select: PartSelectSpec::Instance(1),
        },
    );
    let Some(Node::Place { source, .. }) = session.committed_doc().node(part) else {
        panic!("the door authored a member read");
    };
    let [index] = source.at[..] else {
        panic!("one index per index of the family: {:?}", source.at);
    };
    assert_eq!(
        Formula::from(
            session
                .committed_doc()
                .written(&Expr::var(index, Dimension::Count))
        ),
        Formula::count(1),
        "the index is the exact Count literal, not a continuous one",
    );
    let one = A[0] * A[1] * A[2];
    let projected = body_volume(&mut session, part, tol);
    assert!(near(projected, one), "one member {projected} vs {one}");
}

/// **An index comes out of a pattern**, and the door refuses a split by
/// naming the kind the selector wanted: a split's halves are its
/// outputs, read by port, never picked by index.
///
/// A fact about the COMMITTED document, so it is the door's question
/// and not evaluation's, the rule [`SessionOp::AddFillet`] states for
/// its target's kind.
#[test]
fn the_part_door_refuses_a_split() {
    let tol = Tol::witness();
    let (mut session, body, _) = box_and_pattern(tol);
    let plane = common::cut_across(&session, body, A[2] / 4.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let before = session.committed_doc().clone();

    let instance_of_a_split = session.perform(SessionOp::AddPart {
        of: split,
        select: PartSelectSpec::Instance(0),
    });
    assert!(matches!(
        instance_of_a_split.refusal,
        Some(Refusal::WrongNodeKind {
            wanted: NodeKindWanted::Instances,
            ..
        })
    ));
    assert!(
        session.committed_doc().bit_eq(&before),
        "the refusal moved nothing",
    );
}

/// **A pattern takes its body over, member 0 standing where the body
/// stood** (`the-pattern-tool-stands-member-zero-where-its-body-stands`):
/// of a body nothing copies, the family is drawn in the body's own
/// space and the body is not, so no member is drawn over it; picked on
/// a body's world copy, it reads the copy, so the world draws both
/// members there, apart, and the copy's source is untouched. A member
/// read is the node alone, placed nowhere.
#[test]
fn a_pattern_takes_its_body_over_and_a_member_read_places_nothing() {
    let tol = Tol::witness();
    let (mut session, body, pattern) = box_and_pattern(tol);
    let doc = session.committed_doc();
    assert_eq!(
        viewer::world::drawn_nodes(doc, &session.run_standing()),
        [pattern],
        "the family is drawn and the body it replicates is not"
    );
    let Some(Node::Place { source, .. }) = doc.node(pattern) else {
        panic!("the pattern is a placement");
    };
    assert_eq!(
        doc.node_space(pattern),
        doc.node_space(body),
        "the family stands in the body's own space"
    );
    assert_eq!(
        Some(doc.through_sources(source.read).read),
        doc.output(body, 0),
        "of the body it replicates"
    );

    let part = session.perform(SessionOp::AddPart {
        of: pattern,
        select: PartSelectSpec::Instance(1),
    });
    assert!(part.refusal.is_none(), "{:?}", part.refusal);
    assert_eq!(
        part.committed.len(),
        1,
        "the member read alone, no world placement: {:?}",
        part.committed
    );

    // Placed into the world, a pattern picked on the copy reads the
    // copy: a family of it in the world, the copy's source untouched.
    let mut session = session_with_box_in_world(tol);
    let (body, copy) = session.1;
    let pattern = session_insert(
        &mut session.0,
        SessionOp::AddPattern {
            input: copy.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(A[0] * 2.0),
            },
        },
    );
    let session = &mut session.0;
    let doc = session.committed_doc();
    let Some(Node::Place { source, .. }) = doc.node(copy) else {
        panic!("the world copy stays a placement");
    };
    assert_eq!(
        Some(doc.through_sources(source.read).read),
        doc.output(body, 0),
        "the world copy still copies the body"
    );
    assert_eq!(
        doc.node_space(pattern),
        Some(pncad::document::VarId::WORLD),
        "the family of the copy stands in the world"
    );
    assert_eq!(
        viewer::world::drawn_nodes(doc, &session.run_standing()),
        [pattern],
        "the family is drawn in the world, the copy it repeats is not"
    );
    // The product read the copy, and reads the family's `⊔` now: both
    // members, once each.
    let both = product_volume(session, tol);
    let one = A[0] * A[1] * A[2];
    assert!(near(both, one * 2.0), "both members in the product: {both}");
    assert_eq!(
        at_rest_findings(session),
        0,
        "and its members do not overlap"
    );
}

/// Box `A` added to the product, so placed into the world: the session,
/// the box and its world copy.
fn session_with_box_in_world(tol: Tol) -> (DocSession, (RecipeNodeId, RecipeNodeId)) {
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let (session, copy) = common::world_copy_in(&session, body, tol);
    (session, (body, copy))
}

/// **The part seats track the part door**, in both directions, over
/// every node kind this suite can build — the shape
/// `the_body_seat_is_the_operand_doors_body_slot` takes for the
/// single-body operand door.
///
/// The check drives the REAL doors: each candidate is offered to a
/// member read ([`viewer::combine::part_node`]), and the verdict is a
/// refusal at the edit door (the read's rank) or the read's own
/// `WrongOperand` (evaluation refusing the VALUE as no family). A
/// placement of a family is a family under the same index, so the
/// instances seat takes it as the door does.
#[test]
fn the_part_seats_track_the_part_door() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let plane = common::cut_across(&session, body, A[2] / 4.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let pattern = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(A[0] * 2.0),
            },
        },
    );
    // A placement of each member of the family, `{k in xs:
    // place(xs[k])}`, its binder yielding the copies (D10
    // `[repetition]`), authored past the viewer's own body seat.
    let mut doc = session.committed_doc().clone();
    let family = doc.output(pattern, 0).expect("the pattern's copy");
    let binder = doc
        .yielding(family)
        .expect("the pattern's binder yields it");
    let at = doc
        .binder_indices(binder)
        .into_iter()
        .map(|k| Formula::var(k, pncad::document::Dimension::Count))
        .collect();
    let placed_pattern = common::insert_into(
        &mut doc,
        crate::fixture::stood(pncad::document::BodyRead::indexed(
            Operand::from(pattern),
            at,
        )),
        tol,
    );
    let copies = doc.output(placed_pattern, 0).expect("the copies");
    let mut yields = doc.yields(binder).to_vec();
    yields.push(copies);
    doc = pncad::document::apply(&doc, &pncad::pattern::yields_edit(binder, &yields), tol)
        .expect("the binder yields the copies")
        .doc;

    let candidates = [
        ("the split", split),
        ("the pattern", pattern),
        ("the body", body),
        ("a placement of the pattern", placed_pattern),
    ];
    for (name, candidate) in candidates {
        {
            let wanted = NodeKindWanted::Instances;
            let admitted = viewer::session::admits(&doc, candidate, wanted);
            // A candidate in no space has no member read to write.
            let Some(read) =
                viewer::combine::part_node(&doc, candidate, PartSelectSpec::Instance(0))
            else {
                assert!(
                    !admitted,
                    "the {wanted:?} seat admits {name}, which is in no space"
                );
                continue;
            };
            let refused = match pncad::document::apply(
                &doc,
                &pncad::document::DocEdit::InsertNode {
                    node: Box::new(read),
                    fresh: Vec::new(),
                },
                tol,
            ) {
                Err(_) => true,
                Ok(applied) => {
                    let part = applied.record.minted.expect("an insert mints its node");
                    let mut probe = DocSession::inline(applied.doc, tol);
                    probe.pump();
                    let eval = probe.evaluation().expect("the inline seam landed");
                    matches!(
                        own_failure(eval, part),
                        Some(NodeError {
                            kind: NodeErrorKind::WrongOperand { .. },
                            ..
                        })
                    )
                }
            };
            assert_eq!(
                admitted, !refused,
                "the {wanted:?} seat and the part door disagree about {name}"
            );
        }
    }
}

/// **A body seat reads a split's half by its port**: a pick on a
/// placed half's copy seats that copy, and a split picked in the graph
/// waits for its half — the commit refuses typed until one is chosen,
/// and then reads that port.
#[test]
fn a_body_seat_reads_a_split_half_by_its_port() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, B);
    let plane = common::cut_across(&session, body, B[2] / 4.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let below = pncad::document::Operand::output(split, SplitHalf::Below.port());
    let (doc, placed) = common::placed_read(session.committed_doc(), below.clone(), tol);

    // A pick on the placed half's copy seats the copy (Ev, PR 6353),
    // and the copy's original is the half it places.
    let mut tool = PatternTool::new();
    tool.pick_at(&doc, placed, Some(0));
    assert_eq!(tool.input(), Some(placed));
    assert_eq!(
        tool.seats().read(0),
        Some(pncad::document::Operand::Node(placed))
    );
    let source = viewer::world::copy_source(&doc, placed, 0).expect("a copy");
    assert_eq!(
        (source.operation, source.port),
        (split, SplitHalf::Below.port()),
        "of the half"
    );

    // A graph pick of the split names neither half: the seat refuses
    // naming itself, and reads the half once it is chosen.
    let mut tool = PatternTool::new();
    tool.pick(&doc, split);
    assert!(tool.seats().awaits_half(0));
    assert!(matches!(
        tool.read(),
        Err(SeatError::HalfUnchosen {
            seat: Seat::PatternBody
        })
    ));
    tool.choose_half(0, SplitHalf::Below);
    assert!(matches!(tool.read(), Ok(read) if read == below));
    assert!(
        viewer::nodes::said(&seat_line(tool.seats(), Speaker::of(&doc))).ends_with("below half"),
        "{}",
        viewer::nodes::said(&seat_line(tool.seats(), Speaker::of(&doc)))
    );
}

/// **The projection tool closes on its own committed edit**, and on
/// nothing else — the rule that makes a tool modal.
#[test]
fn the_part_tool_closes_on_its_own_edit() {
    let node = RecipeNodeId::new(0, tagged(1));
    let part = SessionOp::AddPart {
        of: node,
        select: PartSelectSpec::Instance(0),
    };
    let mut tools = Tools::new();
    tools.open(ToolKind::Part);
    assert!(tools.commits_open_tool(&part));
    tools.open(ToolKind::Split);
    assert!(!tools.commits_open_tool(&part));
}

// ---------------------------------------------------------------
// What a VIEWPORT pick seats.
// ---------------------------------------------------------------

/// A face picked through the session's real ray path, looking straight
/// down at `(x, y)` — the viewport's own door, not a hand-built
/// selection.
fn picked_from_above(session: &DocSession, x: f64, y: f64) -> Selection {
    Selection::Face(common::asm::pick_face(session, &common::asm::down_at(x, y)))
}

/// The at-rest findings the landed checks report.
fn at_rest_findings(session: &mut DocSession) -> usize {
    session.pump();
    let report = session.checks().expect("the registry ran");
    report
        .findings
        .iter()
        .filter(|f| f.check == pncad::document::CheckId::AtRest)
        .count()
}

/// Box `A` placed, and the copy moved two widths along +x and `lift`
/// along +y by the Place tool, its editor — the workflow the gesture
/// exists for. Answers the session, the moved copy's node and where its
/// centre now is in plan.
fn a_moved_copy(tol: Tol, lift: f64) -> (DocSession, RecipeNodeId, [f64; 2]) {
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    session.pump();
    let outcome = session.perform(
        SessionOp::place_where_it_stands(session.committed_doc(), body.into())
            .expect("a body in a space"),
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let copy = outcome.made.expect("the placement");
    let step = 2.0 * A[0];
    let op = common::placed_with(
        &mut session,
        copy,
        &[
            (
                pncad::document::Coord::slide(pncad::document::TargetAxis::X),
                len(step),
            ),
            (
                pncad::document::Coord::slide(pncad::document::TargetAxis::Y),
                len(lift),
            ),
        ],
    );
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    (session, copy, [step, lift])
}

/// **A viewport click seats the body that was DRAWN, not the feature
/// that made the face** — for every tool whose seat takes a body.
///
/// The picked face on a moved copy was minted by the ORIGINAL extrude
/// (a placement mints no name), so `Selection::node` — the feature
/// tree's question — answers the extrude, which sits where the
/// original is. A tool that took that answer would author against a
/// body the user did not click.
#[test]
fn a_viewport_pick_seats_the_drawn_body_in_every_body_seat() {
    let tol = Tol::witness();
    let (session, moved, [x, y]) = a_moved_copy(tol, 0.05);
    let picked = picked_from_above(&session, x, y);
    let Selection::Face(face) = &picked else {
        unreachable!("the helper answers a face")
    };
    assert_eq!(
        face.node,
        common::drawn_node(session.committed_doc(), moved),
        "the ray met the moved copy, drawn by its placement"
    );
    assert_ne!(
        face.feature(session.committed_doc()),
        Some(moved),
        "and the face's FEATURE is the extrude upstream — the two answers differ here",
    );
    let doc = session.committed_doc();
    for kind in ToolKind::ALL {
        let mut tools = Tools::new();
        tools.open(kind);
        let _ = tools.feed(
            doc,
            Err(viewer::pickcache::NotIndexed::Absent),
            &[SessionOp::Select(picked.clone())],
        );
        let held = match kind {
            ToolKind::Boolean => tools.boolean().and_then(|t| t.picks().first().copied()),
            ToolKind::Split => tools.split().and_then(|t| t.body()),
            // The placement editor opened on the copy's placement.
            ToolKind::Place => tools
                .placement()
                .and_then(|t| t.door())
                .map(|d| d.placement),
            ToolKind::Pattern => tools.pattern().and_then(|t| t.input()),
            ToolKind::Mirror => tools.mirror().and_then(|t| t.body()),
            // Seats a split or a pattern, never a body: its own row
            // below picks one.
            ToolKind::Part => continue,
            // Faces and edges, taken whole rather than as a node; and
            // a profile and an axis, which a face pick never is.
            // The shell tool's faces likewise: its body is the face's.
            ToolKind::Blend | ToolKind::Shell => continue,
            // A face pick seats the face itself, not its body.
            ToolKind::Assertion => continue,
            // They read profiles and a path, which a face pick never is.
            ToolKind::Loft | ToolKind::Sweep => continue,
            // Opened on a profile, never by kind, and it seats a line.
            ToolKind::RevolveAxis | ToolKind::ScrewAxis => continue,
            // Opened on a live node's slot, never by kind: this document
            // holds no node with a body seat to open it on. Its body
            // seat is a `Seats`, the one this row reads for the split's.
            ToolKind::Repick => continue,
            // It holds the face itself.
            ToolKind::ProfileOnFace | ToolKind::Draft => continue,
        };
        assert_eq!(
            held,
            Some(moved),
            "the {kind:?} tool seats the body the drawn copy places"
        );
    }
}

/// **The part tool seats a pattern picked in the graph**: a pick on a
/// family of copies is on the family, not on the body it copies.
#[test]
fn the_part_tool_seats_a_pattern_picked_in_the_tree() {
    let tol = Tol::witness();
    let (mut session, _body, pattern) = box_and_pattern(tol);
    session.pump();
    let mut tools = Tools::new();
    tools.open(ToolKind::Part);
    let _ = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Node(pattern))],
    );
    let tool = tools.part().expect("open");
    assert_eq!(
        tool.pattern(),
        Some(pattern),
        "the pattern lands in the seat"
    );
    assert!(matches!(
        tool.instance_op(1),
        Ok(SessionOp::AddPart { of, .. }) if of == pattern
    ));
}

/// **A split half clicked in the viewport lands in a body seat by its
/// port**: the split drawn as itself, a pick on one of its halves is a
/// read of that half.
#[test]
fn a_body_seat_takes_a_split_half_clicked_in_the_viewport() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let plane = common::cut_across(&session, body, A[2] / 2.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    // The split reads the box, so its halves are drawn in its place.
    session.pump();
    let picked = picked_from_above(&session, 0.0, 0.0);
    let mut tools = Tools::new();
    tools.open(ToolKind::Split);
    let _ = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(picked)],
    );
    let tool = tools.split().expect("open");
    assert_eq!(tool.body(), Some(split));
    assert_eq!(
        tool.seats().read(0),
        Some(pncad::document::Operand::output(
            split,
            SplitHalf::Above.port()
        )),
        "the half the ray met from above"
    );
}

/// **A union across two flush contacts lands as one action.** The
/// block has a channel cut across its top, so its top is TWO faces, and
/// a boss bridging the channel rests on both. The union commits one
/// step. Red if it refuses, or lands anything but the channelled block
/// plus the boss.
#[test]
fn a_union_across_two_flush_contacts_lands_as_one_action() {
    const CHANNEL: [f64; 3] = [0.01, 0.04, 0.01];
    const CHANNEL_DROP: f64 = 0.005;
    const BOSS: [f64; 3] = [0.03, 0.01, 0.004];
    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, common::BOSS_BLOCK);
    // The channel: through the block's whole depth and 5 mm into its
    // top, with no face coplanar with one of the block's.
    let raw = common::xy_box_in(&mut session, CHANNEL);
    let channel = common::moved_to(&mut session, raw, [0.0, 0.0, CHANNEL_DROP]);
    let home = session
        .committed_doc()
        .node_space(block)
        .expect("the block's space");
    common::into_space(&mut session, channel, home);
    let channelled = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: block.into(),
                tool: vec![channel.into()],
            },
            relates: Vec::new(),
        },
    );
    // The boss, stood on the block's top: its own box, moved up by the
    // block's height.
    let (_, raw_boss) = common::box_in(&mut session, BOSS);
    let boss = common::moved_to(&mut session, raw_boss, [0.0, 0.0, common::BOSS_BLOCK[2]]);
    common::into_space(&mut session, boss, home);
    session.pump();

    let steps = session.history().len();
    let outcome = session.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Union(vec![channelled.into(), boss.into()]),
        relates: Vec::new(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let [union] = outcome.minted[..] else {
        panic!("one union: {:?}", outcome.minted);
    };
    assert_eq!(session.history().len(), steps + 1, "one action, one step");
    let [width, depth, height] = common::BOSS_BLOCK;
    let cut = CHANNEL[0] * depth * (height - CHANNEL_DROP);
    let want = width * depth * height - cut + BOSS[0] * BOSS[1] * BOSS[2];
    let got = body_volume(&mut session, union, tol);
    assert!(
        near(got, want),
        "channelled block plus boss: {got} vs {want}"
    );
}

/// **The boolean tool's picks carry their ports.** Two graph picks of a
/// split wait for their halves (`HalfUnchosen` until chosen); the chosen
/// ports survive a change of operation both ways, members to seats and
/// back; a pending pick survives the change too; and the union of the
/// two halves commits.
#[test]
fn the_boolean_tools_picks_carry_their_ports_across_the_operation() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, B);
    let plane = common::cut_across(&session, body, B[2] / 4.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    let doc = session.committed_doc().clone();
    let port = |h: SplitHalf| BodyRead::plain(Operand::output(split, h.port()));
    let mut tool = BooleanTool::new();
    tool.pick(&doc, split);
    tool.pick(&doc, split);
    assert_eq!(tool.awaiting_half(), vec![0, 1], "both picks wait");
    assert!(matches!(
        tool.spec(),
        Err(SeatError::HalfUnchosen { seat: Seat::Member })
    ));
    tool.choose_half(1, SplitHalf::Below);
    assert_eq!(tool.awaiting_half(), vec![0], "the second chose");
    tool.choose_half(0, SplitHalf::Above);
    assert_eq!(
        tool.spec().expect("both chosen"),
        BooleanSpec::Union(vec![port(SplitHalf::Above), port(SplitHalf::Below)])
    );
    tool.set_operation(BooleanOp::Subtract);
    assert_eq!(
        tool.spec().expect("seated"),
        BooleanSpec::Subtract {
            from: port(SplitHalf::Above),
            tool: vec![port(SplitHalf::Below)],
        },
        "members to seats keep their ports"
    );
    tool.set_operation(BooleanOp::Intersect);
    assert_eq!(
        tool.spec().expect("members"),
        BooleanSpec::Intersect(vec![port(SplitHalf::Above), port(SplitHalf::Below)]),
        "seats to members keep their ports"
    );
    let mut pending = BooleanTool::new();
    pending.pick(&doc, split);
    pending.set_operation(BooleanOp::Subtract);
    assert_eq!(
        pending.awaiting_half(),
        vec![0],
        "a pending pick stays pending"
    );
    pending.choose_half(0, SplitHalf::Below);
    pending.pick(&doc, body);
    assert_eq!(
        pending.spec().expect("both seated"),
        BooleanSpec::Subtract {
            from: port(SplitHalf::Below),
            tool: vec![body.into()],
        }
    );
    let outcome = session.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Union(vec![port(SplitHalf::Above), port(SplitHalf::Below)]),
        relates: Vec::new(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
}

/// **A session op's body read that names a variable is read as that
/// variable's output, and one that names no output refuses typed**: a
/// Place of a body read by its variable lands, and a Place of a
/// selection refuses `NotABodyRead`.
#[test]
fn a_body_read_by_variable_lands_and_a_selection_refuses_typed() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    session.pump();
    let var = session
        .committed_doc()
        .read_of_node(body)
        .expect("a box defines one body");
    let placed = session.perform(
        SessionOp::place_where_it_stands(session.committed_doc(), Operand::Var(var))
            .expect("a body in a space"),
    );
    assert!(placed.refusal.is_none(), "{:?}", placed.refusal);
    let refused = session.perform(
        SessionOp::place_where_it_stands(
            session.committed_doc(),
            Operand::Select {
                body: Box::new(body.into()),
                names: Vec::new(),
            },
        )
        .expect("a body in a space"),
    );
    assert!(
        matches!(refused.refusal, Some(Refusal::NotABodyRead { .. })),
        "{:?}",
        refused.refusal
    );
}

/// **A pattern of one half of a split re-points neither half's copy**:
/// two placements draw the two halves of a split, and a pattern of the
/// lower half picked as itself repeats that half alone and writes no
/// placement's source (Ev, PR 6353).
#[test]
fn a_pattern_of_one_half_of_a_split_re_points_neither_copy() {
    let tol = Tol::witness();
    let (session, _, split) = common::drawn::split_box(A, tol);
    let at = common::drawn::translated([0.1, 0.0, 0.0]);
    let (session, upper) = common::drawn::half_placed(&session, split, SplitHalf::Above, &at, tol);
    let (mut session, lower) =
        common::drawn::half_placed(&session, split, SplitHalf::Below, &at, tol);
    let doc = session.committed_doc();
    let above = doc.output(split, SplitHalf::Above.port());
    let below = Operand::output(split, SplitHalf::Below.port());
    let moved = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: below,
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Y),
                spacing: len(A[1] * 2.0),
            },
        },
    );
    let doc = session.committed_doc();
    let read = |placement| match doc.node(placement) {
        Some(Node::Place { source, .. }) => Some(doc.through_sources(source.read).read),
        other => panic!("the placement stands, not {other:?}"),
    };
    assert_eq!(
        [read(upper), read(lower)],
        [above, doc.output(split, SplitHalf::Below.port())],
        "each copy keeps its half: the pattern re-points no placement"
    );
    assert_eq!(
        doc.copied_read(moved).map(|s| doc.through_sources(s).read),
        doc.output(split, SplitHalf::Below.port()),
        "the family repeats the lower half alone"
    );
}

/// **A re-point that would strand a pick refuses, typed, and records
/// nothing.** A `⊔` of two placed boxes is placed in the world, and a
/// pick of its first piece is placed beside it. The union of the `⊔`
/// with the second box writes no placement; re-pointing the `⊔`'s world
/// copy onto the union, which holds no pieces, is refused: a pick is
/// never re-pointed, so the re-point refuses rather than leave the pick
/// naming a piece its copy no longer holds.
#[test]
fn a_combine_that_would_strand_a_pick_refuses_typed() {
    use pncad::document::VarId;
    let tol = Tol::witness();
    let mut session = session(tol);
    let a = common::xy_box_in(&mut session, A);
    let b = common::xy_box_in(&mut session, B);
    // Both placed into the world by hand.
    let (doc, _) = common::world_copy(session.committed_doc(), a, tol);
    let (doc, _) = common::world_copy(&doc, b, tol);
    let copy = |body| {
        doc.output(common::copy_of(&doc, body), 0)
            .expect("a world copy")
    };
    let (a_copy, b_copy) = (copy(a), copy(b));
    let place = |read: Operand| {
        Node::place(
            BodyRead::plain(read),
            Operand::Var(VarId::WORLD),
            pncad::document::stand().bundle(),
        )
    };
    let (doc, seat) = crate::fixture::insert(
        doc.clone(),
        Node::Assemble {
            members: Bodies::spelled(vec![
                BodyRead::plain(Operand::Var(a_copy)),
                BodyRead::plain(Operand::Var(b_copy)),
            ]),
        },
    );
    let (doc, held) = crate::fixture::insert(doc, place(Operand::Node(seat)));
    let (doc, _) =
        crate::fixture::insert(doc, place(Operand::pick(Operand::Node(held), vec![a_copy])));
    let mut session = crate::common::inline_without_door(doc, tol);
    session.pump();
    let combine = common::named(&session, BooleanSpec::Union(vec![seat.into(), b.into()]));
    let union = session_insert(&mut session, combine);
    let doc = session.committed_doc();
    assert_eq!(
        doc.copied_read(held).map(|s| doc.through_sources(s).read),
        doc.output(seat, 0),
        "the union writes no placement"
    );
    assert_eq!(
        viewer::world::repoint_offer(
            doc,
            &session.run_standing(),
            union,
            pncad::geom_core::Tol::witness()
        ),
        None,
        "the union is built on a copy, so it offers no re-point"
    );
    let seat_body = doc.output(seat, 0).expect("the `⊔`'s body");
    let steps = session.history().len();
    let out = session.perform(SessionOp::RepointPlacements {
        source: doc.sources_of(seat_body)[0],
        onto: union.into(),
    });
    assert!(
        matches!(
            &out.refusal,
            Some(Refusal::StrandedPick { copy, .. }) if copy.id() == held
        ),
        "{:?}",
        out.refusal
    );
    assert_eq!(session.history().len(), steps, "nothing recorded");
}

/// A face picked through the session's real ray path, looking straight
/// up at `(x, y)` from below.
fn picked_from_below(session: &DocSession, x: f64, y: f64) -> Selection {
    Selection::Face(common::asm::pick_face(session, &common::asm::up_at(x, y)))
}

/// The boolean tool, opened under `op` and fed `picks` through the
/// tools' own selection door, as the viewport and the graph feed it.
fn boolean_fed(doc: &Doc<ProfileProgram>, op: BooleanOp, picks: Vec<Selection>) -> BooleanTool {
    let mut tools = Tools::new();
    tools.open(ToolKind::Boolean);
    if let Some(tool) = tools.boolean_mut() {
        tool.set_operation(op);
    }
    let picks: Vec<SessionOp> = picks.into_iter().map(SessionOp::Select).collect();
    let _ = tools.feed(doc, Err(viewer::pickcache::NotIndexed::Absent), &picks);
    tools.boolean().expect("the boolean tool is open")
}

/// Member `at` of the family `pattern`, read by its index.
fn member(pattern: RecipeNodeId, at: i64) -> BodyRead<Formula> {
    BodyRead::indexed(Operand::Node(pattern), vec![Formula::count(at)])
}

/// **The union of a split's two halves, each clicked in the viewport**:
/// the boolean tool reads one half by each pick's port, its line names
/// both halves, and the union it commits is the whole box again.
#[test]
fn the_boolean_tool_unions_a_splits_two_halves_picked_in_the_viewport() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, A);
    let plane = common::cut_across(&session, body, A[2] / 4.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: body.into(),
            plane,
        },
    );
    session.pump();
    let picks = vec![
        picked_from_above(&session, 0.0, 0.0),
        picked_from_below(&session, 0.0, 0.0),
    ];
    let doc = session.committed_doc().clone();
    let tool = boolean_fed(&doc, BooleanOp::Union, picks);
    let port = |h: SplitHalf| BodyRead::plain(Operand::output(split, h.port()));
    assert_eq!(
        tool.spec().expect("both halves held"),
        BooleanSpec::Union(vec![port(SplitHalf::Above), port(SplitHalf::Below)]),
        "the ray from above met the upper half, the ray from below the lower"
    );
    let line = viewer::nodes::said(&tool.line(Speaker::of(&doc)));
    assert!(
        line.contains("above half") && line.contains("below half"),
        "the panel names both halves: {line}"
    );
    let union = session_insert(&mut session, tool.op().expect("committable"));
    let whole = A[0] * A[1] * A[2];
    assert_volume(&mut session, union, whole, tol);
}

/// Box `B` moved to stand inside member 1 of [`box_and_pattern`]'s row
/// (member 0 at the origin, member 1 `2·A[0]` along +x): the session,
/// the pattern and the moved box.
fn pattern_and_box_inside_member_one(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let (mut session, _, pattern) = box_and_pattern(tol);
    let raw = common::xy_box_in(&mut session, B);
    let inner = common::moved_to(&mut session, raw, [A[0] * 2.0, 0.0, 0.002]);
    let home = session
        .committed_doc()
        .node_space(pattern)
        .expect("the pattern's space");
    common::into_space(&mut session, inner, home);
    session.pump();
    (session, pattern, inner)
}

/// **A pattern's member clicked in the viewport is read by its index**
/// where the member row or the seat asks for one: a union's member reads
/// the family whole until the row chooses `pattern[k]`, a subtraction's
/// kept body reads `pattern[k]` for the member the ray met, the panel line
/// spells that index, and the committed result's volume is that
/// member's arithmetic — `B` stands inside member 1 alone, so the union
/// of member 0 and `B` is the two volumes apart, and member 1 with `B`
/// cut away is the box less `B`.
#[test]
fn a_boolean_reads_the_pattern_member_picked_in_the_viewport() {
    let tol = Tol::witness();
    let (one, small) = (A[0] * A[1] * A[2], B[0] * B[1] * B[2]);

    let (mut session, pattern, inner) = pattern_and_box_inside_member_one(tol);
    let doc = session.committed_doc().clone();
    let picks = vec![
        picked_from_above(&session, 0.0, 0.0),
        Selection::Node(inner),
    ];
    let mut tool = boolean_fed(&doc, BooleanOp::Union, picks);
    assert_eq!(
        tool.spec().expect("both held"),
        BooleanSpec::Union(vec![pattern.into(), inner.into()]),
        "a member seat reads the family the ray met whole"
    );
    // The member row narrows it to the member the ray met.
    tool.choose_member(0, vec![0]);
    assert_eq!(
        tool.spec().expect("both held"),
        BooleanSpec::Union(vec![member(pattern, 0), inner.into()]),
        "the member chosen, by its index"
    );
    let line = viewer::nodes::said(&tool.line(Speaker::of(&doc)));
    assert!(line.contains("[0]"), "the panel spells the index: {line}");
    let union = session_insert(&mut session, tool.op().expect("committable"));
    assert_volume(&mut session, union, one + small, tol);

    let (mut session, pattern, inner) = pattern_and_box_inside_member_one(tol);
    let doc = session.committed_doc().clone();
    // Clear of `B`'s footprint, so the ray meets member 1's top.
    let picks = vec![
        picked_from_above(&session, A[0] * 2.0 - 0.015, 0.0),
        Selection::Node(inner),
    ];
    let tool = boolean_fed(&doc, BooleanOp::Subtract, picks);
    assert_eq!(
        tool.spec().expect("both seated"),
        BooleanSpec::Subtract {
            from: member(pattern, 1),
            tool: vec![inner.into()],
        },
        "the body kept is the member the ray met"
    );
    let cut = session_insert(&mut session, tool.op().expect("committable"));
    assert_volume(&mut session, cut, one - small, tol);
}

/// **A relation over one copy of a family names the copy**: the control
/// that places two members of one pattern says which two, and not the
/// pattern twice.
#[test]
fn a_relation_over_a_member_names_which_member() {
    let tol = Tol::witness();
    let (session, body, pattern) = box_and_pattern(tol);
    let doc = session.committed_doc();
    let into = doc.output(body, 0).expect("the box's body");
    let place = |at| viewer::session::Relation::Place {
        body: member(pattern, at),
        into,
    };
    let words = viewer::combine::relating_words(doc, BooleanOp::Union, &[place(0), place(1)])
        .expect("two relations");
    assert!(words.contains("[0]") && words.contains("[1]"), "{words}");
}

/// **A family picked in the graph is read whole, and a member chosen
/// reads that member alone**: a graph pick names the node, so a boolean
/// seat reads every member (`D10 [repetition]`) and the line says so;
/// choosing a member, by the index values the family enumerates,
/// re-reads the seat as that member, in a union and in a subtraction
/// alike. A seat of another tool reads the family whole, as before.
#[test]
fn a_family_picked_in_the_tree_is_read_whole_until_a_member_is_chosen() {
    let tol = Tol::witness();
    let (session, _, pattern) = box_and_pattern(tol);
    let doc = session.committed_doc().clone();
    let mut tool = boolean_fed(&doc, BooleanOp::Union, vec![Selection::Node(pattern)]);
    assert_eq!(tool.family_picks(), vec![(0, pattern)]);
    assert_eq!(
        tool.spec().expect("held whole"),
        BooleanSpec::Union(vec![pattern.into()]),
        "the family whole"
    );
    let line = viewer::nodes::said(&tool.line(Speaker::of(&doc)));
    assert!(line.contains("every member"), "{line}");
    let members = viewer::world::members_of(&doc, pattern).expect("a family of two");
    assert_eq!(members, [vec![0], vec![1]], "one index, its two values");
    tool.choose_member(0, members[1].clone());
    assert_eq!(
        tool.spec().expect("chosen"),
        BooleanSpec::Union(vec![member(pattern, 1)])
    );
    assert!(viewer::nodes::said(&tool.line(Speaker::of(&doc))).contains("[1]"));
    tool.choose_member(0, members[0].clone());
    assert_eq!(
        tool.spec().expect("re-chosen"),
        BooleanSpec::Union(vec![member(pattern, 0)]),
        "a member read re-chooses"
    );

    let mut pair = boolean_fed(
        &doc,
        BooleanOp::Subtract,
        vec![Selection::Node(pattern), Selection::Node(pattern)],
    );
    pair.choose_member(0, vec![0]);
    pair.choose_member(1, vec![1]);
    assert_eq!(
        pair.spec().expect("both seated"),
        BooleanSpec::Subtract {
            from: member(pattern, 0),
            tool: vec![member(pattern, 1)],
        }
    );

    let mut patterned = PatternTool::new();
    patterned.pick(&doc, pattern);
    assert_eq!(
        patterned.seats().read(0),
        Some(Operand::Node(pattern)),
        "a seat reading the family whole is unchanged"
    );
}

/// Box `A` placed into the world, then patterned twice along +x: the
/// world copy re-pointed to the family. Answers the session, the world
/// copy and the pattern.
fn world_copied_pattern(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let (mut session, (body, copy)) = session_with_box_in_world(tol);
    let pattern = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(A[0] * 2.0),
            },
        },
    );
    (session, copy, pattern)
}

/// **A member picked on a family drawn as itself is read as that
/// member, beside a world copy of its body**: the body has a world copy,
/// and a pattern of the body picked as itself writes no placement (Ev,
/// PR 6353), so the family is drawn in the body's own space as itself
/// and nothing reads it along a seen path. A pick on its member 1 at a
/// union's member seat reads the family whole, the member row narrows it
/// to `pattern[1]`, and the union of it leaves the world copy placing
/// the body.
#[test]
fn a_member_picked_on_a_family_drawn_as_itself_reads_that_member() {
    let tol = Tol::witness();
    let (mut session, copy, pattern) = world_copied_pattern(tol);
    let body = viewer::world::original_of(session.committed_doc(), copy);
    let other = common::xy_box_in(&mut session, B);
    session.pump();
    let doc = session.committed_doc().clone();
    let picks = vec![
        picked_from_above(&session, A[0] * 2.0, 0.0),
        Selection::Node(other),
    ];
    let mut tool = boolean_fed(&doc, BooleanOp::Union, picks);
    assert_eq!(
        tool.spec().expect("both held"),
        BooleanSpec::Union(vec![pattern.into(), other.into()]),
        "a member seat reads the family whole"
    );
    tool.choose_member(0, vec![1]);
    assert_eq!(
        tool.spec().expect("both held"),
        BooleanSpec::Union(vec![
            viewer::combine::member_read(Operand::Node(pattern), &[1]),
            other.into(),
        ]),
        "member 1 of the family drawn as itself"
    );
    let combine = common::named(&session, tool.spec().expect("both held"));
    let union = session_insert(&mut session, combine);
    let doc = session.committed_doc();
    assert_eq!(
        doc.copied_read(copy).map(|s| doc.through_sources(s).read),
        doc.output(body, 0),
        "the world copy still places the body"
    );
    assert!(
        viewer::world::is_drawn(doc, &session.run_standing(), union),
        "the union is drawn"
    );
}

/// **A split of a family is refused at its target** (D10
/// `[repetition]`): a split's target takes one body, so a family its
/// binder yields, handed to it whole, is refused at the body gate, as
/// the door refuses it by kind; the split of each member is written as a binder,
/// `{k in xs: split(xs[k])}`. Red if the door splits a family whole.
#[test]
fn a_split_of_a_family_is_refused_at_its_target() {
    let tol = Tol::witness();
    let (mut session, body, pattern) = box_and_pattern(tol);
    let plane = common::cut_across(&session, body, A[2] / 4.0);
    let outcome = session.perform(SessionOp::AddSplit {
        target: pattern.into(),
        plane,
    });
    assert!(
        matches!(
            &outcome.refusal,
            Some(Refusal::WrongNodeKind {
                wanted: NodeKindWanted::Body,
                ..
            })
        ),
        "refused at the body gate: {:?}",
        outcome.refusal
    );
}

/// **A grid's member is read at both its indices, in the order the
/// family enumerates them**: box `C` stands inside member `(i, j) =
/// (1, 2)` of a 2 × 3 grid alone, and the member a viewport pick there
/// reads, with `C` cut away, is the box less `C` — red if the drawn
/// body order, [`viewer::world::members_of`]'s order and the read's
/// indices disagree, since any other member holds none of `C`.
#[test]
fn a_grid_member_is_read_at_both_its_indices() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, A);
    let (i, j) = (
        pncad::document::VarName::new("i").expect("a name"),
        pncad::document::VarName::new("j").expect("a name"),
    );
    let mut doc = session.committed_doc().clone();
    for (name, count, within) in [(&i, 2, None), (&j, 3, Some(&i))] {
        doc = pncad::document::apply(
            &doc,
            &pncad::pattern::index_decl(name.clone(), Formula::count(count), within),
            tol,
        )
        .expect("an index declares")
        .doc;
    }
    let (step_i, step_j) = (A[0] * 2.0, A[1] * 2.0);
    let space = doc.node_space(block).expect("the block's space");
    let grid = pncad::pattern::grid(
        (
            &i,
            (
                pncad::pattern::RowDirection::Axis(pncad::document::TargetAxis::X),
                len(step_i),
            ),
        ),
        (
            &j,
            (
                pncad::pattern::RowDirection::Axis(pncad::document::TargetAxis::Y),
                len(step_j),
            ),
        ),
        BodyRead::plain(Operand::from(block)),
        Operand::Var(space),
        None,
    )
    .expect("length pitches");
    let (doc, grid) = common::inserted(&doc, grid, tol);
    // The grid's binder yields its copies (D10 `[repetition]`).
    let doc = {
        let binder = doc.var_named(i.as_str()).expect("the outer index");
        let copies = doc.output(grid, 0).expect("the grid's copies");
        pncad::document::apply(&doc, &pncad::pattern::yields_edit(binder, &[copies]), tol)
            .expect("the binder yields the grid")
            .doc
    };
    let mut session = crate::common::inline_without_door(doc, tol);
    let raw = common::xy_box_in(&mut session, B);
    let inner = common::moved_to(&mut session, raw, [step_i, 2.0 * step_j, 0.002]);
    common::into_space(&mut session, inner, space);
    session.pump();
    let doc = session.committed_doc().clone();
    assert_eq!(
        viewer::world::members_of(&doc, grid).map(|members| members.len()),
        Some(6),
        "two by three"
    );
    let picks = vec![
        picked_from_above(&session, step_i - 0.015, 2.0 * step_j),
        Selection::Node(inner),
    ];
    let tool = boolean_fed(&doc, BooleanOp::Subtract, picks);
    assert_eq!(
        tool.spec().expect("both seated"),
        BooleanSpec::Subtract {
            from: viewer::combine::member_read(grid, &[1, 2]),
            tool: vec![inner.into()],
        },
        "the member the ray met, at (i, j)"
    );
    let cut = session_insert(&mut session, tool.op().expect("committable"));
    let (one, small) = (A[0] * A[1] * A[2], B[0] * B[1] * B[2]);
    assert_volume(&mut session, cut, one - small, tol);
}

/// **A member read keeps its index across a change of operation**, as a
/// split's half keeps its port: a union's member, a viewport pick read
/// whole and narrowed to member 1 by the member row, re-seats as the
/// body kept, and back. Unnarrowed, the click is decided again for the
/// body kept, which reads the member clicked.
#[test]
fn the_boolean_tools_member_reads_carry_across_the_operation() {
    let tol = Tol::witness();
    let (session, pattern, inner) = pattern_and_box_inside_member_one(tol);
    let doc = session.committed_doc().clone();
    let picks = vec![
        picked_from_above(&session, A[0] * 2.0 - 0.015, 0.0),
        Selection::Node(inner),
    ];
    let mut whole = boolean_fed(&doc, BooleanOp::Union, picks.clone());
    whole.set_operation(BooleanOp::Subtract);
    assert_eq!(
        whole.spec().expect("seated"),
        BooleanSpec::Subtract {
            from: member(pattern, 1),
            tool: vec![inner.into()],
        },
        "a click read whole at a member is decided again at the body kept: the member clicked"
    );
    let mut tool = boolean_fed(&doc, BooleanOp::Union, picks);
    tool.choose_member(0, vec![1]);
    tool.set_operation(BooleanOp::Subtract);
    assert_eq!(
        tool.spec().expect("seated"),
        BooleanSpec::Subtract {
            from: member(pattern, 1),
            tool: vec![inner.into()],
        },
        "members to seats keep the index"
    );
    tool.set_operation(BooleanOp::Intersect);
    assert_eq!(
        tool.spec().expect("members"),
        BooleanSpec::Intersect(vec![member(pattern, 1), inner.into()]),
        "seats to members keep it"
    );
}

/// **Every seat reads a member exactly where its door takes one**: a
/// viewport pick on member 1 of a family nothing copies reads `[1]` at
/// a seat [`Seat::reads_member`] says reads one and that takes no family
/// whole ([`Seat::takes_every`] false: the body kept), the family whole
/// at a member and a subtract's tool until the member row chooses `[1]`,
/// and the family whole at every other; and the boolean
/// door commits a member read at each of its seats. The match is
/// exhaustive, so a seat added to the vocabulary is a seat this row has
/// to place.
#[test]
fn every_seat_reads_a_member_exactly_where_its_door_takes_one() {
    let tol = Tol::witness();
    let (mut session, body, pattern) = box_and_pattern(tol);
    session.pump();
    let doc = session.committed_doc().clone();
    let Selection::Face(face) = picked_from_above(&session, A[0] * 2.0, 0.0) else {
        unreachable!("the helper answers a face")
    };
    for seat in Seat::ALL {
        let mut seats = viewer::seats::Seats::one(seat);
        seats.pick_at(&doc, face.node, Some(face.body));
        let picked = seats.body_read(0).expect("seated");
        let want = if seat.reads_member() && !seat.takes_every() {
            member(pattern, 1)
        } else {
            pattern.into()
        };
        assert_eq!(picked, want, "the {} seat, as picked", seat.name());
        // The member row narrows a family read to one member.
        seats.choose_member(0, vec![1]);
        let read = seats.body_read(0).expect("seated");
        let want = if seat.reads_member() {
            member(pattern, 1)
        } else {
            pattern.into()
        };
        assert_eq!(read, want, "the {} seat, a member chosen", seat.name());
        let spec = match seat {
            Seat::Member => Some(BooleanSpec::Union(vec![read, body.into()])),
            Seat::SubtractFrom => Some(BooleanSpec::Subtract {
                from: read,
                tool: vec![body.into()],
            }),
            Seat::SubtractTool => Some(BooleanSpec::Subtract {
                from: body.into(),
                tool: vec![read],
            }),
            // Each of these ops holds an `Operand`, which has no member.
            Seat::SplitTarget
            | Seat::PatternBody
            | Seat::PartInstance
            | Seat::MirrorBody
            | Seat::AssertedFirst
            | Seat::AssertedSecond
            | Seat::LoftSection
            | Seat::ShelledBody
            | Seat::DraftedBody
            | Seat::MouldedBody
            | Seat::Profile
            | Seat::Path
            | Seat::Referenced => None,
        };
        if let Some(spec) = spec {
            let mut session = crate::common::inline_without_door(doc.clone(), tol);
            let out = session.perform(SessionOp::AddBoolean {
                spec,
                relates: Vec::new(),
            });
            assert!(
                out.refusal.is_none(),
                "the {} door takes the member: {:?}",
                seat.name(),
                out.refusal
            );
        }
    }
}

/// **A pick on one member's half reads that half of that member**: of a
/// family split member by member, which nothing copies, the upper half of
/// member 1 at the seat a subtract cuts, and the subtract of it lands. A
/// seat for a list takes that half of every member until the row chooses
/// one, and so does the split picked in the graph once its half is chosen.
///
/// Red if the pick reads that half of the whole family, which the cut
/// refuses.
#[test]
fn a_pick_on_a_members_half_reads_that_half_of_that_member() {
    use pncad::document::{BodyRead, Formula, Operand};
    let tol = Tol::witness();
    let (mut session, body, pattern) = box_and_pattern(tol);
    session.pump();
    let plane = common::cut_across(&session, body, A[2] / 4.0);
    let split = session_insert(
        &mut session,
        SessionOp::EachMember(viewer::session::EachMember::Split {
            target: pattern.into(),
            plane,
        }),
    );
    session.pump();
    let doc = session.committed_doc().clone();
    let Selection::Face(face) = picked_from_above(&session, A[0] * 2.0, 0.0) else {
        unreachable!("the helper answers a face")
    };
    let half = Operand::output(split, SplitHalf::Above.port());
    let of_one = BodyRead::indexed(half.clone(), vec![Formula::count(1)]);
    let picked = |seat| {
        let mut seats = viewer::seats::Seats::one(seat);
        seats.pick_at(&doc, face.node, Some(face.body));
        seats
    };
    let cut = picked(Seat::SubtractFrom).body_read(0).expect("seated");
    assert_eq!(cut, of_one, "the body cut");
    let mut tool = picked(Seat::SubtractTool);
    assert_eq!(tool.body_read(0), Some(BodyRead::plain(half)), "a tool");
    tool.choose_member(0, vec![1]);
    assert_eq!(tool.body_read(0), Some(of_one.clone()), "a member chosen");
    let mut graph = viewer::seats::Seats::one(Seat::SubtractTool);
    graph.pick_at(&doc, split, None);
    graph.choose_half(0, SplitHalf::Above);
    graph.choose_member(0, vec![1]);
    assert_eq!(graph.body_read(0), Some(of_one), "in the graph");
    let out = session.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Subtract {
            from: cut,
            tool: vec![body.into()],
        },
        relates: Vec::new(),
    });
    assert!(out.refusal.is_none(), "it cuts: {:?}", out.refusal);
}

/// **A pattern of a world copy stands in the world, and a pick on its
/// member seats the pattern**
/// (`work/placing/a-pattern-of-a-copy-is-read-as-a-copy-of-its-source.md`,
/// built by PR 6581): the pattern tool picked on the copy seats the copy
/// (Ev, PR 6353), and a viewport pick on the pattern's member 1 seats
/// the pattern, never the copy it replicates: every member at a union's
/// seat, until the member row chooses one, though the product shows the
/// family.
#[test]
fn a_pick_on_a_pattern_of_a_world_copy_seats_the_pattern() {
    let tol = Tol::witness();
    let (mut session, (_, copy)) = session_with_box_in_world(tol);
    let doc = session.committed_doc().clone();
    let mut tools = Tools::new();
    tools.open(ToolKind::Pattern);
    let _ = tools.feed(
        &doc,
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(picked_from_above(&session, 0.0, 0.0))],
    );
    assert_eq!(
        tools.pattern().and_then(|t| t.input()),
        Some(copy),
        "the pattern tool seats the copy"
    );
    let pattern = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: copy.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(A[0] * 2.0),
            },
        },
    );
    let other = common::xy_box_in(&mut session, B);
    session.pump();
    let doc = session.committed_doc().clone();
    assert_eq!(doc.node_space(pattern), Some(pncad::document::VarId::WORLD));
    let mut tool = boolean_fed(
        &doc,
        BooleanOp::Union,
        vec![
            picked_from_above(&session, A[0] * 2.0, 0.0),
            Selection::Node(other),
        ],
    );
    assert_eq!(
        tool.spec().expect("both held"),
        BooleanSpec::Union(vec![pattern.into(), other.into()]),
        "the member's pick seats the pattern"
    );
    tool.choose_member(0, vec![1]);
    assert_eq!(
        tool.spec().expect("both held"),
        BooleanSpec::Union(vec![
            viewer::combine::member_read(pattern, &[1]),
            other.into(),
        ]),
        "the row chooses one member of it"
    );
}

/// **A transform of a pattern is a family, at every seat**: box →
/// pattern × 2 → its transform, written as a binder over the pattern
/// (D10 `[repetition]`). The body gate refuses it named alone, as the
/// door refuses a family at a seat for one body; a union's member seat
/// takes it whole and evaluates. Red if the gate admits a read the
/// door then refuses.
#[test]
fn a_transform_of_a_pattern_seats_where_evaluation_takes_it() {
    let tol = Tol::witness();
    let (session, body, pattern) = box_and_pattern(tol);
    // The transform of the pattern, written as a binder over it.
    let (doc, moved) = crate::fixture::family_of_members(
        session.committed_doc().clone(),
        pattern,
        vec![(
            pncad::document::Coord::slide(pncad::document::TargetAxis::Y),
            common::len(A[1] * 2.0),
        )],
    );
    assert!(
        !viewer::session::admits(&doc, moved, NodeKindWanted::Body),
        "the body gate refuses the family named alone"
    );
    assert!(
        viewer::session::admits(&doc, moved, NodeKindWanted::Instances),
        "and admits it as a family"
    );
    let mut session = crate::common::inline_without_door(doc, tol);
    let out = session.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Union(vec![moved.into(), body.into()]),
        relates: Vec::new(),
    });
    assert!(
        out.refusal.is_none(),
        "a union takes the family: {:?}",
        out.refusal
    );
    let made = out.made.expect("an authoring op made a node");
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    assert!(
        own_failure(eval, made).is_none(),
        "the union of the family evaluates: {:?}",
        own_failure(eval, made)
    );
}

/// **A subtraction's kept body re-picks onto another member of a
/// family, and the member's index is written with it**: box `B` stands
/// inside member 1 of a pattern alone, and `pattern[0] − B` keeps all of
/// member 0. The re-pick tool, opened on the subtraction's `from`, takes
/// member 1 where the picture stands before the subtraction; its commit
/// writes the read and the seat's index in one step, and the result is
/// member 1 less `B`.
///
/// *Breaks if* the re-pick drops the member's index (the seat would go
/// on reading member 0), or writes it in a second history step.
#[test]
fn a_subtractions_kept_body_re_picks_onto_another_member_at_its_index() {
    let tol = Tol::witness();
    let (one, small) = (A[0] * A[1] * A[2], B[0] * B[1] * B[2]);
    let (mut session, pattern, inner) = pattern_and_box_inside_member_one(tol);
    let cut = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: member(pattern, 0),
                tool: vec![inner.into()],
            },
            relates: Vec::new(),
        },
    );
    assert_volume(&mut session, cut, one, tol);

    crate::re_pick_holds_its_read::assert_opens_on_what_it_reads(&session, &["body"]);
    let mut tools = Tools::new();
    tools.open_repick(
        viewer::combine::RepickTool::aimed(
            session.committed_doc(),
            cut,
            OperandSlot::From,
            session.tol(),
        )
        .expect("a subtraction's kept body re-picks"),
    );
    common::stand_as_the_tool_does(&mut session, &tools);
    // Clear of `B`'s footprint, so the ray meets member 1's top.
    let pick = picked_from_above(&session, A[0] * 2.0 - 0.015, 0.0);
    let declined = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(pick)],
    );
    assert!(declined.is_empty(), "{declined:?}");
    let op = tools
        .repick()
        .expect("the re-pick tool is open")
        .op(session.committed_doc(), session.evaluation())
        .expect("a member is held");
    assert!(
        matches!(
            &op,
            SessionOp::Repick {
                pick: viewer::session::Repicked::Read(read),
                ..
            } if *read == member(pattern, 1)
        ),
        "the member the ray met, by its index: {op:?}"
    );
    let steps = session.history().len();
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(session.history().len(), steps + 1, "one history step");
    assert_volume(&mut session, cut, one - small, tol);
}

/// **A re-pick whose node is undone away closes, and says so**: the
/// tool open on a split's plane, the split undone. The survival step
/// closes the tool with `RepickEvent::NodeGone`, said in the panel's
/// words, rather than leaving a commit open that could only be refused;
/// the picture the tool stood before the split stands at the end again.
#[test]
fn a_re_pick_whose_node_is_undone_away_closes_and_says_so() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, A);
    let plane = common::cut_across(&session, block, 0.005);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: block.into(),
            plane,
        },
    );
    let mut tools = Tools::new();
    tools.open_repick(
        viewer::combine::RepickTool::aimed(
            session.committed_doc(),
            split,
            OperandSlot::Tool,
            session.tol(),
        )
        .expect("a split's plane re-picks"),
    );
    common::stand_as_the_tool_does(&mut session, &tools);
    assert_eq!(session.display().before(), &BTreeSet::from([split]));
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    session.pump();
    assert_eq!(
        session.display().before(),
        &BTreeSet::new(),
        "a picture before a node gone stands at the end"
    );
    let notices = tools.reconcile(session.committed_doc(), session.landed_pair());
    assert_eq!(tools.open_kind(), None, "the tool closed");
    let [viewer::tools::ToolNotice::Repick(viewer::combine::RepickEvent::NodeGone { node, .. }, _)] =
        &notices[..]
    else {
        panic!("one notice, the node gone: {notices:?}")
    };
    assert_eq!(node.id(), split);
    let said = notices[0].to_string();
    assert!(
        said.starts_with("re-pick tool: ")
            && said.contains("is gone, so its tool has nothing to write: the tool closed"),
        "the tool's name once, as its prefix: {said}"
    );
}

/// **The error `id` itself failed with**: `Some` exactly where its
/// standing is `Failed` (a poisoned node's cause is its ancestor's).
fn own_failure(
    ev: &pncad::document::Evaluation<f64>,
    id: pncad::document::RecipeNodeId,
) -> Option<&pncad::document::NodeError> {
    match ev.usable(id) {
        Err(pncad::document::NodeStanding::Failed { .. }) => ev.node_error(id),
        _ => None,
    }
}
