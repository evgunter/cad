//! **A gesture on a copy reads the copy; a gesture on a body offers the
//! re-point; a delete splices by continuation** (Ev, `[ev]` PR 6353; PR
//! 6580's recommendation: every placement is a copy to the viewer).
//!
//! - A feature picked on a placed copy reads that copy alone, in its
//!   space: no placement's source is written, the other copies are
//!   untouched, and the result says it belongs to that copy, with a way
//!   to the original body (`viewer::frame::placement_offers`).
//! - A feature on a body picked as itself makes a new body and offers,
//!   as one explicit step, to re-point the variable the body's
//!   placements share onto it (`SessionOp::RepointPlacements`).
//! - A placement Place makes in the body's own space is a copy like any
//!   other: badged, listed, and the way to its body.
//! - A delete hands each reader of the deleted node to the body it
//!   continues (`editor_core::continuation::splice`), so adding a feature and
//!   deleting it leaves the document as it was.
//!
//! The delete rows keep PR 6280's review probes, re-spelled to the
//! ruled behaviour.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use common::drawn;
use common::{displayed_face_at, len, plate_index};
use pncad::document::Bodies;
use pncad::document::{
    AuthoredNode, Doc, DocEdit, Formula, Node, Operand, OperandSlot, ProfileProgram, RecipeNodeId,
    SlotId, VarId, VarName,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::nodes::RowStatus;
use viewer::session::{DocSession, FaceSelection, PatternRuleSpec, Selection, SessionOp};

/// The bracket: 20 × 20 × 10 mm, centred on its sketch origin.
const SIZE: [f64; 3] = [0.02, 0.02, 0.01];

/// **The document as a reader sees it**: every node written as authored
/// (anonymous reads as their definitions, so a re-minted selection
/// reads the same), the product, and what is drawn.
type World = (
    Vec<(RecipeNodeId, Option<AuthoredNode>)>,
    Option<VarId>,
    Vec<RecipeNodeId>,
);

fn world(doc: &Doc<ProfileProgram>) -> World {
    let mut ids = doc.ids().to_vec();
    ids.sort_unstable();
    (
        ids.into_iter()
            .map(|id| (id, doc.node(id).map(|node| node.written(doc))))
            .collect(),
        doc.product(),
        viewer::world::drawn_nodes(doc, &viewer::world::RunStanding::healthy()),
    )
}

/// **Every variable as the document holds it**: its id, its definition
/// and its name, in id order — what `world` cannot see of a named source.
fn var_table(doc: &Doc<ProfileProgram>) -> Vec<(VarId, pncad::document::VarDef, Option<VarName>)> {
    doc.var_ids()
        .iter()
        .map(|&id| {
            (
                id,
                doc.var(id).expect("live").def().clone(),
                doc.var_name(id).cloned(),
            )
        })
        .collect()
}

/// The body `copy` copies, through its source (VARIABLES VR4).
fn source_of(doc: &Doc<ProfileProgram>, copy: RecipeNodeId) -> Option<VarId> {
    doc.copied_read(copy)
        .map(|source| doc.through_sources(source).read)
}

/// Whether `edits` re-point a placement: write its source slot, or
/// redefine a source.
fn writes_a_source(edits: &[DocEdit<ProfileProgram>]) -> bool {
    edits.iter().any(|edit| {
        matches!(
            edit,
            DocEdit::SetParam {
                slot: SlotId::Operand(OperandSlot::Source),
                ..
            } | DocEdit::DefineVar {
                def: pncad::document::VarDecl::Source(_),
                ..
            }
        )
    })
}

/// The bracket, two world copies of it placed by hand through one named
/// source, `bracket = B` (the first at the identity, the second 0.1 m
/// along y), the product reading the first: the session, the bracket and
/// the two copies.
fn two_world_copies(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let mut session = common::inline_without_door(Doc::empty_derived("copy-reads", tol), tol);
    let body = common::xy_box_in(&mut session, SIZE);
    let doc = session.committed_doc().clone();
    let (doc, first) = common::world_copy(&doc, body, tol);
    let doc = named_source(&doc, first, "bracket", tol);
    let (doc, second) = viewer::test_support::inserted(
        &doc,
        common::world_place(Operand::Name(VarName::from_static("bracket"))),
        tol,
    );
    let doc = drawn::pinned(doc, second, &drawn::translated([0.0, 0.1, 0.0]));
    let mut session = common::inline_without_door(doc, tol);
    let product = session.perform(SessionOp::SetProduct {
        bodies: vec![Operand::Node(first)],
    });
    assert!(product.refusal.is_none(), "{:?}", product.refusal);
    session.pump();
    (session, body, first, second)
}

/// `doc` with the source `copy` reads named `name`, as the person names
/// it when the body is placed a second time (VR2).
fn named_source(
    doc: &Doc<ProfileProgram>,
    copy: RecipeNodeId,
    name: &'static str,
    tol: Tol,
) -> Doc<ProfileProgram> {
    let source = doc.copied_read(copy).expect("a placement reads a source");
    doc.apply(
        &DocEdit::RenameVar {
            var: source.into(),
            name: Some(VarName::from_static(name)),
        },
        tol,
    )
    .expect("the source is named")
    .doc
}

/// The vertical edges of `node`, by their names in the landed run.
fn lateral_edges(session: &DocSession, node: RecipeNodeId) -> Vec<StableName> {
    pncad::select::all_edges(session.evaluation().expect("landed"), node)
        .into_iter()
        .filter(|name| matches!(name.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        .collect()
}

/// `body`'s top cap, picked on the drawn `on`.
fn top(doc: &editor_core::ProfileDoc, body: RecipeNodeId, on: RecipeNodeId) -> FaceSelection {
    FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: body,
            path: vec![editor_core::test_support::cap_role(doc, body, CapEnd::End)],
        },
        node: on,
        body: 0,
    }
}

/// `body`'s `+x` wall picked on `on`, as a ray toward `−x` meets it.
fn plus_x_wall(session: &DocSession, y: f64) -> FaceSelection {
    let index = plate_index(session);
    displayed_face_at(session, &index, &common::along_x(-1.0, y, SIZE[2] / 2.0))
}

/// **How what a gesture made reads the copy it was picked on.**
#[derive(Clone, Copy)]
enum Reads {
    /// As a body: built on the copy, and said so with the way to the
    /// bracket.
    AsABody,
    /// Through a frame alone — a profile drawn on the copy's face: it
    /// reads the copy directly and nothing else placed, and is built on
    /// no copy, so the pane says nothing of one (`world::built_on_copy`:
    /// a body that reaches a copy only through a frame is not on it).
    ThroughAFrame,
}

/// The gestures a copy is picked for, each named, with how what it
/// made reads the copy ([`Reads`]) and whether deleting what it made is
/// its inverse (a pattern's, a split's and a fused pattern's is undo).
fn gestures_on(
    session: &DocSession,
    body: RecipeNodeId,
    copy: RecipeNodeId,
    other: RecipeNodeId,
) -> Vec<(&'static str, SessionOp, Reads, bool)> {
    let edge = lateral_edges(session, copy)[0].clone();
    let row = || PatternRuleSpec::Linear {
        direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
        spacing: len(2.0 * SIZE[0]),
    };
    vec![
        (
            "fillet",
            SessionOp::AddFillet {
                target: copy,
                radius: len(0.001),
                selection: vec![edge.clone()],
            },
            Reads::AsABody,
            true,
        ),
        (
            "chamfer",
            SessionOp::AddChamfer {
                target: copy,
                distance: len(0.001),
                selection: vec![edge],
            },
            Reads::AsABody,
            true,
        ),
        (
            "mirror",
            SessionOp::AddMirror {
                body: copy.into(),
                plane: viewer::session::ToolPlane::Face(plus_x_wall(session, 0.0)),
            },
            Reads::AsABody,
            true,
        ),
        (
            "draw on face",
            SessionOp::DrawOnFace {
                face: top(session.committed_doc(), body, copy),
                traced: Vec::new(),
                chains: vec![common::rectangle_chain([0.0, 0.0], 0.004, 0.004)],
            },
            Reads::ThroughAFrame,
            true,
        ),
        (
            "split",
            SessionOp::AddSplit {
                target: copy.into(),
                plane: common::cut_across(session, copy, SIZE[2] / 2.0),
            },
            Reads::AsABody,
            false,
        ),
        (
            "pattern",
            SessionOp::AddPattern {
                input: copy.into(),
                count: 2,
                rule: row(),
            },
            Reads::AsABody,
            false,
        ),
        (
            "fused pattern",
            SessionOp::AddFusedPattern {
                input: copy.into(),
                count: 2,
                rule: row(),
            },
            Reads::AsABody,
            false,
        ),
        (
            "combine with the other copy",
            SessionOp::AddBoolean {
                spec: viewer::session::BooleanSpec::Union(vec![copy.into(), other.into()]),
                relates: Vec::new(),
            },
            Reads::AsABody,
            false,
        ),
    ]
}

/// The bracket Placed twice in its own space, the second slid 0.1 m
/// along y: the session, the bracket and the two copies.
fn two_own_space_copies(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let mut session = common::inline_without_door(Doc::empty_derived("own-space", tol), tol);
    let body = common::xy_box_in(&mut session, SIZE);
    session.pump();
    let mut copies = Vec::new();
    for _ in 0..2 {
        let out = session.perform(common::place_named(
            session.committed_doc(),
            body,
            "bracket",
        ));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
        copies.push(out.made.expect("a placement"));
    }
    let op = common::placed_with(&mut session, copies[1], &common::slides([0.0, 0.1, 0.0]));
    assert!(session.perform(op).refusal.is_none());
    session.pump();
    (session, body, copies[0], copies[1])
}

/// [`two_world_copies`] with the product a `⊔` reading both.
fn two_world_copies_in_a_product(
    tol: Tol,
) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let (mut session, body, first, second) = two_world_copies(tol);
    let product = session.perform(SessionOp::SetProduct {
        bodies: vec![Operand::Node(first), Operand::Node(second)],
    });
    assert!(product.refusal.is_none(), "{:?}", product.refusal);
    session.pump();
    (session, body, first, second)
}

