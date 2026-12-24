//! **A re-point re-seats what read the copies it re-points**: a small
//! block's copy rested on a face of a block's drawn copy, then the
//! block, picked as itself, filleted, mirrored, combined with a boss
//! drawn on its top, or unioned —
//! each makes a new body and offers to re-point the block's placements
//! onto it (Ev, PR 6353), and the offer is accepted
//! (`SessionOp::RepointPlacements`). The re-point carries the face
//! under the result's own name, so the mate is re-seated on that name in
//! the same action and the small block stays where it stood; a face the
//! result consumes leaves its mate stale; one undo restores the
//! document. A gesture picked on the copy reads the copy, and re-points
//! nothing.
//!
//! The block's copy stands off the identity, and every position is
//! read off the drawn copies.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use common::drawn;
use common::{along_x, displayed_face_at, len, plate_index};
use pncad::document::{Doc, DocEdit, Node, Operand, ProfileProgram, RecipeNodeId};
use pncad::geom_core::Tol;
use pncad::prelude::{RoleSeg, StableName};
use viewer::nodes::RowStatus;
use viewer::session::{DocSession, FaceSelection, Selection, SessionOp};
use viewer::tools::{ToolKind, Tools};

/// The block: 40 × 20 × 10 mm, centred on its sketch origin and
/// extruded up.
const BLOCK: [f64; 3] = [0.04, 0.02, 0.01];
/// The small block rested on it: 20 × 10 × 6 mm.
const SMALL: [f64; 3] = [0.02, 0.01, 0.006];
/// Where the block's drawn copy stands: off the identity on every axis.
const AT: [f64; 3] = [0.05, 0.03, 0.02];
/// How far along x of the block the small block's copy stands.
const BESIDE: f64 = 0.1;

/// The block, its drawn copy at [`AT`], the small block's copy, and a
/// landed session in which the small block's underside is rested on
/// `face` of the block's copy by the placement editor's flow.
fn seated(face: impl FnOnce(&DocSession) -> FaceSelection) -> Seated {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("takeover", tol), tol);
    let block = common::xy_box_in(&mut session, BLOCK);
    let small = common::xy_box_in(&mut session, SMALL);
    // A new body lands unplaced: each block's world copy is placed by
    // hand, as a person would.
    let doc = session.committed_doc().clone();
    let (doc, copy) = common::world_copy(&doc, block, tol);
    let (doc, small_copy) = common::world_copy(&doc, small, tol);
    let doc = drawn::pinned(doc, copy, &drawn::translated(AT));
    let doc = drawn::pinned(
        doc,
        small_copy,
        &drawn::translated([AT[0] + BESIDE, AT[1], 0.0]),
    );
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let index = plate_index(&session);
    let underside = displayed_face_at(&session, &index, &common::up_at(AT[0] + BESIDE, AT[1]));
    assert_eq!(underside.node, small_copy, "the small block's underside");
    let to = face(&session);
    assert_eq!(to.node, copy, "a face of the block's drawn copy");
    drawn::rest_on(&mut session, underside, to);
    Seated {
        session,
        block,
        copy,
        small_copy,
    }
}

struct Seated {
    session: DocSession,
    block: RecipeNodeId,
    copy: RecipeNodeId,
    small_copy: RecipeNodeId,
}

/// The block copy's top, picked from above.
fn top(session: &DocSession) -> FaceSelection {
    let index = plate_index(session);
    displayed_face_at(session, &index, &common::down_at(AT[0], AT[1]))
}

/// The block copy's `−x` wall, picked by a level ray travelling `+x`.
fn minus_x_wall(session: &DocSession) -> FaceSelection {
    let index = plate_index(session);
    displayed_face_at(
        session,
        &index,
        &along_x(1.0, AT[1], AT[2] + BLOCK[2] / 2.0),
    )
}

/// One vertical edge of `block`, by its name in the landed run.
fn a_lateral_edge(session: &DocSession, block: RecipeNodeId) -> StableName {
    let eval = session.evaluation().expect("landed");
    pncad::select::all_edges(eval, block)
        .into_iter()
        .find(|name| matches!(name.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        .expect("a box has vertical edges")
}

/// The mirror tool's committed op across `plane`.
fn mirror_across(session: &DocSession, plane: &FaceSelection) -> SessionOp {
    let mut tools = Tools::new();
    tools.open(ToolKind::Mirror);
    let picked = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Face(plane.clone()))],
    );
    assert!(picked.is_empty(), "the pick is taken");
    tools
        .mirror()
        .expect("open")
        .op()
        .expect("a body and a plane are held")
}

/// A 4 mm square, in a corner of the face clear of nothing in
/// particular.
fn square() -> pncad::trace::Chain {
    viewer::test_support::rectangle_chain([0.01, 0.0], 0.004, 0.004)
}

/// [`square`] drawn on `face`.
fn draw_on(face: FaceSelection) -> SessionOp {
    SessionOp::DrawOnFace {
        face,
        traced: Vec::new(),
        chains: vec![square()],
    }
}

/// [`square`] drawn on `face` and extruded 3 mm off it
/// ([`common::drawn_boss`]): the boss a combine fuses onto
/// the face's body. Answers the extrude.
fn boss_on(session: &mut DocSession, face: FaceSelection) -> RecipeNodeId {
    common::drawn_boss(session, face, square(), 0.003).1
}

/// The ops on the block picked as itself this suite re-points by, each
/// named; `boss` is [`boss_on`] the block's top.
fn takeovers(
    session: &DocSession,
    block: RecipeNodeId,
    boss: RecipeNodeId,
) -> Vec<(&'static str, SessionOp)> {
    vec![
        (
            "fillet",
            SessionOp::AddFillet {
                target: block,
                radius: len(0.002),
                selection: vec![a_lateral_edge(session, block)],
            },
        ),
        (
            "mirror",
            mirror_across(session, &on_the_body(minus_x_wall(session), block)),
        ),
        (
            "boss combined onto the top",
            SessionOp::AddBoolean {
                spec: viewer::session::BooleanSpec::Union(vec![block.into(), boss.into()]),
                relates: Vec::new(),
            },
        ),
        (
            "union",
            SessionOp::AddBoolean {
                spec: viewer::session::BooleanSpec::Union(vec![block.into(), block.into()]),
                relates: Vec::new(),
            },
        ),
        ("split", split_at_half_height(session, block)),
        (
            "shell opening the -x wall",
            SessionOp::AddShell {
                target: block,
                thickness: len(0.001),
                open: vec![on_the_body(minus_x_wall(session), block).name],
            },
        ),
    ]
}

