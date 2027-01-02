//! **The Place tool, replayed headlessly** (GUI-4 deliverable 4): the
//! opening pick and the two seats through the real cursor path, the
//! one opening rule at every door, the typed refusals, one committed
//! action (the mate and its values), incomplete rows, and the
//! pick-vanish degradation.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use common::asm;
use common::{ang, len};
use pncad::document::{MateSide, RecipeNodeId, Said};
use pncad::geom_core::Tol;
use pncad::select::{RoleSeg, face_frame};
use viewer::display::{AdmissionFault, DisplayFault};
use viewer::placement::{MateSeat, PlacementEditor, PlacementError, PlacementEvent, ValueFrom};
use viewer::session::{DocSession, FaceSelection, PatternRuleSpec, Refusal, SessionOp};

#[test]
fn two_picks_one_choice_one_committed_edit() {
    let tol = Tol::witness();
    let bench = asm::bench("placement", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);

    // post_b's world mate off, so the mate places it: its bundle is the
    // empty one.
    asm::unpin(&mut session, bench.post_b);

    // The first pick, on post_b's copy, only opens the editor on it:
    // it seats nothing and focuses no row. The next, on the copy again,
    // starts a mate row with its on seat; the third, elsewhere, its to
    // seat.
    let mut tool = PlacementEditor::new();
    assert!(tool.door().is_none(), "no pick, no door");
    assert!(tool.pick(session.doc(), post_top.clone()).is_none());
    assert!(
        tool.door()
            .is_some_and(|door| door.placement == bench.post_b),
        "a pick on a copy opens its placement"
    );
    assert!(
        tool.rows().is_empty() && tool.active().is_none(),
        "the opening pick seats nothing: {:?}",
        tool.rows()
    );
    assert!(tool.pick(session.doc(), post_top.clone()).is_none());
    assert_eq!(
        tool.active(),
        Some(0),
        "a pick with no row focused starts one"
    );
    assert!(tool.pick(session.doc(), shelf_bottom.clone()).is_none());
    let row = &tool.rows()[tool.active().expect("a pick focused a row")];
    assert_eq!(
        row.side(MateSide::On)
            .pick(MateSeat::One)
            .and_then(|p| p.pick().face()),
        Some(&post_top)
    );
    assert_eq!(
        row.side(MateSide::To)
            .pick(MateSeat::One)
            .and_then(|p| p.pick().face()),
        Some(&shelf_bottom)
    );

    // The proposal: each side IS the picked face read as a plane, by the
    // part's own name, resolved at every evaluation.
    let proposal =
        common::proposed(&session, &tool, asm::seat_choice()).expect("the seat proposes");
    let (doc, _) = session.landed_pair().expect("landed");
    assert_eq!(proposal.door.placement, bench.post_b, "the on pick's copy");
    for (coord, by) in asm::middle_seat_values() {
        assert!(
            proposal
                .values
                .iter()
                .any(|row| row.coord == coord && row.by == by && row.from == ValueFrom::Typed),
            "the typed {coord:?} is a value row: {:?}",
            proposal.values
        );
    }
    let [mate] = &proposal.mates[..] else {
        panic!("one live mate: {:?}", proposal.mates)
    };
    // The on pick is post_b's top cap: the side names the POST's own
    // cap row, not numbers read at the instance's world spot.
    assert_eq!(
        asm::side_face(doc, &mate.on[0]),
        Some(bench.post_top.clone()),
        "the on side is the post's own cap face"
    );
    assert_eq!(
        asm::side_face(doc, &mate.to[0]),
        Some(bench.shelf_bottom.clone()),
        "the to side is the shelf's own underside"
    );
    let rest = crate::fixture::rest(mate.on[0].clone(), mate.to[0].clone());
    assert_eq!(
        (&mate.mate.on, &mate.mate.to),
        (&rest.on, &rest.to),
        "two planes, the target flipped: the faces rest against each other"
    );

    // post_b stands in a space of its own and the shelf in the world: a
    // mate reads its `to` in its placement's target, so the door refuses
    // the mate, naming both spaces, and nothing is recorded.
    let before = session.committed_doc().clone();
    let refused = session.perform(proposal.op());
    let own = before.node_space(bench.post_b).expect("post_b is placed");
    assert!(
        matches!(
            refused.refusal.as_ref(),
            Some(viewer::session::Refusal::Edit(error))
                if matches!(
                    error.as_ref(),
                    pncad::document::EditError::SpaceMismatch { a, b, .. }
                        if [a.id(), b.id()].contains(&own)
                            && [a.id(), b.id()].contains(&pncad::document::VarId::WORLD)
                )
        ),
        "a mate across two spaces refuses: {:?}",
        refused.refusal
    );
    assert!(refused.committed.is_empty(), "nothing is recorded");
    assert!(
        session.committed_doc().bit_eq(&before),
        "the document stands"
    );

    // The panel names both spaces and offers "Into" the shelf's: the
    // copy's target re-seated, in the same change as the mate here. One
    // committed action, through the session's one door, into post_b's
    // bundle: the target, the mate and its values.
    let (landed, ev) = session.landed_pair().expect("landed");
    assert_eq!(
        tool.off_target(landed, ev),
        [(
            viewer::placement::Reading::Mate(0),
            pncad::document::VarId::WORLD
        )],
        "the row is marked as reading the shelf's space"
    );
    common::into_to_space(&session, &mut tool);
    let proposal =
        common::proposed(&session, &tool, asm::seat_choice()).expect("the seat proposes");
    let mate = common::commit_mate(&mut session, proposal.op());
    assert_eq!(mate.placement, bench.post_b, "the mate places post_b");

    // The placement is SOLVED from the mate: the two picked FACES now
    // rest in world space — their poses read off the landed evaluation
    // lie in one plane, facing each other — and the values put post_b
    // under the shelf's middle.
    assert_faces_rest(&session, &post_top, &shelf_bottom, "the seat");
    asm::assert_solved_at(
        &session,
        bench.post_b,
        &asm::seated_at(asm::SHELF_LENGTH / 2.0),
        "the values seat post_b",
    );
    // And every row still evaluates (the mate node included).
    common::assert_every_row_built(&session, "every row");
}

#[test]
fn the_tool_refuses_typed_what_the_picks_do_not_admit() {
    let tol = Tol::witness();
    let bench = asm::bench("materefuse", tol);
    let session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);

    // No picks yet: no door.
    let tool = PlacementEditor::new();
    assert!(matches!(
        common::proposed(&session, &tool, asm::seat_choice()),
        Err(PlacementError::NoDoor)
    ));

    // Both picks on ONE instance: a pick on the copy is its on pick,
    // whatever its order, so the second replaces the first and the to
    // seat stays empty — no mate of the copy on itself is authored. The
    // new row is incomplete, and the bundle leaves it out.
    let mut tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), post_top.clone());
    let new = tool.active().expect("the pick started a row");
    assert!(
        tool.rows()[new].loaded().is_none() && tool.incomplete(new),
        "the new row's to seat is empty: {:?}",
        tool.rows()[new]
    );
    let proposal = common::proposed(&session, &tool, asm::seat_choice())
        .expect("an incomplete row holds nothing back");
    assert_eq!(
        proposal.mates.len(),
        new,
        "the bundle writes the loaded mates alone"
    );

    // A vanished pick refuses typed when asked WITHOUT a reconcile
    // (the reconcile row below is the graceful path): the deleted
    // instance is no longer in the document, and the refusal says so.
    let mut tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), post_top);
    tool.pick(session.doc(), shelf_bottom);
    let mut session2 = asm::open_bench(&bench, tol);
    session2.perform(SessionOp::DeleteNode {
        node: bench.shelf_i,
    });
    session2.pump();
    assert!(matches!(
        common::proposed(&session2, &tool, asm::seat_choice()),
        Err(PlacementError::PickGone {
            side: MateSide::To,
            ..
        })
    ));
}

/// **The choice's own refusals come before any pick is read**: a kind
/// the editor reads off no pick and a sense on a kind that has none are
/// facts about the CHOICE alone, refused here with the picks' instance
/// deleted out from under the tool, which the pick door would refuse
/// were it reached. A number typed on a freedom the mates do not leave
/// is said dropped once the mates are read: the freedoms are the
/// kernel's (`Placed::freedoms`).
#[test]
fn the_tool_refuses_the_choices_own_faults_before_any_pick() {
    use pncad::document::{Coord, TargetAxis, VarKind};
    let tol = Tol::witness();
    let bench = asm::bench("matetable", tol);
    let session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    let mut tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), post_top);
    tool.pick(session.doc(), shelf_bottom);
    let mut gone = asm::open_bench(&bench, tol);
    gone.perform(SessionOp::DeleteNode {
        node: bench.shelf_i,
    });
    gone.pump();
    let mut choice = asm::seat_choice();
    choice.kind = VarKind::Length;
    assert!(
        matches!(
            common::proposed(&gone, &tool, choice),
            Err(PlacementError::KindNotOffered {
                kind: VarKind::Length
            })
        ),
        "a length is no pose"
    );
    let mut choice = asm::seat_choice();
    choice.kind = VarKind::Point;
    assert!(
        matches!(
            common::proposed(&gone, &tool, choice),
            Err(PlacementError::NoSense {
                kind: VarKind::Point
            })
        ),
        "a point has no sense to turn round"
    );
    // A choice whose every part is admitted reaches the pick door,
    // which is what "before any pick" means here.
    assert!(matches!(
        common::proposed(&gone, &tool, asm::seat_choice()),
        Err(PlacementError::PickGone {
            side: MateSide::To,
            ..
        })
    ));
    // A spin about the target's x is a link of a chain, which a plane
    // mate does not leave: the draft says it dropped, and still applies.
    let mut choice = asm::seat_choice();
    choice
        .values
        .push((Coord::Spin(Some(TargetAxis::X)), ang(0.1)));
    let proposal = common::proposed(&session, &tool, choice).expect("the draft still applies");
    assert!(
        proposal
            .dropped
            .iter()
            .any(|row| row.coord == Coord::Spin(Some(TargetAxis::X))
                && row.from == viewer::placement::ValueFrom::Typed),
        "the typed spin is said dropped: {:?}",
        proposal.dropped
    );
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