/// **Whether the pane says `node` is on the copy `copy` of `body`**, with
/// the way back to `body` ([`viewer::frame::placement_offers`]).
fn says_on_copy(doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: RecipeNodeId) -> bool {
    viewer::frame::placement_offers(
        doc,
        &viewer::world::RunStanding::healthy(),
        node,
        pncad::geom_core::Tol::witness(),
    )
    .iter()
    .any(|offer| {
        offer.said.contains(" alone") && offer.op == SessionOp::Follow(Selection::Node(body))
    })
}

/// **Every feature gesture picked on the first copy of `make`'s
/// fixture** reads that copy alone: no placement's source written, both
/// copies placing the bracket, the second drawn, and the node the
/// gesture made — the one the app selects after it, so the one the
/// pane speaks of — said to be on the first copy, with the way to the
/// bracket; a profile drawn on the copy's face reads the copy through
/// its frame alone, and is said to be on no copy ([`Reads`]). Deleting
/// what a fillet, a chamfer, a mirror or a drawing on a face made is the
/// identity; a split's, a pattern's, a fused pattern's and
/// a combine's inverse is one undo. Answers the failures.
fn every_gesture_on(
    make: impl Fn(Tol) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId),
) -> Vec<String> {
    let tol = Tol::witness();
    let mut bad = Vec::new();
    let (probe, body, first, second) = make(tol);
    let count = gestures_on(&probe, body, first, second).len();
    for at in 0..count {
        let (mut session, body, first, second) = make(tol);
        let (name, op, reads, inverse) = gestures_on(&session, body, first, second).swap_remove(at);
        let before = world(session.committed_doc());
        let read = session.committed_doc().output(body, 0);
        let out = session.perform(op);
        if let Some(refusal) = out.refusal {
            bad.push(format!("{name}: refused {refusal:?}"));
            continue;
        }
        session.pump();
        let doc = session.committed_doc();
        if writes_a_source(&out.committed) {
            bad.push(format!("{name}: wrote a source: {:?}", out.committed));
        }
        if [first, second].map(|copy| source_of(doc, copy)) != [read; 2] {
            bad.push(format!("{name}: a copy no longer places the bracket"));
        }
        let made = out.made.expect("made");
        match reads {
            Reads::AsABody => {
                // Built on the first copy, or on a family repeating it,
                // or the family itself.
                let repeats_first = |copy: RecipeNodeId| {
                    copy == first || source_of(doc, copy) == doc.output(first, 0)
                };
                let on_first = viewer::world::built_on_copy(doc, made)
                    .is_some_and(|(copy, _)| repeats_first(copy))
                    || repeats_first(made);
                if !on_first {
                    bad.push(format!("{name}: what it made does not read the first copy"));
                }
                if !says_on_copy(doc, made, body) {
                    bad.push(format!(
                        "{name}: the pane does not say the made node is on the copy, with \
                         the way to the bracket: {:?}",
                        viewer::frame::placement_offers(
                            doc,
                            &session.run_standing(),
                            made,
                            pncad::geom_core::Tol::witness()
                        )
                    ));
                }
            }
            Reads::ThroughAFrame => {
                let reads = doc.upstream(made);
                if !reads.contains(&first) || reads.contains(&second) || reads.contains(&body) {
                    bad.push(format!(
                        "{name}: what it made reads {reads:?}, not the first copy alone"
                    ));
                }
                if viewer::world::built_on_copy(doc, made).is_some()
                    || !viewer::frame::placement_offers(
                        doc,
                        &session.run_standing(),
                        made,
                        pncad::geom_core::Tol::witness(),
                    )
                    .is_empty()
                {
                    bad.push(format!(
                        "{name}: a profile on a copy's frame is said to be on a copy"
                    ));
                }
            }
        }
        for row in session.node_rows() {
            if row.status != RowStatus::Ok {
                bad.push(format!("{name}: {row:?}"));
            }
        }
        if inverse {
            let deleted = session.perform(SessionOp::DeleteNode { node: made });
            if let Some(refusal) = deleted.refusal {
                bad.push(format!("{name}: delete refused {refusal:?}"));
                continue;
            }
            if world(session.committed_doc()) != before {
                bad.push(format!("{name}: add then delete is not the identity"));
            }
        } else {
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
            if world(session.committed_doc()) != before {
                bad.push(format!("{name}: one undo does not restore"));
            }
        }
    }
    bad
}

/// **A feature picked on a world copy reads that copy alone** (Ev, PR
/// 6353), every gesture ([`every_gesture_on`]).
///
/// *Breaks if* a seat reads through a copy to its body (the result reads
/// the bracket, and the copies are re-pointed), a gesture writes a
/// placement, the made node does not say it is on the copy (or, drawn on
/// its face, reads more than the copy), or a delete is not the gesture's inverse.
#[test]
fn a_feature_picked_on_a_copy_reads_that_copy_alone() {
    let bad = every_gesture_on(two_world_copies);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The same over two copies Place made in the bracket's own space
/// (PR 6581's review, R1 and R2).
#[test]
fn a_feature_picked_on_an_own_space_copy_reads_that_copy_alone() {
    let bad = every_gesture_on(two_own_space_copies);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The same over two world copies the product `⊔` reads: the `⊔` seat
/// is the takeover's, and the delete hands it back (PR 6581's review,
/// R1).
#[test]
fn a_feature_picked_on_a_copy_in_the_product_reads_that_copy_alone() {
    let bad = every_gesture_on(two_world_copies_in_a_product);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **A feature on a body picked as itself offers the re-point, and
/// writes nothing to its placements** (Ev, PR 6353 and PR 6581): both
/// world copies read one named source, `bracket = B` (VARIABLES VR4). A
/// fillet of the bracket picked as itself makes `F = fillet(B)` and
/// writes no placement; `F` offers, as one explicit step, to redefine
/// `bracket` onto it. Accepted, it is one action, one `DefineVar` and the
/// `Rebind`s it owes: both copies place `F`, the product reading the
/// first copy still reads it, and one undo takes the re-point back alone.
///
/// *Breaks if* the gesture re-points silently, the offer is missing or
/// names another source, or the re-point is not one action of one
/// definition edit.
#[test]
fn a_feature_on_a_body_picked_as_itself_offers_the_re_point() {
    let tol = Tol::witness();
    let (mut session, body, first, second) = two_world_copies(tol);
    let doc = session.committed_doc();
    let shared = doc.output(body, 0).expect("the bracket's body");
    let bracket = doc.var_named("bracket").expect("the named source");
    assert_eq!(
        [first, second].map(|copy| doc.copied_read(copy)),
        [Some(bracket); 2],
        "the placements share one named source"
    );
    assert_eq!(
        [first, second].map(|copy| source_of(doc, copy)),
        [Some(shared); 2],
        "which reads the bracket"
    );
    let edge = lateral_edges(&session, body)[0].clone();
    let out = session.perform(SessionOp::AddFillet {
        target: body,
        radius: len(0.001),
        selection: vec![edge],
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(!writes_a_source(&out.committed), "{:?}", out.committed);
    let fillet = out.made.expect("the fillet");
    let after = session.committed_doc().clone();
    assert_eq!(
        [first, second].map(|copy| source_of(&after, copy)),
        [Some(shared); 2],
        "no placement is re-pointed unasked"
    );
    let offer = viewer::world::repoint_offer(
        &after,
        &session.run_standing(),
        fillet,
        pncad::geom_core::Tol::witness(),
    )
    .expect("the fillet offers");
    assert_eq!(
        offer.rows,
        [viewer::world::RepointRow {
            body: shared,
            source: bracket,
            placements: vec![first, second],
        }],
        "one row, the shared source and both its placements"
    );
    let offers = viewer::frame::placement_offers(
        &after,
        &session.run_standing(),
        fillet,
        pncad::geom_core::Tol::witness(),
    );
    let repoint = SessionOp::RepointPlacements {
        source: bracket,
        onto: fillet.into(),
    };
    let [offer] = &offers[..] else {
        panic!("one offer: {offers:?}")
    };
    assert_eq!(offer.op, repoint, "the offer is the redefinition");
    assert!(
        offer.said.starts_with("bracket (2 copies) copies ")
            && offer.said.ends_with(", which this body is built on"),
        "a body picked as itself is on no copy, and the row says what it re-points: {}",
        offer.said
    );
    assert!(
        offer.label.starts_with("Re-point bracket onto "),
        "{}",
        offer.label
    );

    let steps = session.history().len();
    let done = session.perform(repoint);
    assert!(done.refusal.is_none(), "{:?}", done.refusal);
    assert_eq!(session.history().len(), steps + 1, "one action");
    assert!(
        done.committed
            .iter()
            .all(|edit| matches!(edit, DocEdit::DefineVar { .. } | DocEdit::Rebind { .. }))
            && done
                .committed
                .iter()
                .filter(|edit| matches!(edit, DocEdit::DefineVar { .. }))
                .count()
                == 1,
        "one DefineVar and its Rebinds: {:?}",
        done.committed
    );
    session.pump();
    let doc = session.committed_doc();
    let filleted = doc.output(fillet, 0);
    assert_eq!(
        [first, second].map(|copy| source_of(doc, copy)),
        [filleted; 2],
        "both copies place the fillet"
    );
    assert_eq!(
        doc.product(),
        doc.output(first, 0),
        "the product reads the copy"
    );
    assert_eq!(
        viewer::world::repoint_offer(
            doc,
            &session.run_standing(),
            fillet,
            pncad::geom_core::Tol::witness()
        ),
        None,
        "nothing is left to offer"
    );
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "{row:?}");
    }
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(
        session.committed_doc().bit_eq(&after),
        "one undo takes the re-point back alone"
    );
}

/// **A placement Place makes in the body's own space is a copy** (PR
/// 6580's recommendation): the bracket Placed twice, both copies
/// standing in its own space. The bracket is badged placed, its copies
/// are both placements, each copy's original is the bracket, a pick on
/// a copy seats the copy, and the placement editor's `on` side reads
/// the bracket off a pick on the copy, so a rest of the second copy on
/// the first's top lands. A pattern's family in the body's own space is
/// a copy family of it too.
///
/// *Breaks if* an own-space placement is left out of the copies (no
/// badge, no original) or the editor's `on` side reads the copy itself
/// (the door refuses `NotOnTheCopy`).
#[test]
fn a_place_into_the_bodys_own_space_is_a_copy() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("own-space", tol), tol);
    let body = common::xy_box_in(&mut session, SIZE);
    session.pump();
    let place = |session: &mut DocSession| {
        let out = session.perform(common::place_named(
            session.committed_doc(),
            body,
            "bracket",
        ));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
        out.made.expect("a placement")
    };
    let first = place(&mut session);
    let second = place(&mut session);
    let doc = session.committed_doc();
    assert_eq!(
        doc.node_space(first),
        doc.node_space(body),
        "in its own space"
    );
    assert_eq!(doc.placements_of(body), [first, second]);
    for copy in [first, second] {
        assert_eq!(viewer::world::original_of(doc, copy), body);
        assert_eq!(
            viewer::world::copy_source(doc, copy, 0).map(|source| source.operation),
            Some(body)
        );
        assert_eq!(viewer::world::seat_read(doc, copy, Some(0)).0, copy);
    }
    let row = common::row_of(&session.node_rows(), body).clone();
    assert_eq!(
        row.placements,
        [first, second],
        "the status badges the bracket with both copies"
    );

    let op = common::placed_with(&mut session, second, &common::slides([0.05, 0.0, 0.0]));
    assert!(session.perform(op).refusal.is_none());
    session.pump();
    let index = plate_index(&session);
    let underside = displayed_face_at(&session, &index, &common::up_at(0.05, 0.0));
    let on_top = displayed_face_at(&session, &index, &common::down_at(0.0, 0.0));
    assert_eq!((underside.node, on_top.node), (second, first), "premise");
    drawn::rest_on(&mut session, underside, on_top);
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "{row:?}");
    }
    let (lo, _) = drawn::extent(&mut session, second);
    assert!(
        (lo[2] - SIZE[2]).abs() < 1e-12,
        "the second stands on the first: {lo:?}"
    );
}