/// The split tool's committed op on `block`, by the level plane at half
/// its height: the top and the underside are left intact, every wall
/// is cut.
fn split_at_half_height(session: &DocSession, block: RecipeNodeId) -> SessionOp {
    SessionOp::AddSplit {
        target: block.into(),
        plane: common::cut_across(session, block, BLOCK[2] / 2.0),
    }
}

/// The rebinds `edits` wrote.
fn rebinds(edits: &[DocEdit<ProfileProgram>]) -> Vec<&DocEdit<ProfileProgram>> {
    edits
        .iter()
        .filter(|edit| matches!(edit, DocEdit::Rebind { .. }))
        .collect()
}

/// **`op` on the block picked as itself, and the re-point it offers
/// accepted** (Ev, PR 6353): the gesture makes a new body and writes no
/// placement; the node it made, or the union it wrote, offers to
/// re-point the block's placements onto it
/// ([`viewer::world::repoint_offer`]), and that one explicit step is
/// taken. Answers the document the gesture left, and the re-point's
/// outcome.
fn taken_over(
    session: &mut DocSession,
    op: SessionOp,
) -> (Doc<ProfileProgram>, viewer::session::OpOutcome) {
    let made = session.perform(op);
    assert!(made.refusal.is_none(), "the gesture: {:?}", made.refusal);
    for edit in &made.committed {
        assert!(
            !matches!(
                edit,
                DocEdit::SetParam {
                    slot: pncad::document::SlotId::Operand(pncad::document::OperandSlot::Source),
                    ..
                }
            ),
            "the gesture writes no placement's source: {edit:?}"
        );
    }
    let doc = session.committed_doc();
    let (onto, offer) = made
        .minted
        .iter()
        .find_map(|&node| {
            Some((
                node,
                viewer::world::repoint_offer(
                    doc,
                    &session.run_standing(),
                    node,
                    pncad::geom_core::Tol::witness(),
                )?,
            ))
        })
        .expect("the gesture's result offers the re-point");
    let made = doc.clone();
    let outcome = session.perform(SessionOp::RepointPlacements {
        source: offer.rows[0].source,
        onto: onto.into(),
    });
    (made, outcome)
}

/// **`face` as a pick on `body` itself**, the face's name as the copy
/// carries it: the same face, picked where the View pane shows the body
/// again.
fn on_the_body(face: FaceSelection, body: RecipeNodeId) -> FaceSelection {
    FaceSelection { node: body, ..face }
}

/// **The small block rested on the block's top stays seated through a
/// fillet, a mirror, a boss combined onto the face, a union of the block
/// and a split, each re-pointed**: each re-point moves the block's drawn copy
/// to the result — for the split, `above ⊔ below` — and rebinds the
/// mate's face to the result's name for the top, so the small block is
/// drawn where it stood and every row is well. One undo restores the
/// document the gesture left. Goes red if the re-point stops writing the
/// rebind, or reads no successor through a split's half: the mate's face
/// then no longer resolves and the small block's placement fails.
#[test]
fn a_mate_on_the_taken_copys_face_stays_seated() {
    for at in 0..5 {
        stays_seated_through(at);
    }
}

/// **The same through a shell opening the block's `−x` wall**, the sixth
/// row of [`takeovers`], run on its own so each test stays under the
/// suite's time bar: the shell's outer top is the top's successor, so
/// the re-point rebinds the mate onto it and the small block stays put.
#[test]
fn a_mate_on_the_shelled_copys_face_stays_seated() {
    stays_seated_through(5);
}

/// **The same through a draft of the block's `−x` wall that keeps its size
/// at the top**, which keeps each face's name, so the re-point rebinds
/// nothing and the mate and the held top read what they read. Goes red if a
/// draft renames a face and the re-point leaves the mate behind.
#[test]
fn a_mate_on_the_drafted_copys_face_stays_seated() {
    let Seated {
        mut session,
        block,
        copy,
        small_copy,
    } = seated(top);
    let op = SessionOp::AddDraft {
        target: block,
        walls: vec![on_the_body(minus_x_wall(&session), block).name],
        neutral: viewer::session::ToolPlane::Face(on_the_body(top(&session), block)),
        pull: viewer::session::PullSense::AgainstTheNormal,
        angle: common::ang(0.05),
    };
    let held = top(&session);
    session.perform(SessionOp::Select(Selection::Face(held.clone())));
    let seated_at = drawn::extent(&mut session, small_copy);
    let tol = Tol::witness();
    let was = common::body_volume(&mut session, copy, tol);
    let (_, outcome) = taken_over(&mut session, op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert!(rebinds(&outcome.committed).is_empty(), "no name moved");
    assert_eq!(*session.selection(), Selection::Face(held));
    assert_eq!(drawn::extent(&mut session, small_copy), seated_at);
    let run = session.evaluation().expect("landed");
    for node in [copy, small_copy] {
        assert!(run.node_error(node).is_none(), "{:?}", run.node_error(node));
    }
    let now = common::body_volume(&mut session, copy, tol);
    assert!(now < was, "the copy is of the draft: {now} of {was}");
}

/// [`a_mate_on_the_taken_copys_face_stays_seated`]'s claim for the
/// `at`th row of [`takeovers`].
fn stays_seated_through(at: usize) {
    let Seated {
        mut session,
        block,
        copy,
        small_copy,
    } = seated(top);
    let face = on_the_body(top(&session), block);
    let boss = boss_on(&mut session, face);
    let (name, op) = takeovers(&session, block, boss).swap_remove(at);
    let held = top(&session);
    session.perform(SessionOp::Select(Selection::Face(held.clone())));
    let seated_at = drawn::extent(&mut session, small_copy);
    let made = session.perform(op);
    assert!(made.refusal.is_none(), "{name}: {:?}", made.refusal);
    session.pump();
    assert!(
        rebinds(&made.committed).is_empty(),
        "{name}: the gesture moves no copy, so rebinds nothing"
    );
    assert_eq!(
        drawn::extent(&mut session, small_copy),
        seated_at,
        "{name}: the small block stands where it stood"
    );
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{name}: {:?}", undone.refusal);
    session.pump();
    let (_, op) = takeovers(&session, block, boss).swap_remove(at);

    let (before, outcome) = taken_over(&mut session, op);
    assert!(outcome.refusal.is_none(), "{name}: {:?}", outcome.refusal);
    session.pump();
    assert_eq!(
        rebinds(&outcome.committed).len(),
        1,
        "{name}: one rebind, the mate's face: {:?}",
        outcome.committed
    );
    let Selection::Face(now) = session.selection().clone() else {
        panic!("{name}: a face is held")
    };
    assert_eq!(now.node, copy, "{name}: on the same drawn copy");
    assert_ne!(
        now.name, held.name,
        "{name}: the held top followed, at the commit"
    );
    assert_eq!(
        drawn::extent(&mut session, small_copy),
        seated_at,
        "{name}: the small block stands where it stood"
    );
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "{name}: {row:?}");
    }

    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{name}: {:?}", undone.refusal);
    session.pump();
    assert!(
        *session.committed_doc() == before,
        "{name}: one undo takes the re-point back"
    );
    assert_eq!(
        drawn::extent(&mut session, small_copy),
        seated_at,
        "{name}: and the small block stands where it stood"
    );
}