#[test]
fn a_vanished_pick_degrades_the_tool_one_step_typed() {
    let tol = Tol::witness();
    let bench = asm::bench("matevanish", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    let mut tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), shelf_bottom.clone());
    let held_line = viewer::nodes::said(&viewer::test_support::mate_line(
        &tool,
        0,
        viewer::frame::landed_speaker(session.landed_pair()),
    ));

    // The SECOND pick's instance is deleted out from under the tool.
    session.perform(SessionOp::DeleteNode {
        node: bench.shelf_i,
    });
    session.pump();
    let (doc, eval) = session.landed_pair().expect("landed");
    let events = tool.reconcile(session.committed_doc(), (doc, eval));
    // The lost pick's seat is empty, the other held, the drop typed
    // with its row, side and seat and the resolution verdict.
    assert_eq!(events.len(), 1);
    assert!(matches!(
        &events[0],
        PlacementEvent::PickLost {
            row: viewer::placement::RowAt { row: 0, .. },
            side: MateSide::To,
            seat: MateSeat::One,
            ..
        }
    ));
    // The notice says the copy as the document spoke it when it was
    // picked, though the document that dropped it no longer holds it. The
    // part went from the run with its last copy, so the face is said by
    // its kind and not in the part's words.
    // The shelf's underside is the start cap of the part's own extrude,
    // on the shelf's instance: words, its tag on hover (G4).
    let said = "Instance's copy of the start cap of Extrude";
    assert!(held_line.ends_with(&format!("to: {said}")), "{held_line:?}");
    assert_eq!(
        viewer::nodes::said(
            &Said(&events[0], viewer::frame::landed_speaker(Some((doc, eval)))).sentence()
        ),
        "the mate 1 to pick (Instance's copy of a face) no longer resolves; the tool dropped it"
    );
    let row = &tool.rows()[0];
    assert_eq!(
        row.side(MateSide::On)
            .pick(MateSeat::One)
            .and_then(|p| p.pick().face()),
        Some(&post_top),
        "the on pick is held"
    );
    assert!(
        row.side(MateSide::To).pick(MateSeat::One).is_none(),
        "its seat is empty"
    );

    // A reconcile against an unchanged pair is quiet.
    assert!(
        tool.reconcile(session.committed_doc(), (doc, eval))
            .is_empty()
    );

    // The copy the editor is on goes too: it holds nothing,
    // said.
    session.perform(SessionOp::DeleteNode { node: bench.post_b });
    session.pump();
    let (doc, eval) = session.landed_pair().expect("landed");
    let events = tool.reconcile(session.committed_doc(), (doc, eval));
    assert!(
        matches!(
            &events[..],
            [
                PlacementEvent::PickLost { side: MateSide::On, .. },
                PlacementEvent::PlacementGone { placement },
            ] if placement.id() == bench.post_b
        ),
        "the on pick's drop, then the door's: {events:?}"
    );
    assert!(tool.door().is_none());
}

/// The linear spacing the pattern rows step post_b by — wide enough
/// that copy 1 stands clear of copy 0 and of the shelf, so a ray
/// reaches exactly one of them.
const PATTERN_STEP: f64 = 0.04;

/// **What draws each of `pattern`'s members** (A10): the family stands
/// in post_b's space, the world, so it draws its own members, member 0
/// where post_b itself stands. Answers post_b, then the family once per
/// later member, in member order.
fn place_copies(
    session: &mut DocSession,
    bench: &asm::Bench,
    pattern: RecipeNodeId,
    count: usize,
) -> Vec<RecipeNodeId> {
    session.pump();
    std::iter::once(bench.post_b)
        .chain(std::iter::repeat_n(pattern, count - 1))
        .collect()
}

/// **The member indices a name's head is qualified by**, outermost
/// first — `None` for a head that is no family member.
fn member_at(seg: Option<&RoleSeg>) -> Option<Vec<u32>> {
    match seg {
        Some(RoleSeg::Member { at, .. }) => Some(at.iter().map(|&(_, i)| i).collect()),
        _ => None,
    }
}

/// Pattern post_b twice along +x ([`place_copies`]), and answer the
/// family's placement and what draws each member.
fn patterned_post(
    session: &mut DocSession,
    bench: &asm::Bench,
) -> (RecipeNodeId, Vec<RecipeNodeId>) {
    let pattern = common::session_insert(
        session,
        SessionOp::AddPattern {
            input: bench.post_b.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(PATTERN_STEP),
            },
        },
    );
    let parts = place_copies(session, bench, pattern, 2);
    (pattern, parts)
}

/// A pick on pattern copy `i` of the patterned post's top cap.
fn copy_pick(session: &DocSession, i: u32) -> FaceSelection {
    asm::pick_face(
        session,
        &asm::down_at(
            asm::POST_B_AT[0] + f64::from(i) * PATTERN_STEP + asm::POST_SECTION / 2.0,
            asm::POST_B_AT[1] + asm::POST_SECTION / 2.0,
        ),
    )
}

/// **The shelf rested on a picked copy**, through the tool: the shelf's
/// underside first — `on`, the copy the mate places — then `target`,
/// with no value named, so the gesture pins the shelf where the snap
/// puts it and its underside rests on the target's face.
fn shelf_on(
    session: &DocSession,
    shelf_bottom: &FaceSelection,
    target: &FaceSelection,
) -> viewer::placement::PlacementProposal {
    let mut tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    tool.pick(session.doc(), shelf_bottom.clone());
    tool.pick(session.doc(), shelf_bottom.clone());
    tool.pick(session.doc(), target.clone());
    // Where the shelf is in a space of its own, its "into" row is set to
    // the target's, in the same change as the rest.
    let (doc, ev) = session.landed_pair().expect("landed");
    if !tool.off_target(doc, ev).is_empty() {
        common::into_to_space(session, &mut tool);
    }
    let mut choice = asm::seat_choice();
    choice.values = Vec::new();
    common::proposed(session, &tool, choice).expect("the shelf's rest proposes")
}

/// **The name a target pick on a placement's copy carries**: the
/// copied body's own name for the face, which a copy carries as it is.
fn own_name(side: &pncad::document::SitedRef) -> pncad::prelude::StableName {
    side.name.clone()
}

/// **A pattern-placed copy is a target, and the shelf rests on it.** The
/// tool reads the target where it was picked — the copy's placement,
/// under the family's `Member`-headed name — and the solve reads
/// that face as the copy carries it.
#[test]
fn a_pattern_placed_pick_is_a_target_the_shelf_rests_on() {
    let tol = Tol::witness();
    let bench = asm::bench("matepattern", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (pattern, parts) = patterned_post(&mut session, &bench);

    let copy_one = copy_pick(&session, 1);
    assert_eq!(
        copy_one.node,
        common::drawn_node(session.committed_doc(), parts[1]),
        "the ray met copy 1's placement"
    );
    let shelf_bottom = asm::shelf_underside(&session);
    // The shelf's own pin comes off before the editor loads its bundle.
    asm::unpin(&mut session, bench.shelf_i);
    let proposal = shelf_on(&session, &shelf_bottom, &copy_one);
    assert_eq!(
        proposal.door.placement, bench.shelf_i,
        "the mate places the shelf"
    );

    // The target is read where the ray met it, `Member`-headed on the
    // family's placement.
    assert_eq!(proposal.mates[0].to[0].at, copy_one.node);
    let own = own_name(&proposal.mates[0].to[0]);
    assert_eq!(own.node, pattern);
    assert!(
        member_at(own.path.first()) == Some(vec![1]),
        "the copy rides in the head: {:?}",
        own.path.first()
    );

    // And it SOLVES: the shelf's world mate comes off, the mate places
    // the shelf on copy 1, and the two picked faces rest in the world
    // the evaluation draws. A tool that read the master's face would
    // land the shelf one step away from copy 1.
    let mate = common::commit_mate(&mut session, proposal.op());
    let (doc, _) = session.landed_pair().expect("landed");
    assert!(
        common::solve(&session, doc, tol)
            .fault(mate.placement)
            .is_none(),
        "the shelf on the pattern copy solves: {:?}",
        common::solve(&session, doc, tol).fault(mate.placement)
    );
    assert_faces_rest(&session, &copy_one, &shelf_bottom, "the pattern copy");
    let (_, eval) = session.landed_pair().expect("landed");
    // The face the solve read is copy 1's cap and not the master's: a
    // cap's frame is its sketch frame carried with the body, so copy 1's
    // stands one pattern step along from the master's corner. (The rest
    // mate fixes only the plane; the shelf keeps its own authored `x`,
    // so where the shelf stands in the plane tells the two apart only
    // through this.)
    let cap = face_frame(eval, copy_one.node, &copy_one.name).expect("copy 1's cap");
    assert!(
        (cap.origin.x - (asm::POST_B_AT[0] + PATTERN_STEP)).abs() < 1e-12,
        "the mate read copy 1's cap, not the master's: {:?}",
        cap.origin
    );
    common::assert_every_row_built(&session, "every row");
}

/// **A9 — a pick on a pattern copy OVER A PLACEMENT is a target**, read
/// at the node the ray met: the copy's placement, under the pattern's
/// copy-headed name. The composed offset is the solve's to apply.
#[test]
fn a_pattern_copy_over_a_transform_is_an_instance_pick() {
    let tol = Tol::witness();
    let bench = asm::bench("matepatternnon", tol);
    // A placement between the instance and the pattern — a Place of
    // the instance's copy, every value zero: the pattern's input is a
    // `Place`, not an `InstantiatePart`, which is one of the heads
    // `member_of` declines.
    let moved = asm::store_place_over(&bench, bench.post_b, tol);
    let mut session = asm::open_bench(&bench, tol);
    session.pump();
    assert!(
        matches!(
            session.committed_doc().node(moved),
            Some(pncad::document::Node::Place { .. })
        ),
        "the pattern's head is a Place"
    );
    let pattern = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: moved.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(PATTERN_STEP),
            },
        },
    );
    let parts = place_copies(&mut session, &bench, pattern, 2);

    let copy_one = copy_pick(&session, 1);
    assert_eq!(
        copy_one.node,
        common::drawn_node(session.committed_doc(), parts[1])
    );
    let shelf_bottom = asm::shelf_underside(&session);
    let proposal = shelf_on(&session, &shelf_bottom, &copy_one);
    assert_eq!(
        proposal.mates[0].to[0].at, copy_one.node,
        "the target is read at the copy the ray met"
    );
    let own = own_name(&proposal.mates[0].to[0]);
    assert_eq!(own.node, pattern, "and names that copy");
    assert!(
        member_at(own.path.first()) == Some(vec![1]),
        "the copy the ray hit: {:?}",
        own.path.first()
    );
    assert_eq!(
        proposal.mates[0].on[0].at, bench.shelf_i,
        "an untransformed pick is read at its own instance"
    );
    let _ = moved;
}