/// **Designer A's worked example** (PR 6580): bracket `B`, Placed twice
/// (`C1`, `C2`, in `B`'s space); `C2` rested on `C1`'s top by the
/// editor; a fillet picked on `C1`; then a fillet of `B` picked as
/// itself with its re-point accepted.
/// - The fillet on `C1` is `fillet(C1)` in `B`'s space, said to belong
///   to `C1` with a way to `B`; `C2` stays where it stood.
/// - The fillet on `B` writes no placement and offers the two; accepted,
///   both copies place `F`, `C2`'s mate is re-seated on `F`'s faces
///   (its `on` side reads `F`, its `to` side `F`'s name for `C1`'s top),
///   and `fillet(C1)`'s edge is rebound onto `F`'s name for it: every
///   row well, `C2` where it stood.
/// - Deleting `F` hands both copies, their mates and `fillet(C1)` back
///   to `B`: the document is the one before the fillet of `B`.
#[test]
fn designer_as_worked_example() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("bracket", tol), tol);
    let bracket = common::xy_box_in(&mut session, SIZE);
    session.pump();
    let mut copies = Vec::new();
    for _ in 0..2 {
        let out = session.perform(common::place_named(
            session.committed_doc(),
            bracket,
            "bracket",
        ));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        copies.push(out.made.expect("a placement"));
    }
    let [c1, c2] = copies[..] else { unreachable!() };
    let op = common::placed_with(&mut session, c2, &common::slides([0.05, 0.0, 0.0]));
    assert!(session.perform(op).refusal.is_none());
    session.pump();
    let index = plate_index(&session);
    let underside = displayed_face_at(&session, &index, &common::up_at(0.05, 0.0));
    let c1_top = displayed_face_at(&session, &index, &common::down_at(0.0, 0.0));
    drawn::rest_on(&mut session, underside, c1_top);
    let stood = drawn::extent(&mut session, c2);

    // A fillet picked on C1.
    let edges = lateral_edges(&session, c1);
    let out = session.perform(SessionOp::AddFillet {
        target: c1,
        radius: len(0.001),
        selection: vec![edges[0].clone()],
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(!writes_a_source(&out.committed));
    let on_c1 = out.made.expect("fillet(C1)");
    let doc = session.committed_doc();
    assert_eq!(
        doc.node_space(on_c1),
        doc.node_space(bracket),
        "in B's space"
    );
    assert_eq!(
        viewer::world::built_on_copy(doc, on_c1),
        Some((c1, bracket))
    );
    let offers = viewer::frame::placement_offers(
        doc,
        &session.run_standing(),
        on_c1,
        pncad::geom_core::Tol::witness(),
    );
    assert!(
        offers.iter().any(|offer| offer.said.contains(" alone")
            && offer.op == SessionOp::Follow(Selection::Node(bracket))),
        "on the placed copy, with a way to B: {offers:?}"
    );
    assert_eq!(drawn::extent(&mut session, c2), stood, "C2 stands");

    // A fillet of B picked as itself, its re-point accepted.
    let before_f = world(session.committed_doc());
    let vars_before_f = var_table(session.committed_doc());
    let out = session.perform(SessionOp::AddFillet {
        target: bracket,
        radius: len(0.001),
        selection: vec![edges[1].clone()],
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(!writes_a_source(&out.committed));
    let f = out.made.expect("F");
    let offer = viewer::world::repoint_offer(
        session.committed_doc(),
        &session.run_standing(),
        f,
        pncad::geom_core::Tol::witness(),
    )
    .expect("F offers");
    assert_eq!(offer.rows.len(), 1, "one source: {:?}", offer.rows);
    assert_eq!(offer.rows[0].placements, [c1, c2]);
    let done = session.perform(SessionOp::RepointPlacements {
        source: offer.rows[0].source,
        onto: f.into(),
    });
    assert!(done.refusal.is_none(), "{:?}", done.refusal);
    session.pump();
    let doc = session.committed_doc();
    assert_eq!(
        [c1, c2].map(|copy| source_of(doc, copy)),
        [doc.output(f, 0); 2],
        "both copies place F"
    );
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "after the re-point: {row:?}");
    }
    assert_eq!(drawn::extent(&mut session, c2), stood, "C2 stands");

    // Delete F: it continues B.
    let deleted = session.perform(SessionOp::DeleteNode { node: f });
    assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
    session.pump();
    let doc = session.committed_doc();
    assert_eq!(
        [c1, c2].map(|copy| source_of(doc, copy)),
        [doc.output(bracket, 0); 2],
        "both copies place B again"
    );
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "after the delete: {row:?}");
    }
    assert_eq!(drawn::extent(&mut session, c2), stood, "C2 stands");
    assert!(
        world(session.committed_doc()) == before_f,
        "the document is the one before the fillet of B"
    );
    assert_eq!(
        var_table(session.committed_doc()),
        vars_before_f,
        "and so is every variable: bracket = B again, none added or lost"
    );
}