/// **A face the result consumes leaves its mate stale**: the small
/// block rested on the block's `−x` wall, then the block mirrored across
/// that wall and its placements re-pointed onto the symmetric part. The
/// part glues its halves there, so the wall is no face of the result:
/// no rebind is written, and the small block's placement fails in the
/// result's own words. Goes red if the re-point re-seats a name the
/// result holds no carrier for.
#[test]
fn a_face_the_result_consumes_stays_stale() {
    let Seated {
        mut session,
        block,
        small_copy,
        ..
    } = seated(minus_x_wall);
    let wall = minus_x_wall(&session);
    let op = mirror_across(&session, &on_the_body(wall.clone(), block));
    let (_, outcome) = taken_over(&mut session, op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert!(
        rebinds(&outcome.committed).is_empty(),
        "nothing carries the wall: {:?}",
        outcome.committed
    );
    let eval = session.evaluation().expect("landed");
    let failed = format!("{:?}", eval.node_error(small_copy));
    assert!(
        failed.contains("Vanished") && failed.contains(&format!("{:?}", wall.name)),
        "the small block's mate reads the wall, which vanished: {failed}"
    );
}

/// **A face of `C ∪ D` read through the copy `C` is re-seated too**: the
/// block's drawn copy and a second copy of it, apart, unioned, and the
/// small block rested on the union's face that is the first copy's top.
/// The block filleted and its placements re-pointed onto the fillet
/// moves both copies; the union's face for the first copy's top is
/// rebound to its name under the result, so the small block stays
/// seated. Goes red if the re-point re-seats only the selections of the
/// copy itself.
#[test]
fn a_face_of_a_union_of_the_copy_is_rebound() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("takeover", tol), tol);
    let block = common::xy_box_in(&mut session, BLOCK);
    let small = common::xy_box_in(&mut session, SMALL);
    // A new body lands unplaced: each block's world copy is placed by
    // hand, as a person would.
    let doc = session.committed_doc().clone();
    let (doc, copy) = common::world_copy(&doc, block, tol);
    let (doc, small_copy) = common::world_copy(&doc, small, tol);
    let doc = drawn::pinned(doc, copy, &drawn::translated(AT));
    let (doc, other) = viewer::test_support::placed(&doc, block, tol);
    let doc = drawn::pinned(
        doc,
        other,
        &drawn::translated([AT[0], AT[1] + 2.0 * BLOCK[1], AT[2]]),
    );
    let doc = drawn::pinned(
        doc,
        small_copy,
        &drawn::translated([AT[0] + BESIDE, AT[1], 0.0]),
    );
    let read = |node: RecipeNodeId| doc.output(node, 0).expect("a copy defines its body");
    let (c, d) = (read(copy), read(other));
    let (doc, both) = viewer::test_support::inserted(
        &doc,
        Node::Union {
            members: pncad::document::Bodies::spelled(vec![
                Operand::Var(c).into(),
                Operand::Var(d).into(),
            ]),
        },
        tol,
    );
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let doc = session.committed_doc().clone();
    let u = doc.output(both, 0).expect("the union defines its body");
    // The block's top, by name: from above, the ray meets the copy and
    // the union alike, which carry it alike.
    let block_top = StableName {
        kind: pncad::prelude::EntityKind::Face,
        node: block,
        path: vec![RoleSeg::Cap(pncad::prelude::CapEnd::End)],
    };
    let face = {
        let eval = session.evaluation().expect("landed");
        eval.table(u)
            .expect("the union is named")
            .iter()
            .map(|(name, _)| name.clone())
            .find(|name| {
                matches!(name.path.as_slice(),
                    [RoleSeg::From { read, of }] if *read == c && *of.name() == block_top)
            })
            .expect("the union carries the first copy's top")
    };
    let underside = Operand::select(
        Operand::Node(small),
        vec![StableName {
            path: vec![RoleSeg::Cap(pncad::prelude::CapEnd::Start)],
            node: small,
            kind: block_top.kind,
        }],
    );
    common::commit_mate(
        &mut session,
        SessionOp::AddMate {
            placement: small_copy,
            mate: Box::new(crate::fixture::rest(
                underside,
                Operand::select(Operand::Var(u), vec![face]),
            )),
            values: Vec::new(),
        },
    );
    let seated_at = drawn::extent(&mut session, small_copy);
    let lateral = a_lateral_edge(&session, block);
    let (_, outcome) = taken_over(
        &mut session,
        SessionOp::AddFillet {
            target: block,
            radius: len(0.002),
            selection: vec![lateral],
        },
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let rebound: Vec<_> = rebinds(&outcome.committed)
        .into_iter()
        .filter(|edit| matches!(edit, DocEdit::Rebind { body: Some(body), .. } if *body == u))
        .collect();
    assert_eq!(
        rebound.len(),
        1,
        "the union's face: {:?}",
        outcome.committed
    );
    assert_eq!(
        drawn::extent(&mut session, small_copy),
        seated_at,
        "the small block stands where it stood"
    );
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "{row:?}");
    }
}