/// How far along y the union row places its union's copy, clear of
/// the posts and the shelf.
const UNION_SHIFT: f64 = -0.1;

/// **A pick on a UNION of placed instances is a target** read where the
/// ray met it: the union's copy, under the name the union carries for
/// its member's face (`RoleSeg::From`), and proposes a valid mate.
#[test]
fn a_pick_on_a_union_of_instances_stands_on_the_member() {
    let tol = Tol::witness();
    let bench = asm::bench("mateunion", tol);
    let session = asm::open_bench(&bench, tol);
    let mut doc = session.committed_doc().clone();
    let members = vec![
        asm::copy(&bench, &doc, bench.post_a),
        asm::copy(&bench, &doc, bench.post_b),
    ];
    let union = common::insert_into(
        &mut doc,
        pncad::document::Node::Union {
            members: pncad::document::Bodies::spelled(members),
        },
        tol,
    );
    let post_b_read = doc.output(bench.post_b, 0);
    // The union is placed beside the posts, which stand on their own
    // pins: its copy is pinned `UNION_SHIFT` along y, clear of them.
    let (doc, union_copy) = common::inserted(
        &doc,
        crate::fixture::stood(pncad::document::BodyRead::plain(
            pncad::document::Operand::from(union),
        )),
        tol,
    );
    let doc = common::pin(
        &doc,
        union_copy,
        &editor_core::test_support::shift([0.0, UNION_SHIFT, 0.0]),
        &bench.opts(),
        tol,
    );
    let mut ws = pncad::workspace::Workspace::open(&bench.dir).expect("the workspace opens");
    ws.resave(
        &doc,
        pncad::workspace::Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        tol,
    )
    .expect("the assembly stores");
    let mut session = asm::open_bench(&bench, tol);
    session.pump();
    let post_top = asm::pick_face(
        &session,
        &asm::down_at(
            asm::POST_B_AT[0] + asm::POST_SECTION / 2.0,
            asm::POST_B_AT[1] + UNION_SHIFT + asm::POST_SECTION / 2.0,
        ),
    );
    assert_eq!(post_top.node, union_copy, "the ray met the union's copy");
    assert!(
        matches!(
            post_top.name.path.first(),
            Some(RoleSeg::From { read, .. }) if Some(*read) == post_b_read
        ),
        "the union names post_b's face as its member's: {:?}",
        post_top.name
    );
    let shelf_bottom = asm::shelf_underside(&session);
    let proposal = shelf_on(&session, &shelf_bottom, &post_top);
    assert_eq!(
        proposal.mates[0].to[0].at, union_copy,
        "the target is read at the union's copy"
    );
    assert_eq!(
        proposal.mates[0].to[0].name.clone(),
        post_top.name,
        "by the name the union carries for post_b's face"
    );
}

/// **The Place tool reads a pick through a union by A11's member
/// walk**: one rule decides which door a pick opens. A face of the union's own body, named as post_b's
/// member face, opens the editor on the copy the walk reaches — not
/// Place on the union.
#[test]
fn the_place_tool_reaches_an_instance_through_a_unions_name() {
    let tol = Tol::witness();
    let bench = asm::bench("transformunion", tol);
    let session = asm::open_bench(&bench, tol);
    let mut doc = session.committed_doc().clone();
    let members = vec![
        asm::copy(&bench, &doc, bench.post_a),
        asm::copy(&bench, &doc, bench.post_b),
    ];
    let union = common::insert_into(
        &mut doc,
        pncad::document::Node::Union {
            members: pncad::document::Bodies::spelled(members.clone()),
        },
        tol,
    );
    let (doc, union_copy) = common::inserted(
        &doc,
        crate::fixture::stood(pncad::document::BodyRead::plain(
            pncad::document::Operand::from(union),
        )),
        tol,
    );
    let doc = common::pin(
        &doc,
        union_copy,
        &editor_core::test_support::shift([0.0, UNION_SHIFT, 0.0]),
        &bench.opts(),
        tol,
    );
    let mut ws = pncad::workspace::Workspace::open(&bench.dir).expect("the workspace opens");
    ws.resave(
        &doc,
        pncad::workspace::Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        tol,
    )
    .expect("the assembly stores");
    let mut session = asm::open_bench(&bench, tol);
    session.pump();
    let on_copy = asm::pick_face(
        &session,
        &asm::down_at(
            asm::POST_B_AT[0] + asm::POST_SECTION / 2.0,
            asm::POST_B_AT[1] + UNION_SHIFT + asm::POST_SECTION / 2.0,
        ),
    );
    // The same face, picked on the union's own body.
    let on_union = viewer::session::FaceSelection {
        node: union,
        ..on_copy.clone()
    };
    let doc = session.committed_doc();
    let walked = pncad::document::member_of(
        doc,
        &pncad::document::SitedRef::new(union, on_union.name.clone()),
    )
    .expect("the walk reaches post_b's member")
    .instance;
    let editor =
        common::view_picked(doc, on_union).unwrap_or_else(|event| panic!("a door opens: {event}"));
    std::fs::remove_dir_all(&bench.dir).expect("removable");
    assert!(
        editor.door().is_some_and(|door| door.placement == walked),
        "the editor on {walked:?}, which the walk reaches: {:?}",
        editor.door()
    );
    assert!(
        walked != union && walked != bench.post_a,
        "post_b's member, not {walked:?}"
    );
}

/// The quarter turn the circular row spins post_b by.
const QUARTER_TURN: f64 = core::f64::consts::FRAC_PI_2;

/// Pattern post_b twice about the world +y axis and answer the
/// family's placement.
///
/// A quarter turn about +y carries the post's top cap from `z =
/// POST_HEIGHT` facing +z to `x = POST_HEIGHT` facing +x, standing
/// copy 1 below the ground plane and clear of everything else the
/// bench draws — so one horizontal ray reaches that cap and nothing
/// else. The ROTATION is the point: a linear rule moves only the
/// origin, and a frame has two more channels.
fn spun_post(session: &mut DocSession, bench: &asm::Bench) -> RecipeNodeId {
    session.pump();
    let pattern = common::session_insert(
        session,
        SessionOp::AddPattern {
            input: bench.post_b.into(),
            count: 2,
            rule: PatternRuleSpec::Circular {
                axis: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Y),
                step: ang(QUARTER_TURN),
            },
        },
    );
    place_copies(session, bench, pattern, 2);
    pattern
}

/// The master entity a family member's pick names, from the `Member`
/// qualifier its head carries; a pick on no member names it itself.
fn master_face(pick: &FaceSelection) -> pncad::prelude::StableName {
    let face = match pick.name.path.first() {
        Some(RoleSeg::Member { of, .. }) => (**of).clone(),
        _ => pick.name.clone(),
    };
    // Since PERF PR 11250 an instance marks every name of its copy, so the
    // master's face is the part's name under that mark.
    crate::fixture::unmarked(&face).clone()
}

/// **A ROTATED copy is a target whose rotation is applied once.** A
/// circular rule folds a rotation into the copy's placement, so the
/// shelf resting on the spun copy's cap faces the way that cap faces —
/// `-x`, under a cap facing `+x` — and not the way the master's does.
#[test]
fn a_circular_pattern_copy_is_a_target_whose_rotation_is_applied_once() {
    let tol = Tol::witness();
    let bench = asm::bench("matespun", tol);
    let mut session = asm::open_bench(&bench, tol);
    let pattern = spun_post(&mut session, &bench);

    // Member 0 stands where post_b does (the rule's identity step), so
    // a ray onto that cap meets two coincident copies; copy 1's cap
    // faces +x, under the ground plane, and is picked along -x.
    let half = asm::POST_SECTION / 2.0;
    let copy_one = asm::pick_face(
        &session,
        &common::along_x(-1.0, asm::POST_B_AT[1] + half, -(asm::POST_B_AT[0] + half)),
    );
    assert_eq!(
        copy_one.node, pattern,
        "the ray met the family's member: {copy_one:?}"
    );
    assert_eq!(
        member_at(copy_one.name.path.first()),
        Some(vec![1]),
        "the copy rides in the head: {:?}",
        copy_one.name
    );
    // The ray met the post's own top cap, on the spun member.
    assert_eq!(
        master_face(&copy_one),
        bench.post_top,
        "one part-local face, on the member"
    );

    let shelf_bottom = asm::shelf_underside(&session);
    // The shelf's own pin comes off before the editor loads its bundle.
    asm::unpin(&mut session, bench.shelf_i);
    let spun = shelf_on(&session, &shelf_bottom, &copy_one);

    // And it SOLVES: the shelf's underside rests on the spun copy's cap
    // in the world the evaluation draws, which is the pattern's
    // rotation being applied exactly once. The shelf's world mate comes
    // off, so the mate places the shelf against the spun copy.
    let mate = common::commit_mate(&mut session, spun.op());
    let (doc, _) = session.landed_pair().expect("landed");
    assert!(
        common::solve(&session, doc, tol)
            .fault(mate.placement)
            .is_none(),
        "the spun member solves: {:?}",
        common::solve(&session, doc, tol).fault(mate.placement)
    );
    assert_faces_rest(&session, &copy_one, &shelf_bottom, "the spun copy");
    let (_, eval) = session.landed_pair().expect("landed");
    let underside = face_frame(eval, shelf_bottom.node, &shelf_bottom.name).expect("underside");
    assert!(
        (underside.axis.x + 1.0).abs() < 1e-9,
        "the shelf's underside faces -x, onto the spun cap: {:?}",
        underside.axis
    );
}