/// **Delete splices by continuation** (DM6; PR 6280's review probes,
/// re-spelled):
/// - a chain on a copy the product reads, fillet then chamfer of the
///   fillet: deleting the fillet hands the chamfer to the copy, its edge
///   carried back to the copy's name for it, and the product reads the
///   chamfer still (the review's chain row);
/// - a copy of a copy, filleted: deleting the fillet is the identity
///   (M1, `review_copy_of_copy`);
/// - deleting a placement takes the copy of it with it: a placement
///   continues nothing (m1, `review_deleting_a_duplicate_hands_nothing_back`);
/// - a `⊔` left with one operand continues it: the product `⊔` of two
///   copies, one deleted, reads the other.
///
/// *Breaks if* a takeover is inferred from node shape (a placement in
/// its source's space read as a takeover), or a continuation is missed.
#[test]
fn delete_splices_by_continuation() {
    let tol = Tol::witness();

    // The chain.
    let (mut session, _, first, _) = two_world_copies(tol);
    let edges = lateral_edges(&session, first);
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: first,
            radius: len(0.001),
            selection: vec![edges[0].clone()],
        },
    );
    session.pump();
    let carried = pncad::select::all_edges(session.evaluation().expect("landed"), fillet)
        .into_iter()
        .find(|name| {
            matches!(name.path.as_slice(),
                [RoleSeg::From { of, .. }] if *of.name() == edges[1])
        })
        .expect("the fillet carries a second edge of the copy");
    let chamfer = common::session_insert(
        &mut session,
        SessionOp::AddChamfer {
            target: fillet,
            distance: len(0.0005),
            selection: vec![carried],
        },
    );
    session.pump();
    let out = session.perform(SessionOp::DeleteNode { node: fillet });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    let doc = session.committed_doc();
    assert!(doc.node(chamfer).is_some(), "the chamfer is handed over");
    assert_eq!(
        doc.product(),
        doc.output(chamfer, 0),
        "the product reads it"
    );
    let Some(Node::Chamfer { selection, .. }) = doc.node(chamfer) else {
        panic!("a chamfer")
    };
    let select = doc.selection(*selection).expect("a selection");
    assert_eq!(Some(select.body.read), doc.output(first, 0), "on the copy");
    assert_eq!(select.names, [edges[1].clone()], "by the copy's name");
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "{row:?}");
    }

    // A copy of a copy.
    let (session, _, first, _) = two_world_copies(tol);
    let (doc, again) = viewer::test_support::inserted(
        session.committed_doc(),
        common::world_place(Operand::Node(first)),
        tol,
    );
    let doc = drawn::pinned(doc, again, &drawn::translated([0.0, 0.0, 0.05]));
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let before = world(session.committed_doc());
    let edge = lateral_edges(&session, again)[0].clone();
    let made = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: again,
            radius: len(0.001),
            selection: vec![edge],
        },
    );
    let out = session.perform(SessionOp::DeleteNode { node: made });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(
        world(session.committed_doc()) == before,
        "add then delete on a copy of a copy is the identity"
    );

    // A placement deleted takes its copy.
    let mut session = common::inline_without_door(Doc::empty_derived("dup", tol), tol);
    let body = common::xy_box_in(&mut session, SIZE);
    session.pump();
    let place = SessionOp::place_where_it_stands(session.committed_doc(), body.into())
        .expect("a body in a space");
    let placed = common::session_insert(&mut session, place);
    let (doc, world_copy) = viewer::test_support::inserted(
        session.committed_doc(),
        common::world_place(Operand::Node(placed)),
        tol,
    );
    let mut session = common::inline_without_door(doc, tol);
    let affordance = session.delete_affordance(placed);
    assert_eq!(affordance.cascade, [world_copy, placed], "priced");
    let out = session.perform(SessionOp::DeleteNode { node: placed });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(
        session.committed_doc().node(world_copy).is_none(),
        "the copy of the deleted placement goes with it"
    );

    // A `⊔` left with one operand.
    let (mut session, _, first, second) = two_world_copies(tol);
    let product = session.perform(SessionOp::SetProduct {
        bodies: vec![Operand::Node(first), Operand::Node(second)],
    });
    assert!(product.refusal.is_none(), "{:?}", product.refusal);
    let assembled = session
        .committed_doc()
        .product()
        .and_then(|var| session.committed_doc().operation_of(var))
        .expect("the product's `⊔`");
    let affordance = session.delete_affordance(second);
    assert_eq!(affordance.cascade, [assembled, second], "the `⊔` collapses");
    let out = session.perform(SessionOp::DeleteNode { node: second });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let doc = session.committed_doc();
    assert_eq!(
        doc.product(),
        doc.output(first, 0),
        "the product reads the first"
    );
}

/// The bracket in a session of its own, landed.
fn bracket(name: &str, tol: Tol) -> (DocSession, RecipeNodeId) {
    let mut session = common::inline_without_door(Doc::empty_derived(name, tol), tol);
    let body = common::xy_box_in(&mut session, SIZE);
    session.pump();
    (session, body)
}

/// One Place of `body`, landed.
fn place(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
    let out = session.perform(common::place_named(
        session.committed_doc(),
        body,
        "bracket",
    ));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    out.made.expect("a placement")
}