/// **The mirror's merged top keeps the old top's frame**, which is why
/// the small block mated on it stands where it stood once the block's
/// placements are re-pointed onto the symmetric part: the symmetric
/// part is `Union[body, image]` (`DocSession::add_mirror`), and a union
/// keeps its FIRST member's carrier for a face it merges, so the merged
/// top's frame is the body's top's. The order is load-bearing: a part
/// spelled `Union[image, body]` would frame the top by the image's,
/// mirrored, and the mate would turn the block over. Goes red if the
/// mirror's union is written image first, or the union stops keeping
/// its first member's carrier.
#[test]
fn the_mirrors_merged_top_keeps_the_old_tops_frame() {
    let Seated {
        mut session,
        block,
        copy,
        ..
    } = seated(top);
    let held = top(&session);
    let var = session.committed_doc().output(copy, 0).expect("copy body");
    let before = {
        let eval = session.evaluation().expect("landed");
        pncad::select::face_frame(eval, var, &held.name).expect("frame before")
    };
    let op = mirror_across(&session, &on_the_body(minus_x_wall(&session), block));
    session.perform(SessionOp::Select(Selection::Face(held.clone())));
    let (_, outcome) = taken_over(&mut session, op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let Selection::Face(now) = session.selection().clone() else {
        panic!("a face is held")
    };
    let now = now.name;
    assert!(
        matches!(now.path.as_slice(), [RoleSeg::Merged(set)] if set.len() == 2),
        "the top merged across the glue plane: {now:?}"
    );
    let after = {
        let eval = session.evaluation().expect("landed");
        pncad::select::face_frame(eval, var, &now).expect("frame after")
    };
    // Compared exactly, through `Debug`'s shortest round-trip spelling
    // of each number (the frame types carry no `PartialEq`): the same
    // carrier, not one close to it.
    assert_eq!(
        format!("{after:?}"),
        format!("{before:?}"),
        "the merged top is framed as the body's top was"
    );
}

/// **A gesture on a held pick, committed before the takeover's run
/// lands, reads the pick where the takeover moved it**: the top held, a
/// fillet committed, and with no landing between, a profile drawn on
/// the held top. The held top followed the fillet at its commit, so the
/// profile reads the fillet's name for the top and every row is well.
/// Goes red if held picks follow a takeover any later than its commit:
/// the profile then reads the old name, which the copy no longer holds.
#[test]
fn a_gesture_on_a_held_pick_before_the_landing_reads_it_moved() {
    let Seated {
        mut session, block, ..
    } = seated(top);
    session.perform(SessionOp::Select(Selection::Face(top(&session))));
    let lateral = a_lateral_edge(&session, block);
    let (_, outcome) = taken_over(
        &mut session,
        SessionOp::AddFillet {
            target: block,
            radius: len(0.002),
            selection: vec![lateral],
        },
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    // No pump: the fillet's run has not landed.
    let Selection::Face(held) = session.selection().clone() else {
        panic!("a face is held")
    };
    let drawn = session.perform(draw_on(held));
    assert!(drawn.refusal.is_none(), "{:?}", drawn.refusal);
    session.pump();
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "{row:?}");
    }
}