/// **No free-move door opens on a circular pattern's copy or its
/// master, before or after a mate names the copy.** The members are
/// drawn through the family's placement, which stands in the world
/// ([`AdmissionFault::InTheWorld`]); post_b, whose own place the family
/// draws as member 0, is no handle on the picture
/// ([`AdmissionFault::NotDrawn`]). The shelf, out of the world until
/// the tool rests it on copy 1, is the contrast: free-move opens on it
/// before the mate and refuses after.
#[test]
fn a_mate_on_a_pattern_copy_is_answered_by_free_move_on_the_family_and_its_master() {
    let tol = Tol::witness();
    let bench = asm::bench("matespunfree", tol);
    let mut session = asm::open_bench(&bench, tol);
    let pattern = spun_post(&mut session, &bench);
    let half = asm::POST_SECTION / 2.0;
    let copy_one = asm::pick_face(
        &session,
        &common::along_x(-1.0, asm::POST_B_AT[1] + half, -(asm::POST_B_AT[0] + half)),
    );
    assert_eq!(copy_one.node, pattern, "the ray met the family's member");
    let shelf_bottom = asm::shelf_underside(&session);
    asm::unpin(&mut session, bench.shelf_i);

    let neither_door_opens = |session: &mut DocSession, when: &str| {
        let master = session.perform(SessionOp::BeginFreeMove { node: bench.post_b });
        assert!(
            matches!(
                master.refusal,
                Some(Refusal::Display(DisplayFault::Admission(
                    AdmissionFault::NotDrawn { .. }
                )))
            ),
            "{when}, the family draws post_b, which is no handle: {:?}",
            master.refusal
        );
        let family = session.perform(SessionOp::BeginFreeMove { node: pattern });
        match family.refusal {
            Some(Refusal::Display(DisplayFault::Admission(AdmissionFault::InTheWorld {
                node: refused,
            }))) => assert_eq!(
                refused.id(),
                pattern,
                "{when}: the refusal names the family"
            ),
            other => panic!("{when}, the family's placement refuses typed, got {other:?}"),
        }
    };
    neither_door_opens(&mut session, "unmated");
    let shelf = session.perform(SessionOp::BeginFreeMove {
        node: bench.shelf_i,
    });
    assert!(
        shelf.refusal.is_none(),
        "unmated, the shelf moves its own space: {:?}",
        shelf.refusal
    );
    session.perform(SessionOp::CancelFreeMove);

    let rest = shelf_on(&session, &shelf_bottom, &copy_one);
    assert_eq!(rest.mates[0].to[0].at, pattern, "the mate names copy 1");
    common::commit_mate(&mut session, rest.op());

    neither_door_opens(&mut session, "mated");
    let shelf = session.perform(SessionOp::BeginFreeMove {
        node: bench.shelf_i,
    });
    assert!(
        matches!(
            shelf.refusal,
            Some(Refusal::Display(DisplayFault::Admission(
                AdmissionFault::InTheWorld { .. }
            )))
        ),
        "mated onto copy 1, the shelf is in the world: {:?}",
        shelf.refusal
    );
}

// ---- the member chain: a nested copy, and a read member ----

/// The step the nested assembly's two rules take, metres.
const NEST_STEP: f64 = 0.04;

/// **A nested-copy assembly, authored into the bench's workspace and
/// opened through the ordinary `Open` door** — which is what wires
/// the resolver, so the picks below are real rays onto real bodies.
///
/// A family over a read of member 1 of a family over the post: the
/// read between the two families chooses one inner member for the
/// outer family to replicate, which is the shape the picks below want.
/// A second read selecting inner member 0 stands beside it, so the same
/// document offers both picks this pair of rows wants: one on a nested
/// member, one on a member read. The families and the reads stand in a
/// space of their own, which no placement but the two below reaches the
/// world from: the world (A10) is the shelf, the post, the read of inner
/// member 1 and the read of outer member 1, each copied in at the
/// identity.
///
/// Returns the session and `(post instance, shelf instance, inner,
/// part, outer, loose part, outer member 1's read)`; the loose read is
/// authored but not placed.
pub(crate) fn nested_session(
    bench: &asm::Bench,
    tag: &str,
    tol: Tol,
) -> (DocSession, [RecipeNodeId; 7]) {
    use pncad::document::{
        BodyRead, Doc, DocumentId, Formula, Node, Operand, Placed, ProfileProgram, VarId, stand,
    };
    let mut doc: Doc<ProfileProgram> = Doc::empty(DocumentId::derive(tag), tol);
    let shelf_i = asm::instance_at(&mut doc, bench.shelf, asm::SHELF_AT, &bench.opts(), tol);
    let post_i = asm::instance_at(&mut doc, bench.post, asm::POST_B_AT, &bench.opts(), tol);
    let room = common::insert_into(&mut doc, Node::Space, tol);
    let room_space = doc.output(room, 0).expect("a new space defines its space");
    let room = Operand::Var(room_space);
    let family = |doc: Doc<ProfileProgram>, name: &str, of: RecipeNodeId, dir: [f64; 3]| {
        let (doc, k) = crate::fixture::index(doc, name, 2);
        let placed = Placed::of(
            &doc,
            Vec::new(),
            crate::fixture::slides_along(k, dir, NEST_STEP),
        );
        let (doc, copies) = crate::fixture::insert(
            doc,
            Node::place(
                BodyRead::plain(Operand::Node(of)),
                room.clone(),
                placed.bundle(),
            ),
        );
        // The copies are the binder's yield (D10 `[repetition]`).
        (crate::fixture::yielded(doc, copies), copies)
    };
    let read = |doc: Doc<ProfileProgram>, of: RecipeNodeId, at: i64, into: Operand| {
        crate::fixture::insert(
            doc,
            Node::place(
                BodyRead::indexed(of, vec![Formula::count(at)]),
                into,
                stand().bundle(),
            ),
        )
    };
    let (doc, inner) = family(doc, "i", post_i, [1.0, 0.0, 0.0]);
    let (doc, part) = read(doc, inner, 1, room.clone());
    let (doc, outer) = family(doc, "j", part, [0.0, 1.0, 0.0]);
    let (doc, loose) = read(doc, inner, 0, room.clone());
    let (doc, outer_one) = read(doc, outer, 1, room.clone());
    // The instances stand on their own world mates; of the members, only
    // those no other drawn copy coincides with are copied into the
    // world: `part` (inner member 1, which outer member 0 repeats) and
    // outer member 1. Inner member 0 is where post_i itself is drawn.
    let world = Operand::Var(VarId::WORLD);
    let (doc, _) = crate::fixture::insert(
        doc,
        Node::place(
            BodyRead::plain(Operand::Node(part)),
            world.clone(),
            stand().bundle(),
        ),
    );
    let (doc, _) = crate::fixture::insert(
        doc,
        Node::place(
            BodyRead::plain(Operand::Node(outer_one)),
            world,
            stand().bundle(),
        ),
    );
    let doc = editor_core::test_support::assemble_world_copies(doc, tol);
    let mut ws = pncad::workspace::Workspace::open(&bench.dir).expect("the workspace opens");
    let path = ws
        .create(&doc, &[], pncad::workspace::Missing::Refuse, tol)
        .expect("the nested assembly stores");
    let mut session = DocSession::inline(Doc::empty_derived("nested-boot", tol), tol);
    let outcome = session.perform(SessionOp::Open(path));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    // The room draws the members no read takes, where the world copies
    // stand: hidden, so the rows' rays meet the world's picture alone.
    let hidden = session.perform(SessionOp::SetSpaceHidden {
        space: room_space,
        hidden: true,
    });
    assert!(hidden.refusal.is_none(), "{:?}", hidden.refusal);
    (
        session,
        [post_i, shelf_i, inner, part, outer, loose, outer_one],
    )
}

/// The two picked faces rest in the world the evaluation draws: `a`
/// lies in `b`'s plane and the two face each other.
fn assert_faces_rest(session: &DocSession, a: &FaceSelection, b: &FaceSelection, what: &str) {
    let (_, eval) = session.landed_pair().expect("landed");
    let fa = face_frame(eval, a.node, &a.name).expect("the picked cap");
    let fb = face_frame(eval, b.node, &b.name).expect("the shelf's underside");
    assert!(
        (fa.origin - fb.origin).dot(fb.axis).abs() < 1e-9,
        "{what}: the mated faces lie in one plane: {:?} vs {:?}",
        fa.origin,
        fb.origin
    );
    assert!(
        (fa.axis + fb.axis).norm() < 1e-9,
        "{what}: the mated faces face each other: {:?} vs {:?}",
        fa.axis,
        fb.axis
    );
}