/// `node` inserted by hand into `session`'s document: a fresh landed
/// session and the node.
fn with(session: &DocSession, node: AuthoredNode, tol: Tol) -> (DocSession, RecipeNodeId) {
    let (doc, id) = viewer::test_support::inserted(session.committed_doc(), node, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    (session, id)
}

/// **The offer's button does what the offer says** (PR 6581's review,
/// R1 m1 and R2 M1): the bracket Placed once, a second copy placed by
/// hand through a source of its own, then a body built on the bracket
/// and the first copy — by hand, `U = B ∪ C1`, and through the combine
/// gesture with `C1` slid aside. The offer leaves `C1`'s source out,
/// since `U` reads it; the button redefines `C2`'s alone, and lands.
/// Shared by one named source, the two copies offer nothing: redefining
/// it onto `U` would close a cycle through `C1`. The value the source
/// row and the "copy of" rows draw (`DocSession::repoint_button`) asks
/// the same check: with U selected, the one for `C1`'s source and the
/// one for `bracket` hold the op's refusal, as does `C1`'s onto `C1`
/// itself, and `C2`'s is the offer's button.
///
/// *Breaks if* the action re-derives a source list other than the
/// offer's (the button is refused `WouldCycle` on `C1`'s source), or
/// `DocSession::repoint_button` stops asking the offer's check. That
/// the panes draw the value disabled where it refuses is
/// `widgets::repoint_button_tests`'.
#[test]
fn the_offer_and_its_button_re_point_the_same_placements() {
    let tol = Tol::witness();
    for gesture in [false, true] {
        let (mut session, body) = bracket("offer-cycle", tol);
        let c1 = place(&mut session, body);
        let space = session
            .committed_doc()
            .node_space(body)
            .expect("the bracket's space");
        let (mut session, c2) = with(
            &session,
            Node::place(
                pncad::document::BodyRead::plain(Operand::Node(body)),
                Operand::Var(space),
                pncad::document::stand().bundle(),
            ),
            tol,
        );
        let (mut session, u) = if gesture {
            let op = common::placed_with(&mut session, c1, &common::slides([0.01, 0.0, 0.0]));
            assert!(session.perform(op).refusal.is_none());
            session.pump();
            let u = common::session_insert(
                &mut session,
                SessionOp::AddBoolean {
                    spec: viewer::session::BooleanSpec::Union(vec![body.into(), c1.into()]),
                    relates: Vec::new(),
                },
            );
            session.pump();
            (session, u)
        } else {
            with(
                &session,
                Node::Union {
                    members: pncad::document::Bodies::spelled(vec![
                        Operand::Node(body).into(),
                        Operand::Node(c1).into(),
                    ]),
                },
                tol,
            )
        };
        let doc = session.committed_doc().clone();
        let offer = viewer::world::repoint_offer(
            &doc,
            &session.run_standing(),
            u,
            pncad::geom_core::Tol::witness(),
        )
        .expect("U offers");
        assert_eq!(
            offer.rows,
            [viewer::world::RepointRow {
                body: doc.output(body, 0).expect("B's body"),
                source: doc.copied_read(c2).expect("C2's source"),
                placements: vec![c2],
            }],
            "gesture={gesture}: C1's source left out"
        );
        let offer = viewer::frame::placement_offers(
            &doc,
            &session.run_standing(),
            u,
            pncad::geom_core::Tol::witness(),
        )
        .into_iter()
        .find(|offer| matches!(offer.op, SessionOp::RepointPlacements { .. }))
        .expect("the button");
        assert!(
            offer.label.starts_with("Re-point copy 2 of "),
            "{}",
            offer.label
        );
        assert!(
            offer.said.starts_with("copy 2 of ") && offer.said.contains(" copies "),
            "{}",
            offer.said
        );
        // C1's "copy of" row is the offer's withheld row: with U
        // selected it is disabled, in the op's refusal's words. C2's is
        // the offer's button.
        let c1_source = doc.copied_read(c1).expect("C1's source");
        let withheld = session
            .repoint_button(c1_source, Some(u))
            .expect("a button");
        assert!(
            withheld.label.starts_with("Re-point copy 1 of "),
            "gesture={gesture}: {}",
            withheld.label
        );
        let why = withheld
            .op
            .expect_err("C1's copy-of row is disabled where the offer withholds it");
        let refused = session
            .perform(SessionOp::RepointPlacements {
                source: c1_source,
                onto: u.into(),
            })
            .refusal
            .expect("the op refuses");
        assert_eq!(
            why,
            viewer::shown(&refused),
            "gesture={gesture}: its own words"
        );
        // With C1 itself selected, as its editor opens, C1's own row
        // names no body to re-point onto and says what it waits for.
        let onto_itself = session
            .repoint_button(c1_source, Some(c1))
            .expect("a button");
        assert!(
            onto_itself.label.starts_with("Re-point copy 1 of ")
                && onto_itself.label.ends_with('…')
                && !onto_itself.label.contains(" onto "),
            "gesture={gesture}: {}",
            onto_itself.label
        );
        assert_eq!(
            onto_itself.op,
            Err("select the body it should copy".to_owned()),
            "gesture={gesture}: C1 is not a body for C1 to copy"
        );
        let copy_of = session
            .repoint_button(doc.copied_read(c2).expect("C2's source"), Some(u))
            .expect("a button");
        assert_eq!(
            (copy_of.label.as_str(), copy_of.op.as_ref()),
            (offer.label.as_str(), Ok(&offer.op)),
            "gesture={gesture}: C2's copy-of row is the offer's button"
        );
        assert_eq!(
            session
                .repoint_button(doc.copied_read(c2).expect("C2's source"), None)
                .expect("a button")
                .op,
            Err(viewer::frame::SELECT_A_BODY_TO_RE_POINT_ONTO.to_owned()),
            "gesture={gesture}: with nothing selected the button waits for a body"
        );
        let out = session.perform(offer.op);
        assert!(
            out.refusal.is_none(),
            "gesture={gesture}: {:?}",
            out.refusal
        );
        let doc = session.committed_doc();
        assert_eq!(source_of(doc, c2), doc.output(u, 0), "C2 re-pointed");
        assert_eq!(source_of(doc, c1), doc.output(body, 0), "C1 left");
    }
    // Shared by one named source, the cycle through C1 leaves nothing to
    // offer.
    let (mut session, body) = bracket("offer-cycle-shared", tol);
    let c1 = place(&mut session, body);
    place(&mut session, body);
    let (session, u) = with(
        &session,
        Node::Union {
            members: pncad::document::Bodies::spelled(vec![
                Operand::Node(body).into(),
                Operand::Node(c1).into(),
            ]),
        },
        tol,
    );
    assert_eq!(
        viewer::world::repoint_offer(
            session.committed_doc(),
            &session.run_standing(),
            u,
            pncad::geom_core::Tol::witness()
        ),
        None,
        "redefining the shared source onto U would read U's own copy"
    );
    // The source row of `bracket`, which each copy's "copy of" row
    // reads too, is disabled with U selected, in the op's refusal's
    // words.
    let bracket = viewer::props::source_rows(session.committed_doc())
        .into_iter()
        .find(|row| viewer::nodes::spelled_var(&row.label) == "bracket")
        .expect("bracket's source row")
        .var;
    assert_eq!(
        session.committed_doc().copied_read(c1),
        Some(bracket),
        "C1's copy-of row reads bracket"
    );
    let button = session.repoint_button(bracket, Some(u)).expect("a button");
    assert!(
        button.label.starts_with("Re-point bracket onto "),
        "{}",
        button.label
    );
    let why = button
        .op
        .expect_err("the source row is disabled where the offer withholds it");
    let mut session = session;
    let refused = session
        .perform(SessionOp::RepointPlacements {
            source: bracket,
            onto: u.into(),
        })
        .refusal
        .expect("the op refuses");
    assert_eq!(why, viewer::shown(&refused), "its own words");
}

/// **Delete is the inverse two features deep** (PR 6581's review, R2
/// M2): the bracket `B` and its world copy `C`; `G = fillet(C)`, then
/// `K = chamfer(G)` on an edge `G` carries from `C`; then `F = fillet(B)`
/// with its re-point accepted, which rebinds `K`'s edge inside `G`'s
/// name. Deleting `F` carries that name back too: every row is well,
/// and the document is the one before `F`.
///
/// *Breaks if* the splice's rebinds stop at selections whose body is a
/// handed copy, missing names that carry a copy's entity in from deeper
/// (`resolve::derivation_reads`).
#[test]
fn a_chain_on_a_copy_survives_the_re_point_and_its_delete() {
    let tol = Tol::witness();
    let (session, body) = bracket("deep", tol);
    let (doc, copy) = common::world_copy(session.committed_doc(), body, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let edges = lateral_edges(&session, copy);
    let g = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: copy,
            radius: len(0.001),
            selection: vec![edges[0].clone()],
        },
    );
    session.pump();
    let carried = pncad::select::all_edges(session.evaluation().expect("landed"), g)
        .into_iter()
        .find(|name| {
            matches!(name.path.as_slice(),
                [RoleSeg::From { of, .. }] if *of.name() == edges[1])
        })
        .expect("G carries a second edge of the copy");
    let k = common::session_insert(
        &mut session,
        SessionOp::AddChamfer {
            target: g,
            distance: len(0.0005),
            selection: vec![carried],
        },
    );
    session.pump();
    let ok = |session: &DocSession, when: &str| {
        for row in session.node_rows() {
            assert_eq!(row.status, RowStatus::Ok, "{when}: {row:?}");
        }
    };
    ok(&session, "premise");
    let before = world(session.committed_doc());
    let third = lateral_edges(&session, body)[2].clone();
    let f = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: body,
            radius: len(0.001),
            selection: vec![third],
        },
    );
    session.pump();
    let offer = viewer::world::repoint_offer(
        session.committed_doc(),
        &session.run_standing(),
        f,
        pncad::geom_core::Tol::witness(),
    )
    .expect("F offers");
    let out = session.perform(SessionOp::RepointPlacements {
        source: offer.rows[0].source,
        onto: f.into(),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    ok(&session, "after the re-point");
    let out = session.perform(SessionOp::DeleteNode { node: f });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    assert!(session.committed_doc().node(k).is_some(), "K survives");
    ok(&session, "after the delete");
    let after = world(session.committed_doc());
    assert!(
        after.0 == before.0,
        "the delete of F is the identity on the nodes"
    );
}

/// The family of two the pattern gesture makes of the bracket picked
/// as itself, and a plain Place of the bracket: the session, the family
/// and the placement.
fn family_and_copy(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let (mut session, body) = bracket("member", tol);
    let out = session.perform(SessionOp::AddPattern {
        input: body.into(),
        count: 2,
        rule: PatternRuleSpec::Linear {
            direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
            spacing: len(2.0 * SIZE[0]),
        },
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    let family = out.made.expect("the family");
    let copy = place(&mut session, body);
    (session, body, family, copy)
}

/// Member 0 of `family`, read by index.
fn member0(doc: &Doc<ProfileProgram>, family: RecipeNodeId) -> pncad::document::BodyRead<Formula> {
    let var = doc.output(family, 0).expect("the family's output");
    pncad::document::BodyRead::indexed(Operand::Var(var), vec![Formula::count(0)])
}

/// **A continuation is a body read whole** (PR 6581's review, R2 M3):
/// - `∪[xs[0], C]` with `C` deleted keeps `xs[0]` as its one operand, so
///   a world copy reading the union still copies one body, not the
///   family;
/// - `xs[0] − C` with the tool `C` deleted continues member 0: a copy of
///   the cut reads it through its source, which is handed member 0 of
///   the family (a source reads a member, VARIABLES VR4);
/// - a fillet over a family deleted hands a `∪` reading its member 0
///   the family's member 0, and a copy of its member 0 reads member 0 of
///   the family through its source, handed the family whole.
///
/// *Breaks if* a delete hands a reader of one member the whole family.
#[test]
fn a_continuation_is_a_body_read_whole() {
    let tol = Tol::witness();
    let (session, _, family, copy) = family_and_copy(tol);
    let m0 = member0(session.committed_doc(), family);
    let (session, u) = with(
        &session,
        Node::Union {
            members: pncad::document::Bodies::spelled(vec![m0, Operand::Node(copy).into()]),
        },
        tol,
    );
    let (mut session, reader) = with(&session, common::world_place(Operand::Node(u)), tol);
    let out = session.perform(SessionOp::DeleteNode { node: copy });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    let doc = session.committed_doc();
    assert_eq!(
        source_of(doc, reader),
        doc.output(u, 0),
        "the copy reads the union still"
    );
    let Some(Node::Union {
        members: pncad::document::Bodies::Spelled(members),
    }) = doc.node(u)
    else {
        panic!("the union stays")
    };
    let members: Vec<_> = members.iter().map(|m| m.read().clone()).collect();
    assert!(
        matches!(&members[..], [one] if one.is_indexed() && Some(one.read) == doc.output(family, 0)),
        "with member 0 its one operand: {members:?}"
    );
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "{row:?}");
    }

    // A cut of member 0 whose tool goes continues member 0: a copy of
    // the cut reads member 0 through its source.
    let (session, _, family, copy) = family_and_copy(tol);
    let m0 = member0(session.committed_doc(), family);
    let (session, cut) = with(
        &session,
        Node::Subtract {
            from: m0,
            tool: Operand::Node(copy).into(),
        },
        tol,
    );
    let (mut session, reader) = with(&session, common::world_place(Operand::Node(cut)), tol);
    assert!(session.delete_refusal(copy).is_none(), "the delete splices");
    let out = session.perform(SessionOp::DeleteNode { node: copy });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let doc = session.committed_doc();
    assert!(doc.node(cut).is_none(), "the cut goes, continuing member 0");
    let held = doc
        .copied_read(reader)
        .and_then(|source| doc.source(source).cloned());
    assert!(
        held.as_ref()
            .is_some_and(|read| read.is_indexed() && Some(read.read) == doc.output(family, 0)),
        "the copy's source reads member 0 of the family: {held:?}"
    );

    // A fillet of each member of the family, `{k in xs: fillet(xs[k])}`
    // (D10 `[repetition]`), read by member: a list operand is handed
    // the same member of the family; a placement's source, which the slot
    // door writes whole, refuses typed.
    let (session, body, family, copy) = family_and_copy(tol);
    let edge = lateral_edges(&session, body)[..1].to_vec();
    let doc = session.committed_doc();
    let copies = doc.output(family, 0).expect("the family's copies");
    let binder = doc
        .yielding(copies)
        .expect("the pattern's binder yields it");
    let at: Vec<Formula> = doc
        .binder_indices(binder)
        .into_iter()
        .map(|k| Formula::var(k, pncad::document::Dimension::Count))
        .collect();
    let (session, fillet) = with(
        &session,
        Node::fillet(
            pncad::document::BodyRead::indexed(Operand::Var(copies), at),
            len(0.001),
            edge,
        ),
        tol,
    );
    let doc = session.committed_doc();
    let mut yields = doc.yields(binder).to_vec();
    yields.push(doc.output(fillet, 0).expect("the fillet's body"));
    let doc = pncad::document::apply(doc, &pncad::pattern::yields_edit(binder, &yields), tol)
        .expect("the binder yields the fillets")
        .doc;
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let f0 = member0(session.committed_doc(), fillet);
    let (session, u) = with(
        &session,
        Node::Union {
            members: pncad::document::Bodies::spelled(vec![f0.clone(), Operand::Node(copy).into()]),
        },
        tol,
    );
    let (mut session, member_copy) = with(
        &session,
        Node::place(
            f0,
            Operand::Var(VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    assert!(
        session.delete_refusal(fillet).is_none(),
        "the delete splices"
    );
    let out = session.perform(SessionOp::DeleteNode { node: fillet });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let doc = session.committed_doc();
    assert_eq!(
        source_of(doc, member_copy),
        doc.output(family, 0),
        "the member's copy reads the family through its source"
    );
    assert!(
        matches!(doc.node(member_copy), Some(Node::Place { source, .. }) if source.is_indexed()),
        "member 0 of it"
    );
    let Some(Node::Union {
        members: pncad::document::Bodies::Spelled(members),
    }) = doc.node(u)
    else {
        panic!("the union stays")
    };
    let members: Vec<_> = members.iter().map(|m| m.read().clone()).collect();
    assert!(
        matches!(&members[..], [one, _] if one.is_indexed() && Some(one.read) == doc.output(family, 0)),
        "handed member 0 of the family: {members:?}"
    );
}

/// **The pane's "on this copy" reaches down a chain and through a
/// member copy, and "Go to the original body" reaches the body** (PR
/// 6581's review, R1 n6, R2 m5):
/// - `chamfer(fillet(C))` says it is on `C`, with the way to `B`;
/// - a copy of member 0 of `B`'s pattern says it is a placed copy of `B`,
///   and a fillet on it says it is on that copy, the way back to `B`;
/// - a copy of a copy is a placed copy of `B`, not of the copy it reads.
#[test]
fn on_this_copy_reaches_down_a_chain_and_to_the_body() {
    let tol = Tol::witness();
    let (mut session, body, first, _) = two_world_copies(tol);
    let edges = lateral_edges(&session, first);
    let g = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: first,
            radius: len(0.001),
            selection: vec![edges[0].clone()],
        },
    );
    session.pump();
    let carried = pncad::select::all_edges(session.evaluation().expect("landed"), g)
        .into_iter()
        .find(|name| matches!(name.path.as_slice(), [RoleSeg::From { .. }]))
        .expect("a carried edge");
    let k = common::session_insert(
        &mut session,
        SessionOp::AddChamfer {
            target: g,
            distance: len(0.0005),
            selection: vec![carried],
        },
    );
    let doc = session.committed_doc();
    assert_eq!(viewer::world::built_on_copy(doc, k), Some((first, body)));
    assert!(
        says_on_copy(doc, k, body),
        "{:?}",
        viewer::frame::placement_offers(
            doc,
            &session.run_standing(),
            k,
            pncad::geom_core::Tol::witness()
        )
    );

    let (session, body, family, _) = family_and_copy(tol);
    let m0 = member0(session.committed_doc(), family);
    let (mut session, member) = with(
        &session,
        Node::place(
            m0,
            Operand::Var(VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    let doc = session.committed_doc();
    assert_eq!(
        viewer::world::original_of(doc, member),
        body,
        "through the family"
    );
    assert!(
        says_on_copy(doc, member, body),
        "{:?}",
        viewer::frame::placement_offers(
            doc,
            &session.run_standing(),
            member,
            pncad::geom_core::Tol::witness()
        )
    );
    let edge = pncad::select::all_edges(session.evaluation().expect("landed"), member)[0].clone();
    let on_member = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: member,
            radius: len(0.001),
            selection: vec![edge],
        },
    );
    let doc = session.committed_doc();
    assert!(says_on_copy(doc, on_member, body));

    let (session, body, first, _) = two_world_copies(tol);
    let (session, again) = with(&session, common::world_place(Operand::Node(first)), tol);
    let doc = session.committed_doc();
    assert_eq!(viewer::world::original_of(doc, again), body);
    assert!(says_on_copy(doc, again, body));
}

// ---- PR 6581's re-check (lane `placing-recheck-6581`), pinned to the fixed behaviour ----

/// Whether `name` is `target` or carries it in at any depth.
fn carries(name: &StableName, target: &StableName) -> bool {
    name == target
        || name.path.iter().any(|seg| match seg {
            RoleSeg::From { of, .. } => carries(of.name(), target),
            _ => false,
        })
}

fn edge_carrying(session: &DocSession, on: RecipeNodeId, target: &StableName) -> StableName {
    pncad::select::all_edges(session.evaluation().expect("landed"), on)
        .into_iter()
        .find(|name| carries(name, target))
        .unwrap_or_else(|| panic!("{on:?} carries {target:?}"))
}

fn face_carrying(session: &DocSession, on: RecipeNodeId, target: &StableName) -> StableName {
    pncad::select::all_faces(session.evaluation().expect("landed"), on)
        .into_iter()
        .find(|name| carries(name, target))
        .unwrap_or_else(|| panic!("{on:?} carries face {target:?}"))
}

fn top_name(doc: &editor_core::ProfileDoc, body: RecipeNodeId) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(doc, body, CapEnd::End)],
    }
}