/// **A held pick that followed a takeover stays followed when a later
/// edit is undone**: the top held, a fillet committed, a label set and
/// undone before any run lands. The fillet is still committed, so the
/// held top keeps the fillet's name, and resolves. Goes red if an undo
/// takes back a follow it did not undo.
#[test]
fn undoing_a_later_edit_keeps_the_held_pick_followed() {
    let Seated {
        mut session, block, ..
    } = seated(top);
    let held = top(&session);
    session.perform(SessionOp::Select(Selection::Face(held.clone())));
    let lateral = a_lateral_edge(&session, block);
    let (_, outcome) = taken_over(
        &mut session,
        SessionOp::AddFillet {
            target: block,
            radius: len(0.002),
            selection: vec![lateral],
        },
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let later = session.perform(SessionOp::SetLabel {
        node: block,
        label: Some(pncad::document::Label::new("b").expect("a label")),
    });
    assert!(later.refusal.is_none(), "{:?}", later.refusal);
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    session.pump();
    let Selection::Face(now) = session.selection().clone() else {
        panic!("a face is held")
    };
    assert_ne!(
        now.name, held.name,
        "the still-committed fillet's move holds"
    );
    let eval = session.evaluation().expect("landed");
    let verdict = viewer::nodes::pick_resolution(
        session.committed_doc(),
        eval,
        now.node,
        now.body,
        &now.name,
    );
    assert!(
        matches!(verdict, pncad::select::Resolution::Resolved(_)),
        "{verdict:?}"
    );
}

/// **A fused pattern's takeover rebinds the mate on the copy's top**:
/// open, `work/doors/a-fused-patterns-takeover-rebinds-nothing.md`. The
/// union carries the top once per member, so it has no successor and
/// no rebind is written; this row goes green when that is decided.
#[test]
#[ignore = "work/doors/a-fused-patterns-takeover-rebinds-nothing.md"]
fn a_fused_patterns_takeover_rebinds_the_mate_on_the_copys_top() {
    use viewer::session::PatternRuleSpec;
    let Seated {
        mut session,
        block,
        small_copy,
        ..
    } = seated(top);
    let seated_at = drawn::extent(&mut session, small_copy);
    let outcome = session.perform(SessionOp::AddFusedPattern {
        input: block.into(),
        count: 2,
        rule: PatternRuleSpec::Linear {
            direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Y),
            spacing: len(0.1),
        },
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert_eq!(
        rebinds(&outcome.committed).len(),
        1,
        "the mate's face is rebound: {:?}",
        outcome.committed
    );
    assert_eq!(
        drawn::extent(&mut session, small_copy),
        seated_at,
        "the small block stands where it stood"
    );
}

/// **A selection that followed a takeover at its commit stands live
/// before the landing**: the top selected, a fillet committed, no
/// landing yet. The selection names the fillet's top, which only the
/// newer document holds, so it is judged by the door's run of that
/// document (`DocSession::name_run`), not by the older landed one, and
/// the chrome keeps offering its rows. Goes red if a name is judged by
/// a run older than the document it lives in.
#[test]
fn rv2_a_followed_selection_stands_live_before_the_landing() {
    let Seated {
        mut session, block, ..
    } = seated(top);
    session.perform(SessionOp::Select(Selection::Face(top(&session))));
    let live_before = session.standing().live();
    let rows_before = session.slot_rows().len();
    let lateral = a_lateral_edge(&session, block);
    let (_, outcome) = taken_over(
        &mut session,
        SessionOp::AddFillet {
            target: block,
            radius: len(0.002),
            selection: vec![lateral],
        },
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(session.busy(), "not landed");
    let standing = session.standing();
    assert!(live_before, "the top stands before the commit");
    assert!(
        standing.live(),
        "the followed selection stands stale while busy: {standing:?}"
    );
    assert_eq!(
        session.slot_rows().len(),
        rows_before,
        "and offers its rows"
    );
}

/// **A redo moves no pick, and never resolves one wrongly**: a fillet
/// committed and landed, undone, the top picked afresh (the block's
/// name), then redone. A redo replays edits and runs no door, so the
/// pick is not followed; it reads stale, typed, never as another face
/// (`work/doors/undoing-a-takeover-leaves-the-re-seated-picks-on-the-results-names.md`).
#[test]
fn rv2_a_pick_made_after_undo_through_a_redo() {
    let Seated {
        mut session, block, ..
    } = seated(top);
    let lateral = a_lateral_edge(&session, block);
    let (_, outcome) = taken_over(
        &mut session,
        SessionOp::AddFillet {
            target: block,
            radius: len(0.002),
            selection: vec![lateral],
        },
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    session.perform(SessionOp::Undo);
    session.pump();
    let fresh = top(&session);
    session.perform(SessionOp::Select(Selection::Face(fresh.clone())));
    session.perform(SessionOp::Redo);
    session.pump();
    let Selection::Face(now) = session.selection().clone() else {
        panic!("held")
    };
    let eval = session.evaluation().expect("landed");
    let verdict = viewer::nodes::pick_resolution(
        session.committed_doc(),
        eval,
        now.node,
        now.body,
        &now.name,
    );
    assert!(
        !matches!(verdict, pncad::select::Resolution::Resolved(_)),
        "resolved: {verdict:?}"
    );
}

/// **A face clicked while a takeover's run is owed is read off the
/// older picture**, and a gesture on it writes a stale reference: open,
/// `work/doors/a-fresh-pick-off-the-older-picture-commits-a-stale-reference.md`.
/// A fillet committed, and before it lands the top picked afresh off the
/// landed picture, then a profile drawn on it.
#[test]
#[ignore = "work/doors/a-fresh-pick-off-the-older-picture-commits-a-stale-reference.md"]
fn rv2_a_fresh_pick_off_the_older_picture() {
    let Seated {
        mut session, block, ..
    } = seated(top);
    let lateral = a_lateral_edge(&session, block);
    let (_, outcome) = taken_over(
        &mut session,
        SessionOp::AddFillet {
            target: block,
            radius: len(0.002),
            selection: vec![lateral],
        },
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(session.busy());
    let fresh = top(&session);
    let drawn = session.perform(draw_on(fresh));
    session.pump();
    let bad: Vec<_> = session
        .node_rows()
        .into_iter()
        .filter(|r| r.status != RowStatus::Ok)
        .map(|r| format!("{r:?}"))
        .collect();
    assert!(
        drawn.refusal.is_some() || bad.is_empty(),
        "a stale reference committed: {bad:?}"
    );
}

/// **A pick made after an unlanded takeover is undone is judged by the
/// undone document's run, and stands**: a fillet committed and its
/// re-point accepted (the re-point's door evaluated, so a run of its
/// document is in hand), both undone before they land, and the top
/// picked afresh. The shown document is the
/// one the landed run answers again, so that run judges the pick: an
/// open placement editor keeps it, and the selection stands live. Goes red if a
/// name is judged by a run of a document that is no longer shown (the
/// newer, undone one).
#[test]
fn rv3_a_fresh_pick_after_undoing_an_unlanded_takeover() {
    let Seated {
        mut session, block, ..
    } = seated(top);
    let lateral = a_lateral_edge(&session, block);
    let (_, outcome) = taken_over(
        &mut session,
        SessionOp::AddFillet {
            target: block,
            radius: len(0.002),
            selection: vec![lateral],
        },
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    for _ in 0..2 {
        let undone = session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    }
    assert!(session.busy(), "the undo's run is owed");
    let fresh = top(&session);
    let shown = viewer::nodes::pick_resolution(
        session.committed_doc(),
        &editor_core::test_support::evaluate::<f64>(
            session.committed_doc(),
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            Tol::witness(),
        ),
        fresh.node,
        fresh.body,
        &fresh.name,
    );
    assert!(
        matches!(shown, pncad::select::Resolution::Resolved(_)),
        "the fresh pick resolves in the shown document: {shown:?}"
    );
    let mut tools = Tools::new();
    tools.open(ToolKind::Place);
    let _ = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Face(fresh.clone()))],
    );
    let dropped = tools.reconcile(session.doc(), session.name_run());
    session.perform(SessionOp::Select(Selection::Face(fresh)));
    let standing = session.standing();
    assert!(
        dropped.is_empty(),
        "the tool's live pick is dropped: {dropped:?}"
    );
    assert!(standing.live(), "a live pick stands stale: {standing:?}");
}

/// **A selection's last verdict stands while no run answers the shown
/// document**: the top selected and live, then a label set (no
/// takeover, so no door run of the new document is in hand) and its run
/// not landed. No run answers the shown document, so the selection is
/// not judged again, and its verdict stands: live, rows offered. Goes
/// red if an abstaining name question reads as no verdict.
#[test]
fn a_selection_keeps_its_verdict_while_no_run_answers_the_shown_document() {
    let Seated {
        mut session, block, ..
    } = seated(top);
    session.perform(SessionOp::Select(Selection::Face(top(&session))));
    assert!(session.standing().live(), "the top stands");
    let rows = session.slot_rows().len();
    let labelled = session.perform(SessionOp::SetLabel {
        node: block,
        label: Some(pncad::document::Label::new("b").expect("a label")),
    });
    assert!(labelled.refusal.is_none(), "{:?}", labelled.refusal);
    assert!(session.busy(), "the label's run has not landed");
    assert!(
        session.name_run().is_none(),
        "no run answers the shown document"
    );
    assert!(session.standing().live(), "the last verdict stands");
    assert_eq!(session.slot_rows().len(), rows, "and the rows with it");
}

/// **A pick downstream of a rebound reader survives the window**: the
/// small block mated on the copy's top, a placement editor holding the small
/// block's top, and the selection on it. A fillet takes the copy over;
/// its door evaluated once and then rebound the mate, so its run is of
/// the document before the rebind, in which the small block's placement
/// fails. That run answers no name of the shown document (`Seed::answers`),
/// so before the landing names abstain: the tool keeps its pick and the
/// selection's verdict stands, and after the landing both stand on the
/// run that answers. Goes red if the door's run is asked of a document
/// it is not a run of.
#[test]
fn rv4_a_pick_downstream_of_a_rebound_reader_while_seeded() {
    let Seated {
        mut session,
        block,
        small_copy,
        ..
    } = seated(top);
    let index = plate_index(&session);
    let small_top = displayed_face_at(&session, &index, &common::down_at(AT[0] + BESIDE, AT[1]));
    assert_eq!(small_top.node, small_copy, "the small block's top");
    session.perform(SessionOp::Select(Selection::Face(small_top.clone())));
    assert!(session.standing().live(), "the small top stands before");
    let mut tools = Tools::new();
    tools.open(ToolKind::Place);
    let _ = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Face(small_top.clone()))],
    );
    let lateral = a_lateral_edge(&session, block);
    let (_, outcome) = taken_over(
        &mut session,
        SessionOp::AddFillet {
            target: block,
            radius: len(0.002),
            selection: vec![lateral],
        },
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(session.busy());
    let dropped = tools.reconcile(session.doc(), session.name_run());
    let standing = session.standing();
    assert!(
        dropped.is_empty(),
        "a live pick is dropped in the window: {dropped:?}"
    );
    assert!(
        standing.live(),
        "a live pick stands stale in the window: {standing:?}"
    );
    session.pump();
    assert!(
        session.standing().live(),
        "and stands on the run that answers"
    );
    assert!(
        tools
            .reconcile(session.doc(), session.name_run())
            .is_empty(),
        "the tool keeps it then too"
    );
}

/// **A split picked on a copy leaves the copy's mate where it stood**:
/// the small block rested on the block copy's `−x` wall, then the copy
/// split at half its height. The split reads the copy (Ev, PR 6353), so
/// the copy keeps its body and no rebind is written; the small block's
/// mate still reads the wall and stands where it stood, every row well.
/// Goes red if a split picked on a copy re-points the copy's source.
#[test]
fn a_split_picked_on_a_copy_leaves_its_mate_seated() {
    let Seated {
        mut session,
        copy,
        small_copy,
        ..
    } = seated(minus_x_wall);
    let seated_at = drawn::extent(&mut session, small_copy);
    let source = source_of(session.committed_doc(), copy);
    let outcome = session.perform(split_at_half_height(&session, copy));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert!(
        rebinds(&outcome.committed).is_empty(),
        "nothing is rebound: {:?}",
        outcome.committed
    );
    assert_eq!(
        source_of(session.committed_doc(), copy),
        source,
        "the copy places the block still"
    );
    assert_eq!(
        drawn::extent(&mut session, small_copy),
        seated_at,
        "the small block stands where it stood"
    );
    for row in session.node_rows() {
        assert_eq!(row.status, RowStatus::Ok, "{row:?}");
    }
}

/// **A face the split cuts leaves its mate stale**: the small block
/// rested on the block's `−x` wall, then the block split at half its
/// height and its placements re-pointed onto `above ⊔ below`. Each half
/// holds a fragment of the wall and neither is the wall, so no rebind
/// is written, the mate never seats on a piece of it, and the small
/// block's placement fails naming the wall. Goes red if the re-point
/// re-seats a name onto one fragment.
#[test]
fn a_face_the_split_cuts_stays_stale() {
    let Seated {
        mut session,
        block,
        small_copy,
        ..
    } = seated(minus_x_wall);
    let wall = minus_x_wall(&session);
    let op = split_at_half_height(&session, block);
    let (_, outcome) = taken_over(&mut session, op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert!(
        rebinds(&outcome.committed).is_empty(),
        "no half carries the wall whole: {:?}",
        outcome.committed
    );
    let eval = session.evaluation().expect("landed");
    let failed = format!("{:?}", eval.node_error(small_copy));
    assert!(
        failed.contains("Vanished") && failed.contains(&format!("{:?}", wall.name)),
        "the small block's mate reads the wall, which the split cut: {failed}"
    );
}

/// The block alone, its one world copy placed by hand at the identity,
/// landed: the session, the block and the copy.
fn copied_at_the_identity(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut session = common::inline_without_door(Doc::empty_derived("split-copy", tol), tol);
    let block = common::xy_box_in(&mut session, BLOCK);
    let (doc, copy) = common::world_copy(session.committed_doc(), block, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    (session, block, copy)
}

/// **Assert `read` is `above ⊔ below` of `split`**: the output of a `⊔`
/// whose reads are `split`'s two halves, in output order. `what` names
/// the reader in the message.
fn assert_reads_the_halves(
    doc: &Doc<ProfileProgram>,
    read: pncad::document::VarId,
    split: RecipeNodeId,
    what: &str,
) {
    let Some(Node::Assemble { members }) = doc.operation_of(read).and_then(|n| doc.node(n)) else {
        panic!("{what} reads a `⊔`: {read:?}")
    };
    let reads: Vec<_> = members
        .rows()
        .into_iter()
        .map(|(_, read)| read.read)
        .collect();
    let halves: Vec<_> = pncad::select::SplitHalf::ALL
        .iter()
        .map(|half| {
            doc.output(split, half.port())
                .expect("a split has two halves")
        })
        .collect();
    assert_eq!(
        reads, halves,
        "{what}: the `⊔` reads the split's two halves"
    );
}

/// What the placement `copy` copies, down its source.
fn source_of(doc: &Doc<ProfileProgram>, copy: RecipeNodeId) -> pncad::document::VarId {
    match doc.node(copy) {
        Some(Node::Place { source, .. }) => doc.through_sources(source.read).read,
        other => panic!("the copy is a placement: {other:?}"),
    }
}

/// **A split picked on a world copy draws its halves where the copy
/// stood**: the block's copy stands at the identity, and the split reads
/// the copy (Ev, PR 6353), so its halves stand in the world where the
/// copy stood and the copy, read, is no longer drawn: the split alone is
/// drawn, and a ray from above or below meets one face of it, not two
/// coincident bodies. No placement's source is written. One undo
/// restores the copy whole. Goes red if the split reads through the
/// copy to the block, or writes the copy's source.
#[test]
fn a_split_of_a_world_copy_draws_its_halves_where_the_copy_stood() {
    let tol = Tol::witness();
    let (mut session, block, copy) = copied_at_the_identity(tol);
    let before = session.committed_doc().clone();
    let stood = drawn::extent(&mut session, copy);
    let split = {
        let op = split_at_half_height(&session, copy);
        common::session_insert(&mut session, op)
    };
    session.pump();
    assert_eq!(
        viewer::world::drawn_nodes(session.committed_doc(), &session.run_standing()),
        [split],
        "the split alone is drawn: neither the copy nor the block"
    );
    let doc = session.committed_doc();
    assert_eq!(
        source_of(doc, copy),
        doc.output(block, 0).expect("the block's body"),
        "the copy still places the block"
    );
    assert_eq!(
        drawn::extent(&mut session, split),
        stood,
        "the halves stand where the copy stood"
    );
    let index = plate_index(&session);
    let (_, eval) = session.landed_pair().expect("landed");
    for (from, ray) in [
        ("above", common::down_at(0.0, 0.0)),
        ("below", common::up_at(0.0, 0.0)),
    ] {
        match index.face_at_for(eval, &ray, &session.display_view()) {
            Ok(Some(face)) => assert_eq!(face.node, split, "from {from}: a face of the split"),
            other => panic!("from {from}: one drawn face answers, not {other:?}"),
        }
    }

    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    session.pump();
    assert!(
        *session.committed_doc() == before,
        "one undo takes the split back"
    );
    assert_eq!(
        drawn::extent(&mut session, copy),
        stood,
        "and the copy stands whole where it stood"
    );
}

/// **A split picked on the copy the product reads hands the product
/// the halves**: the block added to the product (the door places its
/// world copy by the identity and the slot reads it), then the copy
/// split. The slot reads `above ⊔ below` of the split, the copy keeps
/// its source, and the product evaluates. Goes red if the slot is left
/// reading the copy, or the copy's source is written.
#[test]
fn a_split_of_a_copy_the_product_reads_leaves_the_product_reading_the_halves() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("split-product", tol), tol);
    let block = common::xy_box_in(&mut session, BLOCK);
    let added = session.perform(SessionOp::AddToProduct {
        node: block,
        body: None,
    });
    assert!(added.refusal.is_none(), "{:?}", added.refusal);
    session.pump();
    let doc = session.committed_doc();
    let product = doc.product().expect("the slot reads the block's copy");
    let copy = doc.operation_of(product).expect("the copy's placement");
    let source = source_of(doc, copy);
    let split = {
        let op = split_at_half_height(&session, copy);
        common::session_insert(&mut session, op)
    };
    session.pump();
    let doc = session.committed_doc();
    let slot = doc.product().expect("the slot reads a body");
    assert_reads_the_halves(doc, slot, split, "the product slot");
    assert_eq!(
        source_of(doc, copy),
        source,
        "the copy places the block still"
    );
    let eval = session.evaluation().expect("landed");
    let at = doc.operation_of(slot).expect("the slot's `⊔`");
    assert!(
        eval.node_error(at).is_none(),
        "the product evaluates: {:?}",
        eval.node_error(at)
    );
}

/// **A split of the body the product slot reads re-points the slot**:
/// two blocks' world copies, side by side, unioned in the world by hand
/// (no gesture writes a body in the world but a placement, and the
/// product door adds a world copy rather than the body), the union
/// added to the product through its door, so the slot reads the union
/// itself, then the union split. The slot reads `above ⊔ below` and the
/// product evaluates; one undo puts the union back. Goes red if the
/// slot is handed the split rather than the `⊔`, or not re-pointed.
#[test]
fn a_split_of_the_body_the_product_reads_re_points_the_slot() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("split-slot", tol), tol);
    let a = common::xy_box_in(&mut session, BLOCK);
    let b = common::xy_box_in(&mut session, BLOCK);
    let doc = session.committed_doc().clone();
    let (doc, a_copy) = common::world_copy(&doc, a, tol);
    let (doc, b_copy) = common::world_copy(&doc, b, tol);
    let doc = drawn::pinned(doc, b_copy, &drawn::translated([BLOCK[0], 0.0, 0.0]));
    let read = |node: RecipeNodeId| Operand::Var(doc.output(node, 0).expect("a copy's body"));
    let (doc, union) = viewer::test_support::inserted(
        &doc,
        Node::Union {
            members: pncad::document::Bodies::spelled(vec![
                read(a_copy).into(),
                read(b_copy).into(),
            ]),
        },
        tol,
    );
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let added = session.perform(SessionOp::AddToProduct {
        node: union,
        body: None,
    });
    assert!(added.refusal.is_none(), "{:?}", added.refusal);
    session.pump();
    let before = session.committed_doc().clone();
    let body = before.output(union, 0).expect("the union's body");
    assert_eq!(before.product(), Some(body), "the slot reads the union");
    let split = {
        let op = split_at_half_height(&session, union);
        common::session_insert(&mut session, op)
    };
    session.pump();
    let doc = session.committed_doc();
    let slot = doc.product().expect("the slot reads a body");
    assert_reads_the_halves(doc, slot, split, "the product slot");
    let eval = session.evaluation().expect("landed");
    let at = doc.operation_of(slot).expect("the slot's `⊔`");
    assert!(
        eval.node_error(at).is_none(),
        "the product evaluates: {:?}",
        eval.node_error(at)
    );
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert!(
        *session.committed_doc() == before,
        "one undo takes the split and the slot's re-point back"
    );
}