/// **A pick on a NESTED copy is a target, and the shelf rests on it.**
/// The target wears one `Member` per level, and the composed offset
/// `M₂(1) ∘ M₁(1)` is the solve's to apply.
#[test]
fn a_nested_copy_pick_is_a_target_and_seats() {
    let tol = Tol::witness();
    let bench = asm::bench("matenest", tol);
    let (mut session, [_post, shelf, inner, _part, outer, _loose, outer_one]) =
        nested_session(&bench, "gui4-nested-copy", tol);

    let nested = asm::pick_face(
        &session,
        &asm::down_at(
            asm::POST_B_AT[0] + NEST_STEP + asm::POST_SECTION / 2.0,
            asm::POST_B_AT[1] + NEST_STEP + asm::POST_SECTION / 2.0,
        ),
    );
    assert_eq!(
        nested.node,
        common::copy_of(session.committed_doc(), outer_one),
        "the ray met the outer family's member 1, placed"
    );
    let shelf_bottom = asm::shelf_underside(&session);
    // The shelf's own pin comes off before the editor loads its bundle.
    asm::unpin(&mut session, shelf);
    let proposal = shelf_on(&session, &shelf_bottom, &nested);

    // The target wears one `Member` per level, outermost first, and is
    // read at the copy the ray met.
    assert_eq!(proposal.mates[0].to[0].at, nested.node);
    let own = own_name(&proposal.mates[0].to[0]);
    assert_eq!(own.node, outer);
    assert_eq!(
        member_at(own.path.first()),
        Some(vec![1]),
        "the outer member rides in the head: {own:?}"
    );
    let Some(RoleSeg::Member { of, .. }) = own.path.first() else {
        panic!("the outer member rides in the head: {own:?}");
    };
    assert_eq!(of.node, inner, "and the inner name under it");
    assert_eq!(
        member_at(of.path.first()),
        Some(vec![1]),
        "the inner member rides in the inner head: {of:?}"
    );

    // The shelf's world mate off, so the mate places the shelf against
    // the nested copy.
    let mate = common::commit_mate(&mut session, proposal.op());
    assert_eq!(mate.placement, shelf);
    let (doc, _) = session.landed_pair().expect("landed");
    assert!(
        common::solve(&session, doc, tol)
            .fault(mate.placement)
            .is_none(),
        "the nested member solves: {:?}",
        common::solve(&session, doc, tol).fault(mate.placement)
    );
    assert_faces_rest(&session, &nested, &shelf_bottom, "a nested copy");
    common::assert_every_row_built(&session, "every row");
}

/// **A pick on a read of a family's member is a target, and the shelf
/// rests on it.** The read stands at the identity and renames nothing,
/// so the target's name is the family member's, read at the copy the
/// ray met.
#[test]
fn a_part_over_a_pattern_pick_is_a_target_and_seats() {
    let tol = Tol::witness();
    let bench = asm::bench("matepart", tol);
    let (mut session, [_post, shelf, inner, part, _outer, _loose, _]) =
        nested_session(&bench, "gui4-part-pick", tol);

    let picked = asm::pick_face(
        &session,
        &asm::down_at(
            asm::POST_B_AT[0] + NEST_STEP + asm::POST_SECTION / 2.0,
            asm::POST_B_AT[1] + asm::POST_SECTION / 2.0,
        ),
    );
    assert_eq!(
        picked.node,
        common::copy_of(session.committed_doc(), part),
        "the ray met the read's copy"
    );
    let shelf_bottom = asm::shelf_underside(&session);
    // The shelf's own pin comes off before the editor loads its bundle.
    asm::unpin(&mut session, shelf);
    let proposal = shelf_on(&session, &shelf_bottom, &picked);

    // Read at the read's copy, under the FAMILY's own name: the read
    // carries every name verbatim, so the target's head is the family's
    // placement the member was minted by.
    assert_eq!(
        proposal.mates[0].to[0].at, picked.node,
        "the copy the ray met"
    );
    let own = own_name(&proposal.mates[0].to[0]);
    assert_eq!(own.node, inner);
    assert!(
        member_at(own.path.first()) == Some(vec![1]),
        "the copy rides in the head: {own:?}"
    );

    // The shelf's world mate off, so the mate places the shelf against
    // the read's copy.
    let mate = common::commit_mate(&mut session, proposal.op());
    assert_eq!(mate.placement, shelf);
    let (doc, _) = session.landed_pair().expect("landed");
    assert!(
        common::solve(&session, doc, tol)
            .fault(mate.placement)
            .is_none(),
        "the read member solves: {:?}",
        common::solve(&session, doc, tol).fault(mate.placement)
    );
    assert_faces_rest(&session, &picked, &shelf_bottom, "a read member");
    common::assert_every_row_built(&session, "every row");
}

/// **The panel names a held pick's node by the landed label**, after a
/// rename that has not landed. The chrome speaks the landed document:
/// the panel says a held pick's node as it holds it. Both picks on one
/// instance are both its `on` pick, so the second replaces the first and
/// the new row is incomplete, its `to` seat empty: no part of the bundle,
/// and no refusal. Red if the panel says the rename before it lands.
#[test]
fn a_mate_row_names_the_picked_node_as_the_panel_does() {
    let tol = Tol::witness();
    let bench = asm::bench("mate-refusal", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, _) = asm::seat_picks(&session, &bench);
    let mut tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), post_top);
    let renamed = session.perform(SessionOp::SetLabel {
        node: bench.post_b,
        label: Some(pncad::document::Label::new("post").expect("a label")),
    });
    assert!(renamed.refusal.is_none(), "{:?}", renamed.refusal);
    // Not pumped: the rename has not landed, so the tool reads the pair
    // from before it.
    let (doc, _) = session.landed_pair().expect("landed");
    assert_eq!(
        doc.label(bench.post_b),
        None,
        "the premise: the landed pair predates it"
    );
    assert!(
        tool.incomplete(0),
        "one instance is no pair: {:?}",
        tool.rows()
    );
    let proposal = common::proposed(&session, &tool, asm::seat_choice())
        .expect("an incomplete row holds nothing back");
    assert!(proposal.mates.is_empty(), "the bundle leaves it out");
    let panel = viewer::nodes::said(&viewer::test_support::mate_line(
        &tool,
        0,
        viewer::frame::landed_speaker(session.landed_pair()),
    ));
    assert!(
        panel.contains("on: Instance's copy of ") && !panel.contains("post"),
        "the panel says the node by the landed label: {panel}"
    );
}