fn rows_ok(session: &DocSession, when: &str) -> Vec<String> {
    session
        .node_rows()
        .into_iter()
        .filter(|row| row.status != RowStatus::Ok)
        .map(|row| format!("{when}: {row:?}"))
        .collect()
}

/// fillet(C) → chamfer → a boss drawn on its top, extruded, placed
/// where it stands and combined with it → fillet of the union, on the
/// copy `copy` of `body`: answers the made nodes. The union reads two
/// copies, `copy` and the boss's, so what it is built on is the one
/// minted first; the boss's profile is said on `copy` through the union
/// made from it.
fn mixed_chain(
    session: &mut DocSession,
    body: RecipeNodeId,
    copy: RecipeNodeId,
) -> Vec<RecipeNodeId> {
    let edges = lateral_edges(session, body);
    let e0 = edge_carrying(session, copy, &edges[0]);
    let g = common::session_insert(
        session,
        SessionOp::AddFillet {
            target: copy,
            radius: len(0.001),
            selection: vec![e0],
        },
    );
    session.pump();
    let e1 = edge_carrying(session, g, &edges[1]);
    let k = common::session_insert(
        session,
        SessionOp::AddChamfer {
            target: g,
            distance: len(0.0005),
            selection: vec![e1],
        },
    );
    session.pump();
    let face = face_carrying(session, k, &top_name(session.committed_doc(), body));
    let (_, boss) = common::drawn_boss(
        session,
        FaceSelection {
            name: face,
            node: k,
            body: 0,
        },
        common::rectangle_chain([0.0, 0.0], 0.004, 0.004),
        0.003,
    );
    let place = SessionOp::place_where_it_stands(session.committed_doc(), boss.into())
        .expect("the boss stands in a space");
    let placed = common::session_insert(session, place);
    let fused = common::session_insert(
        session,
        SessionOp::AddBoolean {
            spec: viewer::session::BooleanSpec::Union(vec![k.into(), placed.into()]),
            relates: Vec::new(),
        },
    );
    session.pump();
    let e2 = edge_carrying(session, fused, &edges[2]);
    let h = common::session_insert(
        session,
        SessionOp::AddFillet {
            target: fused,
            radius: len(0.0005),
            selection: vec![e2],
        },
    );
    session.pump();
    vec![g, k, fused, h]
}

fn fillet_and_repoint(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
    let e3 = lateral_edges(session, body)[3].clone();
    let f = common::session_insert(
        session,
        SessionOp::AddFillet {
            target: body,
            radius: len(0.001),
            selection: vec![e3],
        },
    );
    session.pump();
    let offer = viewer::world::repoint_offer(
        session.committed_doc(),
        &session.run_standing(),
        f,
        pncad::geom_core::Tol::witness(),
    )
    .expect("F offers");
    let out = session.perform(SessionOp::RepointPlacements {
        source: offer.rows[0].source,
        onto: f.into(),
    });
    assert!(out.refusal.is_none(), "re-point: {:?}", out.refusal);
    session.pump();
    f
}