/// **A split of a body a `⊔` reads lists both halves in its place**: a
/// `⊔` in the block's space reading the block, its world copy drawn, then
/// the block split. The list reads `above` and `below`, the copy is the
/// one body drawn and stands where it stood. Goes red if a `⊔` is written
/// inside the `⊔`, or the operand is not re-pointed.
#[test]
fn a_split_of_a_body_a_union_operand_reads_re_points_the_operand() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("split-operand", tol), tol);
    let block = common::xy_box_in(&mut session, BLOCK);
    let doc = session.committed_doc().clone();
    let body = doc.output(block, 0).expect("the block's body");
    let (doc, assemble) = viewer::test_support::inserted(
        &doc,
        Node::Assemble {
            members: pncad::document::Bodies::spelled(vec![Operand::Var(body).into()]),
        },
        tol,
    );
    let (doc, copy) = common::world_copy(&doc, assemble, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let stood = drawn::extent(&mut session, copy);
    let split = {
        let op = split_at_half_height(&session, block);
        common::session_insert(&mut session, op)
    };
    session.pump();
    let doc = session.committed_doc();
    let Some(Node::Assemble { members }) = doc.node(assemble) else {
        panic!("the `⊔` stays")
    };
    let read: Vec<_> = members.reads().map(|read| read.read).collect();
    assert_eq!(
        read,
        doc.outputs(split),
        "both halves, in the block's place"
    );
    assert_eq!(
        viewer::world::drawn_nodes(doc, &session.run_standing()),
        [copy],
        "the copy of the `⊔` is the one body drawn"
    );
    assert_eq!(drawn::extent(&mut session, copy), stood, "where it stood");
}