/// **A freshly mated copy moves only by the snap.** post_b stands in the
/// world by its values, turned 10° about the world's `z` and slid 2 cm
/// along `y`; the tool rests its top cap on the shelf's underside with no
/// value named. The gesture writes the orientation nearest where post_b
/// stands, the spin the least turn leaves and the slides at post_b's own
/// coordinates, so post_b keeps its turn and its `x` and `y`, and moves
/// along the mated direction alone, until the two faces rest.
///
/// *Breaks if* the gesture re-reads the values it keeps on the mate's
/// chart (the turn or a slide jumps), or writes the identity orientation
/// and a zero spin where the copy stands turned.
#[test]
fn a_freshly_mated_copy_moves_only_by_the_snap() {
    use pncad::document::{Coord, Dimension, Node, SlotId, TargetAxis};
    let tol = Tol::witness();
    let bench = asm::bench("placement-snap", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    let turn = 10.0_f64.to_radians();
    for (coord, value) in [
        (Coord::slide(TargetAxis::Y), (Dimension::Length, 0.02)),
        (Coord::Spin(Some(TargetAxis::Z)), (Dimension::Angle, turn)),
    ] {
        let constraint = match session.committed_doc().node(bench.post_b) {
            Some(Node::InstantiatePart { constraints, .. }) => constraints
                .iter()
                .find(|c| c.value().is_some_and(|v| v.coord == coord))
                .map(|c| c.id),
            _ => None,
        }
        .expect("post_b's pin writes the freedom");
        let slot = if coord.is_slide() {
            SlotId::ValueSlide { constraint }
        } else {
            SlotId::ValueSpin { constraint }
        };
        let outcome = session.perform(SessionOp::SetSlot {
            node: bench.post_b,
            slot,
            value: viewer::props::SlotValue::of(value.0, value.1).expect("a finite value"),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    }
    session.pump();
    let pose = |session: &DocSession| {
        let (doc, _) = session.landed_pair().expect("landed");
        common::solve(session, doc, tol)
            .placement(doc, bench.post_b)
            .expect("post_b has a pose")
    };
    let before = pose(&session);
    let mut tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), post_top.clone());
    tool.pick(session.doc(), shelf_bottom.clone());
    let proposal = common::proposed(
        &session,
        &tool,
        viewer::placement::PlacementChoice {
            kind: pncad::document::VarKind::Plane,
            flip: true,
            values: Vec::new(),
        },
    )
    .expect("the seat proposes");
    common::commit_mate(&mut session, proposal.op());
    let after = pose(&session);
    for (c, (got, was)) in after
        .linear()
        .to_cols_array()
        .iter()
        .zip(&before.linear().to_cols_array())
        .enumerate()
    {
        for r in 0..3 {
            assert!(
                (got[r] - was[r]).abs() < 1e-12,
                "post_b keeps its turn: column {c} {got:?} was {was:?}"
            );
        }
    }
    for i in 0..2 {
        assert!(
            (after.origin().to_array()[i] - before.origin().to_array()[i]).abs() < 1e-12,
            "post_b keeps its {} : {:?} was {:?}",
            ["x", "y"][i],
            after.origin().to_array(),
            before.origin().to_array()
        );
    }
    assert_faces_rest(&session, &post_top, &shelf_bottom, "the snapped seat");
}

/// **A face on a split's second half is mated on that half**: a block
/// split at mid-height — the split takes the unplaced block over, so its
/// upper half is drawn where the block stood — its lower half placed
/// 0.1 m along x and rested by its underside on the upper half's top.
/// The mate's `on` side reads the face on the split's LOWER output by
/// its port — read alone, the split is two bodies and the commit
/// refuses — and the half is drawn seated on the top.
#[test]
fn a_face_on_a_splits_lower_half_is_mated_on_that_half() {
    let tol = Tol::witness();
    let size = [0.04, 0.02, 0.01];
    let (session, block, split) = common::drawn::split_box(size, tol);
    let below = pncad::select::SplitHalf::Below;
    let at = common::drawn::translated([0.1, 0.0, 0.0]);
    let (mut session, half) = common::drawn::half_placed(&session, split, below, &at, tol);
    assert!(
        !viewer::world::is_drawn(session.committed_doc(), &session.run_standing(), block),
        "the split took the block over"
    );
    let underside = asm::pick_face(&session, &common::up_at(0.1, 0.0));
    let top = asm::pick_face(&session, &common::down_at(0.0, 0.0));
    assert_eq!(underside.node, half, "the ray met the lower half's copy");
    assert_eq!(
        top.node, split,
        "and the upper half's top, drawn by the split"
    );
    // The upper half is drawn in the block's own space, so the copy's
    // "into" row is set to it with the rest.
    let mut mate = viewer::placement::PlacementEditor::new();
    // The opening pick only chooses the placement.
    mate.pick(session.doc(), underside.clone());
    mate.pick(session.doc(), underside);
    mate.pick(session.doc(), top);
    common::into_to_space(&session, &mut mate);
    let proposal = {
        common::proposed(
            &session,
            &mate,
            viewer::placement::PlacementChoice {
                kind: pncad::document::VarKind::Plane,
                flip: true,
                values: Vec::new(),
            },
        )
        .expect("a rest proposes")
    };
    common::commit_mate(&mut session, proposal.op());
    let (x, y, z) = (size[0] / 2.0, size[1] / 2.0, size[2]);
    common::drawn::assert_drawn(
        &mut session,
        half,
        [0.1 - x, -y, z],
        [0.1 + x, y, 1.5 * z],
        size.iter().product::<f64>() / 2.0,
        "the lower half, seated on the block's top",
    );
}

/// **The snap moves a turned copy only by the snap**, wherever it is
/// turned: post_b turned about `z` and tilted about `x` by nine pairs,
/// some needing a turn of their own onto the shelf and an orientation
/// other than the identity, and one inside the snap's least-turn band,
/// then rested by its top cap on the shelf's underside with no value
/// named. It keeps everything the mate leaves.
///
/// *Breaks if* the gesture writes an orientation or spin the chart reads
/// back as another turn, or slides it reads along other axes.
#[test]
fn the_snap_moves_a_turned_copy_only_by_the_snap() {
    use pncad::document::{Coord, Dimension, Node, SlotId, TargetAxis};
    let tol = Tol::witness();
    let mut bad = Vec::new();
    // The snap's least turn refuses within this chord of its pole (the
    // session box's lever against the run's rounding reach): inside it the
    // snap turns by the half turn and then the least turn from `−from`.
    let edge = pncad::geom_core::test_support::least_turn_band_edge(
        tol,
        pncad::geom_core::tolerance::SESSION_BOX_EXTENT,
    );
    let in_band = 180.0 - (edge / 2.0).min(0.5).to_degrees();
    for (zt, xt) in [
        (30.0, in_band),
        (100.0_f64, 0.0_f64),
        (10.0, 20.0),
        (100.0, 20.0),
        (190.0, -35.0),
        (45.0, 50.0),
        (-80.0, 10.0),
        (0.0, 170.0),
        (30.0, 120.0),
        (30.0, 180.0),
    ] {
        let bench = asm::bench(&format!("placement-snap-{zt}-{xt}"), tol);
        let mut session = asm::open_bench(&bench, tol);
        let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
        let mut ok = true;
        for (coord, value) in [
            (Coord::slide(TargetAxis::Y), (Dimension::Length, 0.02)),
            (
                Coord::Spin(Some(TargetAxis::Z)),
                (Dimension::Angle, zt.to_radians()),
            ),
            (
                Coord::Spin(Some(TargetAxis::X)),
                (Dimension::Angle, xt.to_radians()),
            ),
        ] {
            let constraint = match session.committed_doc().node(bench.post_b) {
                Some(Node::InstantiatePart { constraints, .. }) => constraints
                    .iter()
                    .find(|c| c.value().is_some_and(|v| v.coord == coord))
                    .map(|c| c.id),
                _ => None,
            };
            let Some(constraint) = constraint else {
                println!("no value {coord:?} on post_b");
                ok = false;
                continue;
            };
            let slot = if coord.is_slide() {
                SlotId::ValueSlide { constraint }
            } else {
                SlotId::ValueSpin { constraint }
            };
            let outcome = session.perform(SessionOp::SetSlot {
                node: bench.post_b,
                slot,
                value: viewer::props::SlotValue::of(value.0, value.1).expect("a finite value"),
            });
            assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        }
        if !ok {
            bad.push(format!("{zt},{xt}: chain not present"));
            continue;
        }
        session.pump();
        let pose = |session: &DocSession| {
            let (doc, _) = session.landed_pair().expect("landed");
            common::solve(session, doc, tol)
                .placement(doc, bench.post_b)
                .expect("post_b has a pose")
        };
        let before = pose(&session);
        let mut tool = PlacementEditor::new();
        // The opening pick only chooses the placement.
        tool.pick(session.doc(), post_top.clone());
        tool.pick(session.doc(), post_top.clone());
        tool.pick(session.doc(), shelf_bottom.clone());
        let proposal = common::proposed(
            &session,
            &tool,
            viewer::placement::PlacementChoice {
                kind: pncad::document::VarKind::Plane,
                flip: true,
                values: Vec::new(),
            },
        )
        .expect("the seat proposes");
        common::commit_mate(&mut session, proposal.op());
        let after = pose(&session);
        // Expected: least turn of R0·z onto +z, composed after R0.
        let r0 = before.linear().to_cols_array();
        let f = r0[2];
        let (c, k) = (f[2], [f[1], -f[0], 0.0]); // f × z
        let s = |e: [f64; 3]| -> [f64; 3] {
            let kxe = [
                k[1] * e[2] - k[2] * e[1],
                k[2] * e[0] - k[0] * e[2],
                k[0] * e[1] - k[1] * e[0],
            ];
            let kd = k[0] * e[0] + k[1] * e[1] + k[2] * e[2];
            [0, 1, 2].map(|i| e[i] * c + kxe[i] + k[i] * kd / (1.0 + c))
        };
        let want: Vec<[f64; 3]> = r0.iter().map(|&col| s(col)).collect();
        let dcol = after
            .linear()
            .to_cols_array()
            .iter()
            .zip(&want)
            .flat_map(|(got, want)| got.iter().zip(want).map(|(g, w)| (g - w).abs()))
            .fold(0.0_f64, f64::max);
        let h = asm::POST_HEIGHT;
        let p = |fr: &pncad::geom_core::RigidMotion<f64>| -> [f64; 3] {
            [0, 1, 2].map(|i| fr.origin().to_array()[i] + fr.linear().to_cols_array()[2][i] * h)
        };
        let (pb, pa) = (p(&before), p(&after));
        let dxy = (pa[0] - pb[0]).abs().max((pa[1] - pb[1]).abs());
        let orient = match session.committed_doc().node(bench.post_b) {
            Some(Node::InstantiatePart { constraints, .. }) => constraints
                .iter()
                .find_map(|c| c.mate().map(|m| m.orient())),
            _ => None,
        };
        println!("snap z={zt} x={xt}: orient {orient:?} turn err {dcol:e} point xy err {dxy:e}");
        // At the antipode (x = 180°) the expected least turn has no
        // formula, and inside the snap's band it is not the turn the snap
        // writes; only the rest and the point are checked there.
        if (dcol > 1e-9 && (2.0 * (1.0 + c)).max(0.0).sqrt() > edge) || dxy > 1e-9 {
            bad.push(format!("{zt},{xt}: turn err {dcol:e}, point err {dxy:e}"));
        }
        assert_faces_rest(&session, &post_top, &shelf_bottom, "r1 snapped seat");
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **A pattern's member opens the pattern's placement from every door,
/// and the panel names it as the pattern**: a pick on member 1 in the
/// picture, the family picked in the graph, and the Properties'
/// `edit placement` each open the family's placement, and each says
/// "editing the copies of …: 2 members, its values read …".
#[test]
fn a_pattern_member_opens_the_patterns_placement_from_every_door() {
    let tol = Tol::witness();
    let bench = asm::bench("placepattern", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (pattern, _) = patterned_post(&mut session, &bench);
    let member = copy_pick(&session, 1);
    let doc = session.committed_doc();
    let doors = [
        (
            "a pick on a member",
            common::view_picked(doc, member).unwrap_or_else(|event| panic!("{event}")),
        ),
        (
            "a graph pick on the family",
            common::graph_picked(doc, pattern).unwrap_or_else(|event| panic!("{event}")),
        ),
        (
            "edit placement",
            PlacementEditor::edit(doc, pattern).expect("the family is a placement"),
        ),
    ];
    let prompts: Vec<String> = doors
        .iter()
        .map(|(door, tool)| {
            assert_eq!(
                tool.door().map(|door| door.placement),
                Some(pattern),
                "{door} opens the pattern's placement"
            );
            assert!(
                tool.rows().iter().all(|row| row.loaded().is_some()) && tool.active().is_none(),
                "{door} seats nothing and focuses no row: {:?}",
                tool.rows()
            );
            tool.prompt(doc)
        })
        .collect();
    assert!(
        prompts[0].starts_with("editing the pattern of ")
            && prompts[0].contains(": 2 members, its values read "),
        "the panel names it as the pattern: {}",
        prompts[0]
    );
    assert!(
        prompts.iter().all(|prompt| *prompt == prompts[0]),
        "every door says it alike: {prompts:?}"
    );
}

/// **A graph pick opens the copy's placement, as a pick in the picture
/// does, and seats nothing**: the Place tool fed a graph pick on post_b
/// is the editor on its bundle as written, no row focused.
#[test]
fn a_tree_pick_opens_the_copys_placement_and_seats_nothing() {
    let tol = Tol::witness();
    let bench = asm::bench("placetree", tol);
    let session = asm::open_bench(&bench, tol);
    let doc = session.committed_doc();
    let mut tools = viewer::tools::Tools::new();
    tools.open(viewer::tools::ToolKind::Place);
    let notices = tools.feed(
        doc,
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(viewer::session::Selection::Node(
            bench.post_b,
        ))],
    );
    assert!(notices.is_empty(), "{notices:?}");
    let loaded = PlacementEditor::edit(doc, bench.post_b).expect("a placement");
    assert_eq!(
        tools.placement(),
        Some(&loaded),
        "the graph pick opens post_b's placement, its bundle as written"
    );
    assert_eq!(loaded.active(), None, "no row is focused on load");
}

/// **post_b seated under the shelf's middle**, its bundle one mate and
/// the values it leaves, landed: a placement with a loaded mate.
fn seat_post_b(session: &mut DocSession, bench: &asm::Bench) {
    asm::unpin(session, bench.post_b);
    common::commit_mate_in_one_change(
        session,
        asm::seat_op(bench, bench.post_b, asm::middle_seat_values()),
    );
    session.pump();
}

/// **The opening pick seats nothing, and a loaded mate is re-seated
/// only once its row is focused**: a pick on post_b's copy opens its
/// bundle as written; the next pick on the copy starts a new row rather
/// than re-seating the loaded mate; with the loaded mate's row clicked,
/// a pick re-seats it.
#[test]
fn the_opening_pick_seats_nothing_and_a_loaded_mate_is_re_seated_once_focused() {
    let tol = Tol::witness();
    let bench = asm::bench("placeopen", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    seat_post_b(&mut session, &bench);
    let doc = session.committed_doc();
    let loaded = PlacementEditor::edit(doc, bench.post_b).expect("a placement");
    let n = loaded.rows().len();
    assert!(n >= 1, "post_b's bundle holds a mate: {:?}", loaded.rows());

    let mut tool =
        common::view_picked(doc, post_top.clone()).unwrap_or_else(|event| panic!("{event}"));
    assert_eq!(
        (tool.rows(), tool.active()),
        (loaded.rows(), None),
        "the opening pick only chooses the placement"
    );
    assert!(tool.pick(doc, post_top.clone()).is_none());
    assert_eq!(
        tool.rows().len(),
        n + 1,
        "a pick with no row focused starts one"
    );
    assert_eq!(tool.active(), Some(n));
    assert_eq!(
        &tool.rows()[..n],
        loaded.rows(),
        "the loaded mates are untouched"
    );

    tool.focus(0);
    assert!(tool.pick(doc, shelf_bottom.clone()).is_none());
    assert_eq!(tool.rows().len(), n + 1, "a focused row takes the pick");
    assert_eq!(
        tool.rows()[0]
            .side(MateSide::To)
            .pick(MateSeat::One)
            .and_then(|pick| pick.pick().face()),
        Some(&shelf_bottom),
        "the loaded mate is re-seated once focused"
    );
}

/// **A new row with a seat still empty is incomplete and left out of
/// the bundle, so a typed value commits at once**: on post_b's bundle of
/// values alone, a new row holding only its `on` pick is marked
/// incomplete and the bundle writes no mate; a value typed beside it is
/// one `SetBundle` that lands, and the row stays in the draft, focused,
/// still incomplete.
#[test]
#[allow(clippy::result_large_err)]
fn a_new_row_with_an_empty_seat_is_left_out_and_a_typed_value_commits_at_once() {
    let tol = Tol::witness();
    let bench = asm::bench("placeincomplete", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, _) = asm::seat_picks(&session, &bench);
    asm::unpin(&mut session, bench.post_b);
    session.pump();
    let doc = session.committed_doc();
    let mut tool =
        common::view_picked(doc, post_top.clone()).unwrap_or_else(|event| panic!("{event}"));
    assert!(tool.rows().is_empty(), "the bundle holds values alone");
    assert!(tool.pick(doc, post_top.clone()).is_none());
    assert!(
        tool.incomplete(0),
        "its to seat is empty: {:?}",
        tool.rows()
    );

    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, tol)
        .expect("an incomplete row holds nothing back");
    assert!(proposal.mates.is_empty(), "the bundle leaves the row out");
    let coord = proposal.values[0].coord.clone();
    tool.type_value(coord.clone(), len(0.01));
    let op = tool
        .offer(doc, ev, tol, |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("the typed value commits: {:?}", tool.pending()));
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let dropped = tool.landed(session.committed_doc());
    assert!(
        dropped.is_empty(),
        "the landing made every change: {dropped:?}"
    );
    assert_eq!(tool.rows().len(), 1, "the incomplete row is kept");
    assert!(tool.incomplete(0) && tool.active() == Some(0));
    assert_eq!(
        tool.rows()[0]
            .side(MateSide::On)
            .pick(MateSeat::One)
            .and_then(|pick| pick.pick().face()),
        Some(&post_top),
        "with its pick"
    );
    let (doc, ev) = session.landed_pair().expect("landed");
    let written = tool
        .proposal(doc, ev, tol)
        .expect("the landed draft proposes")
        .values
        .into_iter()
        .find(|row| row.coord == coord)
        .expect("the typed freedom");
    assert!(
        matches!(written.from, ValueFrom::Loaded(_)),
        "the typed value landed in the bundle: {written:?}"
    );
}

/// **A loaded mate whose seat is emptied still holds the draft**: it is
/// a mate of the bundle, so it is never incomplete, and leaving it out
/// would delete it. Re-kinding post_b's loaded mate empties its sides as
/// written; the bundle refuses `SeatEmpty` rather than dropping it.
#[test]
fn a_loaded_mate_with_an_empty_seat_holds_the_draft() {
    let tol = Tol::witness();
    let bench = asm::bench("placeloaded", tol);
    let mut session = asm::open_bench(&bench, tol);
    seat_post_b(&mut session, &bench);
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::edit(doc, bench.post_b).expect("a placement");
    let kind = tool
        .rows()
        .first()
        .expect("post_b's bundle holds a mate")
        .kind();
    let other = if kind == pncad::document::VarKind::Plane {
        pncad::document::VarKind::Axis
    } else {
        pncad::document::VarKind::Plane
    };
    tool.choose_kind(0, other, session.landed_pair());
    assert!(
        tool.rows()[0].loaded().is_some() && !tool.incomplete(0),
        "a loaded row is never incomplete: {:?}",
        tool.rows()[0]
    );
    let (doc, ev) = session.landed_pair().expect("landed");
    let refused = tool.proposal(doc, ev, tol);
    let Err(PlacementError::KindDoesNotRead { row, side, .. }) = refused else {
        panic!("its empty seat holds the draft: {refused:?}")
    };
    let seat = viewer::placement::MateSeat::One;
    // Said as every seated tool says a pick still to make.
    let role = match seat.name() {
        Some(word) => format!("{} {word}", side.name()),
        None => side.name().to_owned(),
    };
    assert_eq!(
        PlacementError::SeatEmpty { row, side, seat }.to_string(),
        format!("no mate 1 {role} picked yet")
    );
    // While the picture is behind, the draft waits and writes no bundle
    // yet: the panel's `WaitsUnwritten` line.
    assert!(
        matches!(
            tool.draft_standing(
                true,
                |tool| session
                    .placement_proposal(tool)
                    .map(|landed| landed.proposed),
                |op| session.bundle_judgement(op),
            ),
            viewer::placement::HeldDraft::WaitsUnwritten
        ),
        "a loaded mate that lost its seat writes no bundle while it waits"
    );
}

/// **With nothing open the editor says what to pick**, in the seated
/// tools' words: `NoDoor`.
#[test]
fn with_nothing_open_the_editor_says_no_body_or_copy_is_picked_yet() {
    let tol = Tol::witness();
    let bench = asm::bench("placenodoor", tol);
    let session = asm::open_bench(&bench, tol);
    let (doc, ev) = session.landed_pair().expect("landed");
    let refused = PlacementEditor::new()
        .proposal(doc, ev, tol)
        .expect_err("nothing is open");
    assert!(matches!(refused, PlacementError::NoDoor), "{refused:?}");
    assert_eq!(refused.to_string(), "no body or copy picked yet");
}

/// **A landing keeps every row's number and focuses no row it wrote**:
/// post_b's draft holds an incomplete row 1 (its `on` alone) and a
/// whole row 2; the bundle writes row 2 alone. Landed, row 1 is still
/// row 1 and row 2 the loaded mate it wrote, not focused; a kind chosen
/// for row 1 while the change landed is made at row 1.
#[test]
#[allow(clippy::result_large_err)]
fn a_landing_focuses_no_row_it_wrote_and_keeps_every_rows_number() {
    let tol = Tol::witness();
    let bench = asm::bench("placelanded", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    asm::unpin(&mut session, bench.post_b);
    session.pump();
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::new();
    for pick in [&post_top, &post_top] {
        assert!(tool.pick(doc, pick.clone()).is_none());
    }
    tool.add_mate(pncad::document::VarKind::Plane);
    for pick in [&post_top, &shelf_bottom] {
        assert!(tool.pick(doc, pick.clone()).is_none());
    }
    assert!(tool.incomplete(0) && !tool.incomplete(1) && tool.active() == Some(1));
    let mut tool = tool.chosen(asm::seat_choice()).expect("a seat choice");
    // post_b stands in a space of its own: into the shelf's, in the same
    // change as the mate.
    common::into_to_space(&session, &mut tool);
    let (doc, ev) = session.landed_pair().expect("landed");
    let op = tool
        .offer(doc, ev, tol, |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("the mate commits: {:?}", tool.pending()));
    tool.choose_kind(0, pncad::document::VarKind::Axis, Some((doc, ev)));
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let dropped = tool.landed(session.committed_doc());
    assert!(
        dropped.is_empty(),
        "the landing made every change: {dropped:?}"
    );
    assert_eq!(tool.rows().len(), 2, "{:?}", tool.rows());
    assert!(
        tool.incomplete(0) && tool.rows()[0].loaded().is_none(),
        "row 1 is still the incomplete row: {:?}",
        tool.rows()[0]
    );
    assert_eq!(
        tool.rows()[0].kind(),
        pncad::document::VarKind::Axis,
        "the kind chosen while it landed is made at row 1"
    );
    assert!(
        tool.rows()[1].loaded().is_some(),
        "row 2 is the loaded mate it wrote"
    );
    assert_eq!(
        tool.active(),
        None,
        "a row the landing wrote is not focused"
    );
}

/// **A cold mate in three picks, landed, then a fourth pick** starts a
/// second row: mate 1 is untouched, never re-seated.
#[test]
#[allow(clippy::result_large_err)]
fn a_fourth_pick_after_a_landed_mate_starts_a_second_row() {
    let tol = Tol::witness();
    let bench = asm::bench("placefourth", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    asm::unpin(&mut session, bench.post_b);
    session.pump();
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::new();
    for pick in [&post_top, &post_top, &shelf_bottom] {
        assert!(tool.pick(doc, pick.clone()).is_none());
    }
    let mut tool = tool.chosen(asm::seat_choice()).expect("a seat choice");
    // post_b stands in a space of its own: into the shelf's, in the same
    // change as the mate.
    common::into_to_space(&session, &mut tool);
    let (doc, ev) = session.landed_pair().expect("landed");
    let op = tool
        .offer(doc, ev, tol, |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("the mate commits: {:?}", tool.pending()));
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let dropped = tool.landed(session.committed_doc());
    assert!(
        dropped.is_empty(),
        "the landing made every change: {dropped:?}"
    );
    assert_eq!(tool.rows().len(), 1);
    assert!(
        tool.rows()[0].loaded().is_some() && tool.active().is_none(),
        "the landed mate is loaded and not focused: {:?}",
        tool.active()
    );
    let mate_one = tool.rows()[0].clone();
    assert!(
        tool.pick(session.committed_doc(), post_top.clone())
            .is_none()
    );
    assert_eq!(tool.rows().len(), 2, "the fourth pick started a row");
    assert_eq!(tool.rows()[0], mate_one, "mate 1 is unchanged");
    assert!(tool.incomplete(1) && tool.active() == Some(1));
}

/// **A landed mate stands through the frame's reconcile, says its
/// faces, and strikes as itself**: a cold mate landed, then the
/// reconcile the app runs every frame, leaves mate 1 the loaded row as
/// written, its line naming the face each side reads and the draft
/// equal to the bundle; with a second row begun, striking mate 1 takes
/// mate 1 out and keeps the begun row.
///
/// Red if reconcile empties a side as written (the panel then reads
/// `none picked` and the draft holds `no mate 1 on picked yet`), or if
/// the strike lands on the other row.
#[test]
#[allow(clippy::result_large_err)]
fn a_landed_mate_stands_through_reconcile_and_strikes_as_itself() {
    let tol = Tol::witness();
    let bench = asm::bench("placestands", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    asm::unpin(&mut session, bench.post_b);
    session.pump();
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::new();
    for pick in [&post_top, &post_top, &shelf_bottom] {
        assert!(tool.pick(doc, pick.clone()).is_none());
    }
    let mut tool = tool.chosen(asm::seat_choice()).expect("a seat choice");
    common::into_to_space(&session, &mut tool);
    let picked = viewer::test_support::mate_line(
        &tool,
        0,
        pncad::document::Speaker::of(session.committed_doc()),
    );
    let land = |session: &mut DocSession, tool: &mut PlacementEditor, what: &str| {
        let (doc, ev) = session.landed_pair().expect("landed");
        let op = tool
            .offer(doc, ev, tol, |op| session.bundle_door(op))
            .unwrap_or_else(|| panic!("{what} commits: {:?}", tool.pending()));
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{what}: {:?}", outcome.refusal);
        session.pump();
        let dropped = tool.landed(session.committed_doc());
        assert!(
            dropped.is_empty(),
            "{what}: the landing made every change: {dropped:?}"
        );
        let events = tool.reconcile(
            session.committed_doc(),
            session.name_run().expect("a landed run"),
        );
        assert!(
            events.is_empty(),
            "{what}: reconcile lost nothing: {events:?}"
        );
    };
    land(&mut session, &mut tool, "the first mate");
    let doc = session.committed_doc();
    let loaded = PlacementEditor::edit(doc, bench.post_b).expect("a placement");
    assert_eq!(
        tool.rows(),
        loaded.rows(),
        "mate 1 reconciled is the bundle's"
    );
    for side in [MateSide::On, MateSide::To] {
        assert!(
            tool.rows()[0].side(side).is_written(),
            "mate 1's {side:?} is as written after reconcile: {:?}",
            tool.rows()[0]
        );
    }
    assert!(
        tool.closing_loses().is_none() && tool.pending().is_none(),
        "the landed draft is the bundle: {:?}",
        tool.pending()
    );
    let said = |tool: &PlacementEditor, row: usize| {
        viewer::test_support::mate_line(
            tool,
            row,
            pncad::document::Speaker::of(session.committed_doc()),
        )
    };
    let line = said(&tool, 0);
    assert_eq!(line, picked, "mate 1 says the faces its picks were");
    let text = viewer::nodes::said(&line);
    assert!(
        text.starts_with("on: ") && text.contains("; to: ") && !text.contains("as written"),
        "mate 1 says each side's face: {text}"
    );

    // A second row begun (one pick), then mate 1 struck: the strike
    // takes mate 1 out of the bundle and keeps the second row as it was.
    let doc = session.committed_doc();
    assert!(tool.pick(doc, post_top.clone()).is_none());
    assert!(tool.incomplete(1) && tool.active() == Some(1));
    let begun = tool.rows()[1].clone();
    tool.strike(0, true);
    land(&mut session, &mut tool, "the strike");
    assert_eq!(
        tool.rows(),
        [begun],
        "mate 1 is gone and the begun row kept"
    );
    let doc = session.committed_doc();
    let bundle = PlacementEditor::edit(doc, bench.post_b).expect("a placement");
    assert!(
        bundle.rows().is_empty(),
        "the bundle holds no mate: {:?}",
        bundle.rows()
    );
}

/// **A turn with no row focused is refused, not dropped**: the choice
/// would set the next row's kind and turn nothing.
#[test]
fn a_turn_chosen_with_no_row_focused_is_refused() {
    let tol = Tol::witness();
    let bench = asm::bench("placeturn", tol);
    let session = asm::open_bench(&bench, tol);
    let tool = PlacementEditor::edit(session.committed_doc(), bench.post_b).expect("a placement");
    assert!(tool.active().is_none());
    assert!(matches!(
        tool.clone().chosen(asm::seat_choice()),
        Err(PlacementError::NoRowToTurn)
    ));
    let mut unturned = asm::seat_choice();
    unturned.flip = false;
    assert!(tool.chosen(unturned).is_ok(), "no turn, nothing dropped");
}

/// **A graph pick with a placement open on no datum says why** it seats
/// nothing.
#[test]
fn a_tree_pick_on_no_datum_with_a_placement_open_says_why() {
    let tol = Tol::witness();
    let bench = asm::bench("placetreepick", tol);
    let session = asm::open_bench(&bench, tol);
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::edit(doc, bench.post_b).expect("a placement");
    let said = tool.pick_node(doc, bench.shelf_i);
    assert!(
        matches!(&said, Some(PlacementEvent::NotADatum { node }) if node.id() == bench.shelf_i),
        "{said:?}"
    );
    assert!(said.is_some_and(|event| event.to_string().contains("is no datum")));
}

/// **A change made while a strike lands is made at its renumbered row**:
/// post_b's bundle holds one mate (row 1) and the draft a new incomplete
/// row 2. Mate 1 is struck and offered; while that lands row 2 is
/// re-kinded and mate 1 un-struck. Landed, mate 1 is gone and row 2 is
/// row 1, re-kinded — the change followed its row rather than its old
/// number — and the un-strike of the dropped mate is said.
#[test]
#[allow(clippy::result_large_err)]
fn a_change_made_while_a_strike_lands_follows_its_row() {
    let tol = Tol::witness();
    let bench = asm::bench("placestrike", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, _) = asm::seat_picks(&session, &bench);
    seat_post_b(&mut session, &bench);
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::edit(doc, bench.post_b).expect("a placement");
    assert_eq!(tool.rows().len(), 1, "post_b's bundle holds one mate");
    assert!(tool.pick(doc, post_top.clone()).is_none());
    assert!(tool.incomplete(1), "the pick started an incomplete row 2");
    let kind = tool.rows()[1].kind();
    let other = if kind == pncad::document::VarKind::Axis {
        pncad::document::VarKind::Plane
    } else {
        pncad::document::VarKind::Axis
    };

    tool.strike(0, true);
    let (doc, ev) = session.landed_pair().expect("landed");
    let op = tool
        .offer(doc, ev, tol, |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("the strike commits: {:?}", tool.pending()));
    tool.choose_kind(1, other, Some((doc, ev)));
    tool.strike(0, false);
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let dropped = tool.landed(session.committed_doc());
    assert_eq!(tool.rows().len(), 1, "mate 1 is gone: {:?}", tool.rows());
    assert!(tool.incomplete(0), "row 2 is row 1 now");
    assert_eq!(
        tool.rows()[0].kind(),
        other,
        "the kind chosen while it landed is on the old row 2"
    );
    assert!(
        matches!(
            &dropped[..],
            [PlacementEvent::ChangeDropped {
                row: viewer::placement::RowAt { row: 0, .. }
            }]
        ),
        "the un-strike of the dropped mate is said: {dropped:?}"
    );
}

/// **A row clicked while a change lands stays focused once it lands**,
/// so the panel's selected row and the next pick agree: the mate being
/// written is clicked while it lands, and landed it is still focused.
#[test]
#[allow(clippy::result_large_err)]
fn a_row_focused_while_a_change_lands_stays_focused() {
    let tol = Tol::witness();
    let bench = asm::bench("placefocusland", tol);
    let mut session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    asm::unpin(&mut session, bench.post_b);
    session.pump();
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::new();
    for pick in [&post_top, &post_top, &shelf_bottom] {
        assert!(tool.pick(doc, pick.clone()).is_none());
    }
    let mut tool = tool.chosen(asm::seat_choice()).expect("a seat choice");
    common::into_to_space(&session, &mut tool);
    let (doc, ev) = session.landed_pair().expect("landed");
    let op = tool
        .offer(doc, ev, tol, |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("the mate commits: {:?}", tool.pending()));
    tool.focus(0);
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let dropped = tool.landed(session.committed_doc());
    assert!(dropped.is_empty(), "{dropped:?}");
    assert!(tool.rows()[0].loaded().is_some(), "mate 1 landed");
    assert_eq!(
        tool.active(),
        Some(0),
        "the click made while it landed holds"
    );
}