/// **Delete is the inverse four features deep** (re-check, claim 2): a mixed chain (fillet, chamfer, placed boss, fillet) on
/// the copy BEFORE the re-point; F = fillet(B), re-point, delete F: the
/// document (nodes, product, drawn) is the one before F, rows well.
#[test]
fn a_mixed_chain_before_the_repoint_survives_its_delete() {
    let tol = Tol::witness();
    let (session, body) = bracket("rc-deep-before", tol);
    let (doc, copy) = common::world_copy(session.committed_doc(), body, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let chain = mixed_chain(&mut session, body, copy);
    let mut bad = rows_ok(&session, "premise");
    let before = world(session.committed_doc());
    let f = fillet_and_repoint(&mut session, body);
    bad.extend(rows_ok(&session, "after the re-point"));
    let out = session.perform(SessionOp::DeleteNode { node: f });
    assert!(out.refusal.is_none(), "delete: {:?}", out.refusal);
    session.pump();
    bad.extend(rows_ok(&session, "after the delete"));
    for n in &chain {
        assert!(session.committed_doc().node(*n).is_some(), "{n:?} survives");
    }
    let after = world(session.committed_doc());
    assert!(bad.is_empty(), "{bad:#?}");
    assert!(after.0 == before.0, "nodes differ after the delete");
    assert_eq!(after.1, before.1, "product");
    assert_eq!(after.2, before.2, "drawn");
}

/// **The same chain built after the re-point** (re-check): built on the copy AFTER the re-point (its
/// names now carry F's), then F deleted: the chain survives and every
/// row is well.
#[test]
fn a_mixed_chain_after_the_repoint_survives_its_delete() {
    let tol = Tol::witness();
    let (session, body) = bracket("rc-deep-after", tol);
    let (doc, copy) = common::world_copy(session.committed_doc(), body, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let f = fillet_and_repoint(&mut session, body);
    let chain = mixed_chain(&mut session, body, copy);
    let mut bad = rows_ok(&session, "premise");
    let out = session.perform(SessionOp::DeleteNode { node: f });
    assert!(out.refusal.is_none(), "delete: {:?}", out.refusal);
    session.pump();
    for n in &chain {
        assert!(session.committed_doc().node(*n).is_some(), "{n:?} survives");
    }
    bad.extend(rows_ok(&session, "after the delete"));
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **A cut of a member nothing reads goes with its tool** (re-check m1):
/// `xs[0] − C`, nothing reading it. The cut continues member 0 and has
/// no reader to hand it to, so the delete lands.
#[test]
fn a_cut_of_a_member_nobody_reads_deletes_its_tool() {
    let tol = Tol::witness();
    let (session, _, family, copy) = family_and_copy(tol);
    let m0 = member0(session.committed_doc(), family);
    let (mut session, cut) = with(
        &session,
        Node::Subtract {
            from: m0,
            tool: Operand::Node(copy).into(),
        },
        tol,
    );
    let out = session.perform(SessionOp::DeleteNode { node: copy });
    assert!(
        out.refusal.is_none(),
        "the cut {cut:?} has no reader: {}",
        out.refusal.map(|r| r.to_string()).unwrap_or_default()
    );
    assert!(
        session.committed_doc().node(cut).is_none(),
        "the cut goes with its tool"
    );
}

/// **A cut of a member read by a list hands it the member** (re-check
/// m1): `xs[0] − C` read only as a member of `∪[cut, xs[1]]`. A list
/// keeps indices (`SetMembers`), so the union is handed `xs[0]`, by the
/// rule a fillet over a family's member reader takes.
#[test]
fn a_cut_of_a_member_read_by_a_list_is_handed_the_member() {
    let tol = Tol::witness();
    let (session, _, family, copy) = family_and_copy(tol);
    let doc = session.committed_doc();
    let (m0, m1) = (member0(doc, family), member_k(doc, family, 1));
    let (session, cut) = with(
        &session,
        Node::Subtract {
            from: m0,
            tool: Operand::Node(copy).into(),
        },
        tol,
    );
    let (mut session, u) = with(
        &session,
        Node::Union {
            members: Bodies::spelled(vec![Operand::Node(cut).into(), m1]),
        },
        tol,
    );
    let out = session.perform(SessionOp::DeleteNode { node: copy });
    assert!(
        out.refusal.is_none(),
        "the union {u:?} is a list: {}",
        out.refusal.map(|r| r.to_string()).unwrap_or_default()
    );
    let doc = session.committed_doc();
    assert!(doc.node(cut).is_none(), "the cut goes, continuing member 0");
    let Some(Node::Union {
        members: pncad::document::Bodies::Spelled(members),
    }) = doc.node(u)
    else {
        panic!("the union stays")
    };
    let members: Vec<_> = members.iter().map(|m| m.read().clone()).collect();
    let family_out = doc.output(family, 0);
    assert!(
        matches!(&members[..], [a, b] if a.is_indexed() && b.is_indexed()
            && Some(a.read) == family_out && Some(b.read) == family_out),
        "the union is handed member 0 beside member 1: {members:?}"
    );
}

/// **No widening** (re-check): `∩[xs[0], C]` read by a world copy; deleting
/// C keeps member 0, the copy reads the ∩, never the family.
#[test]
fn an_intersection_left_with_a_member_keeps_it() {
    let tol = Tol::witness();
    let (session, _, family, copy) = family_and_copy(tol);
    let m0 = member0(session.committed_doc(), family);
    let (session, i) = with(
        &session,
        Node::Intersect {
            members: Bodies::spelled(vec![m0, Operand::Node(copy).into()]),
        },
        tol,
    );
    let (mut session, reader) = with(&session, common::world_place(Operand::Node(i)), tol);
    let out = session.perform(SessionOp::DeleteNode { node: copy });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let doc = session.committed_doc();
    assert_eq!(source_of(doc, reader), doc.output(i, 0), "reads the ∩");
}

/// **On this copy at depth** (re-check, claim 4): a copy of a copy, four
/// features deep, one of them reaching a second copy (the placed boss),
/// says it is on the copy minted first and goes to B; every profile, the
/// boss's drawn one among them, is said on a placed copy through what is
/// made from it; a copy of a member copy reaches B.
#[test]
fn on_this_copy_at_depth_and_through_member_copies() {
    let tol = Tol::witness();
    let (session, body) = bracket("rc-depth", tol);
    let (doc, c1) = common::world_copy(session.committed_doc(), body, tol);
    let (doc, c2) =
        viewer::test_support::inserted(&doc, common::world_place(Operand::Node(c1)), tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let chain = mixed_chain(&mut session, body, c2);
    let doc = session.committed_doc();
    let mut bad = Vec::new();
    for &n in &chain {
        let offers = viewer::frame::placement_offers(
            doc,
            &session.run_standing(),
            n,
            pncad::geom_core::Tol::witness(),
        );
        let ok = offers.iter().any(|offer| {
            offer.said.contains(" alone") && offer.op == SessionOp::Follow(Selection::Node(body))
        });
        if !ok || viewer::world::built_on_copy(doc, n).map(|(c, _)| c) != Some(c2) {
            bad.push(format!(
                "{n:?}: {offers:?} {:?}",
                viewer::world::built_on_copy(doc, n)
            ));
        }
    }
    for id in doc.ids() {
        if matches!(doc.node(id), Some(Node::Profile(_))) {
            let offers = viewer::frame::placement_offers(
                doc,
                &session.run_standing(),
                id,
                pncad::geom_core::Tol::witness(),
            );
            if !offers.iter().any(|offer| offer.said.contains(" alone")) {
                bad.push(format!("profile {id:?}: {offers:?}"));
            }
        }
    }

    let (session, body, family, _) = family_and_copy(tol);
    let m1 = member_k(session.committed_doc(), family, 1);
    let (session, mc) = with(
        &session,
        Node::place(
            m1,
            Operand::Var(VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    let (session, mcc) = with(&session, common::world_place(Operand::Node(mc)), tol);
    let doc = session.committed_doc();
    if viewer::world::original_of(doc, mcc) != body {
        bad.push(format!(
            "copy of a member copy: original {:?}",
            viewer::world::original_of(doc, mcc)
        ));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **The offer leaves out a cycle through a mate** (re-check, claim 1):
/// three copies, each placed by hand through a source of its own. C1 is
/// mated onto C2; U = B ∪ C1 reads C2 through C1's pose. C3 is free. The
/// offer must leave C1's and C2's sources out, and its button must land.
#[test]
fn the_offer_leaves_out_a_placement_read_through_a_mate() {
    let tol = Tol::witness();
    let (session, body) = bracket("rc-mate-cycle", tol);
    let space = session
        .committed_doc()
        .node_space(body)
        .expect("the bracket's space");
    let apart = |session: &DocSession| {
        with(
            session,
            Node::place(
                pncad::document::BodyRead::plain(Operand::Node(body)),
                Operand::Var(space),
                pncad::document::stand().bundle(),
            ),
            tol,
        )
    };
    let (session, c1) = apart(&session);
    let (session, c2) = apart(&session);
    let (mut session, c3) = apart(&session);
    let bottom = StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(
            session.committed_doc(),
            body,
            CapEnd::Start,
        )],
    };
    common::commit_mate(
        &mut session,
        SessionOp::AddMate {
            placement: c1,
            mate: Box::new(crate::fixture::rest(
                Operand::select(Operand::Node(body), vec![bottom]),
                Operand::select(
                    Operand::Node(c2),
                    vec![top_name(session.committed_doc(), body)],
                ),
            )),
            values: Vec::new(),
        },
    );
    let (mut session, u) = with(
        &session,
        Node::Union {
            members: Bodies::spelled(vec![Operand::Node(body).into(), Operand::Node(c1).into()]),
        },
        tol,
    );
    let doc = session.committed_doc().clone();
    let offer = viewer::world::repoint_offer(
        &doc,
        &session.run_standing(),
        u,
        pncad::geom_core::Tol::witness(),
    )
    .expect("U offers");
    assert_eq!(
        offer.rows.len(),
        1,
        "C1's and C2's sources left out: {:?}",
        offer.rows
    );
    assert_eq!(offer.rows[0].placements, [c3]);
    let op = viewer::frame::placement_offers(
        &doc,
        &session.run_standing(),
        u,
        pncad::geom_core::Tol::witness(),
    )
    .into_iter()
    .map(|offer| offer.op)
    .find(|op| matches!(op, SessionOp::RepointPlacements { .. }))
    .expect("the button");
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let doc = session.committed_doc();
    assert_eq!(source_of(doc, c3), doc.output(u, 0));
}

/// **A split of a body only placements read makes `above ⊔ below` and
/// offers the re-point** (re-check m2; Ev's 6353 ruling, as accepted):
/// the bracket's world copy is its only reader. The split writes the `⊔`
/// of its halves — the new body, as a fillet makes `fillet(B)` — writes
/// no placement, and the `⊔` offers to re-point the copy onto it.
#[test]
fn a_split_of_a_body_only_placements_read_offers_the_re_point() {
    let tol = Tol::witness();
    let (session, body) = bracket("rc-split", tol);
    let (doc, copy) = common::world_copy(session.committed_doc(), body, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let plane = common::cut_across(&session, body, SIZE[2] / 2.0);
    let out = session.perform(SessionOp::AddSplit {
        target: body.into(),
        plane,
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(!writes_a_source(&out.committed), "no placement is written");
    session.pump();
    let doc = session.committed_doc();
    let both = *out
        .minted
        .iter()
        .find(|&&n| matches!(doc.node(n), Some(Node::Assemble { .. })))
        .expect("above ⊔ below");
    let offer = viewer::world::repoint_offer(
        doc,
        &session.run_standing(),
        both,
        pncad::geom_core::Tol::witness(),
    )
    .expect("the ⊔ offers");
    assert_eq!(offer.rows.len(), 1, "one source: {:?}", offer.rows);
    assert_eq!(offer.rows[0].placements, [copy], "the copy");
    assert_eq!(Some(offer.rows[0].body), doc.output(body, 0));
}

/// **A feature on a mirror of the copy survives the re-point and its
/// delete**: the re-point and the delete's hand-back each rebind down
/// the `names::verbatim_edge` chains (`take_over::carrying_chains`: a
/// copy, a mirror, a split of the copy). A mirror of the copy C
/// (`C ∪ image`), and a fillet G on that union picking an edge the
/// IMAGE carries; then F = fillet(B), re-point, delete F: every row is
/// well after the re-point and after the delete, and the delete leaves
/// the document's nodes as they were before F.
///
/// *Breaks if* the re-point stops after the round that rebinds the
/// mirror's plane: the image and the union did not evaluate in that
/// round, so G's edge, which moves only through the image's names, is
/// left stale.
#[test]
fn a_feature_on_a_mirror_of_the_copy_survives_the_repoint_and_its_delete() {
    let tol = Tol::witness();
    let (session, body) = bracket("rc-mirror-chain", tol);
    let (doc, copy) = common::world_copy(session.committed_doc(), body, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let index = common::plate_index(&session);
    let plane =
        common::displayed_face_at(&session, &index, &common::along_x(-1.0, 0.0, SIZE[2] / 2.0));
    assert_eq!(plane.node, copy, "the wall is picked on the copy");
    let out = session.perform(SessionOp::AddMirror {
        body: copy.into(),
        plane: viewer::session::ToolPlane::Face(plane),
    });
    assert!(out.refusal.is_none(), "mirror: {:?}", out.refusal);
    session.pump();
    let image = out.made.expect("the mirror");
    let doc = session.committed_doc();
    let image_out = doc.output(image, 0).expect("the image");
    let union = *out
        .minted
        .iter()
        .find(|&&n| matches!(doc.node(n), Some(Node::Union { .. })))
        .expect("C ∪ image");
    // An edge F (which fillets lateral 3) leaves alone: lateral 0's image.
    let keep = lateral_edges(&session, body)[0].clone();
    let edge = pncad::select::all_edges(session.evaluation().expect("landed"), union)
        .into_iter()
        .find(|name| {
            matches!(name.path.as_slice(),
                [RoleSeg::From { read, of }] if *read == image_out
                    && carries(of.name(), &keep))
        })
        .expect("an image lateral edge on the union");
    let g = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: union,
            radius: len(0.0005),
            selection: vec![edge],
        },
    );
    session.pump();
    let mut bad = rows_ok(&session, "premise");
    let before = world(session.committed_doc());
    let f = fillet_and_repoint(&mut session, body);
    bad.extend(rows_ok(&session, "after the re-point"));
    let out = session.perform(SessionOp::DeleteNode { node: f });
    assert!(out.refusal.is_none(), "delete: {:?}", out.refusal);
    session.pump();
    assert!(session.committed_doc().node(g).is_some(), "G survives");
    bad.extend(rows_ok(&session, "after the delete"));
    let after = world(session.committed_doc());
    assert!(
        after.0 == before.0,
        "nodes differ after the delete; rows: {bad:#?}"
    );
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Member `k` of `family`, read by index.
fn member_k(
    doc: &Doc<ProfileProgram>,
    family: RecipeNodeId,
    k: i64,
) -> pncad::document::BodyRead<Formula> {
    let var = doc.output(family, 0).expect("the family's output");
    pncad::document::BodyRead::indexed(Operand::Var(var), vec![Formula::count(k)])
}

/// `family`'s lateral edges as its own table names them, in member
/// `value`: `Member { (k, value), e }`.
fn family_edges(session: &DocSession, family: RecipeNodeId, value: u32) -> Vec<StableName> {
    pncad::select::all_edges(session.evaluation().expect("landed"), family)
        .into_iter()
        .filter(|name| match name.path.as_slice() {
            [RoleSeg::Member { at, of }] => {
                at.iter().map(|&(_, v)| v).eq([value])
                    && matches!(of.path.as_slice(), [RoleSeg::LateralEdge(_)])
            }
            _ => false,
        })
        .collect()
}

/// **A pick no one member reads is refused, typed, and authors
/// nothing** (REFERENCES DM3: a selection reads one body;
/// `session.rs` `picked_selection`). A fillet over a family picked:
/// - on two drawn members (`Member { (k, 0), e }` and `Member { (k, 1),
///   e }`);
/// - on a drawn member and by a name every member holds (the
///   prototype's own);
/// - on a drawn member before any evaluation has landed, where no
///   member can be found;
///
/// each refuses `Refusal::PickedMember` naming the family, and the
/// document is unchanged.
///
/// *Breaks if* a pick falls back to the family read whole with the
/// family's names, the form-1 shape every member refuses at evaluation.
#[test]
fn a_pick_no_one_member_reads_is_refused() {
    let tol = Tol::witness();
    let (session, body, family, _copy) = family_and_copy(tol);
    let m0 = family_edges(&session, family, 0);
    let m1 = family_edges(&session, family, 1);
    let own = lateral_edges(&session, body);
    let refused = |mut session: DocSession, selection: Vec<StableName>, what: &str| {
        let before = session.committed_doc().clone();
        let out = session.perform(SessionOp::AddFillet {
            target: family,
            radius: len(0.001),
            selection,
        });
        assert!(
            matches!(&out.refusal, Some(viewer::Refusal::PickedMember { node }) if node.id() == family),
            "{what}: {:?}",
            out.refusal
        );
        assert!(
            session.committed_doc().bit_eq(&before),
            "{what}: nothing authored"
        );
    };
    let landed = || {
        let mut session = common::inline_without_door(session.committed_doc().clone(), tol);
        session.pump();
        session
    };
    refused(landed(), vec![m0[0].clone(), m1[0].clone()], "two members");
    refused(
        landed(),
        vec![m0[0].clone(), own[0].clone()],
        "mixed spellings",
    );
    refused(
        common::inline_without_door(session.committed_doc().clone(), tol),
        vec![m0[0].clone()],
        "no evaluation",
    );

    // One member's picks are that member read, by its own names.
    let mut session = landed();
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: family,
            radius: len(0.001),
            selection: vec![m1[0].clone()],
        },
    );
    let doc = session.committed_doc();
    let Some(Node::Fillet { selection, .. }) = doc.node(fillet).map(|node| node.written(doc))
    else {
        panic!("a fillet")
    };
    let Operand::Select { body: read, names } = selection else {
        panic!("a selection: {selection:?}")
    };
    assert!(
        read.is_indexed()
            && names
                .iter()
                .all(|n| !matches!(n.path.first(), Some(RoleSeg::Member { .. }))),
        "member 1 read by its own names: {read:?} {names:?}"
    );
}