/// **A combine of the block with its own earlier half keeps the mate
/// on the copy's top**: the block split while unplaced (that split takes
/// nothing over), the block's copy placed by hand and the small block
/// rested on the copy's top, then the block unioned with the earlier
/// split's upper half and its placements re-pointed onto the union. The
/// union carries the top once from the block and once from the half,
/// merged into one face; the re-point asks about the block alone (that
/// half is not the action's), so the top has one carry and the mate is
/// re-seated. Goes red if the re-point counts every split of the
/// block's halves beside it: the top is counted twice and the mate goes
/// stale.
#[test]
fn a_combine_with_its_own_earlier_half_keeps_the_mate() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("own-half", tol), tol);
    let block = common::xy_box_in(&mut session, BLOCK);
    let small = common::xy_box_in(&mut session, SMALL);
    let earlier = {
        let op = split_at_half_height(&session, block);
        common::session_insert(&mut session, op)
    };
    session.pump();
    let doc = session.committed_doc().clone();
    let (doc, copy) = common::world_copy(&doc, block, tol);
    let (doc, small_copy) = common::world_copy(&doc, small, tol);
    let doc = drawn::pinned(doc, copy, &drawn::translated(AT));
    let doc = drawn::pinned(
        doc,
        small_copy,
        &drawn::translated([AT[0] + BESIDE, AT[1], 0.0]),
    );
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let index = plate_index(&session);
    let underside = displayed_face_at(&session, &index, &common::up_at(AT[0] + BESIDE, AT[1]));
    let to = top(&session);
    assert_eq!(to.node, copy, "the block copy's top");
    drawn::rest_on(&mut session, underside, to);
    let seated_at = drawn::extent(&mut session, small_copy);
    let above = Operand::output(earlier, pncad::select::SplitHalf::Above.port());
    let (_, outcome) = taken_over(
        &mut session,
        SessionOp::AddBoolean {
            spec: viewer::session::BooleanSpec::Union(vec![block.into(), above.into()]),
            relates: Vec::new(),
        },
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert_eq!(
        rebinds(&outcome.committed).len(),
        1,
        "one rebind, the mate's face: {:?}",
        outcome.committed
    );
    assert_eq!(
        drawn::extent(&mut session, small_copy),
        seated_at,
        "the small block stands where it stood"
    );
}

/// **A split of a body nothing reads writes the split alone**: the
/// block lands unplaced, so the split reads it as a body and is drawn
/// in its place, and no `⊔` is written beside it. Goes red if the split
/// writes its `⊔` where nothing reads the block.
#[test]
fn a_split_of_a_body_nothing_reads_writes_the_split_alone() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("split-alone", tol), tol);
    let block = common::xy_box_in(&mut session, BLOCK);
    session.pump();
    let outcome = session.perform(split_at_half_height(&session, block));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let [DocEdit::InsertNode { .. }] = outcome.committed[..] else {
        panic!("one insert, the split: {:?}", outcome.committed)
    };
    let split = outcome.made.expect("the split");
    assert!(
        matches!(
            session.committed_doc().node(split),
            Some(Node::Split { .. })
        ),
        "the split is what was made"
    );
    assert_eq!(
        viewer::world::drawn_nodes(session.committed_doc(), &session.run_standing()),
        [split],
        "and it is drawn in the block's place"
    );
}
