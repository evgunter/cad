//! **A placed group's members, and the two ways out of a mate held
//! between two spaces** (`crates/viewer/README.md`, *A create gesture
//! commits the node*): a pick on a piece of a placed `⊔` reaches the
//! member's own placement and the group's; and a `to` picked in another
//! space is offered "into <that space>" and, where the body picked is no
//! copy, "place <that body> here and mate to that copy", each only where
//! one press of it lands, with what it leaves behind.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common;

use pncad::document::{Bodies, BodyRead, Doc, Node, Operand, ProfileProgram, RecipeNodeId, VarId};
use pncad::geom_core::Tol;
use viewer::nodes::PickedEntity;
use viewer::placement::{PlaceAsk, PlacementEditor};
use viewer::session::{
    DocSession, FaceSelection, PatternRuleSpec, Relating, Selection, SessionOp, Stopped,
};
use viewer::tools::{ToolKind, Tools};
use viewer::world::{Picture, placements_through};

/// The small box, standing on the origin and taller than the wide one.
const SMALL: [f64; 3] = [0.02, 0.03, 0.01];
/// The wide box.
const WIDE: [f64; 3] = [0.04, 0.05, 0.005];

fn session(doc: Doc<ProfileProgram>, tol: Tol) -> DocSession {
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    session
}

/// Two boxes, each in a space of its own, landed.
fn two_boxes(label: &str, tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut session = session(Doc::empty_derived(label, tol), tol);
    let small = common::xy_box_in(&mut session, SMALL);
    let wide = common::xy_box_in(&mut session, WIDE);
    session.pump();
    (session, small, wide)
}

/// `body` placed into `into` by the identity bundle.
fn placed_into(
    doc: &Doc<ProfileProgram>,
    body: RecipeNodeId,
    into: VarId,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let place = Node::place(
        BodyRead::plain(Operand::Node(body)),
        Operand::Var(into),
        pncad::document::stand().bundle(),
    );
    common::inserted(doc, place, tol)
}

/// The `⊔` of `members`.
fn group_of(
    doc: &Doc<ProfileProgram>,
    members: &[RecipeNodeId],
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let members = members
        .iter()
        .map(|&body| BodyRead::plain(Operand::Node(body)))
        .collect();
    let group = Node::Assemble {
        members: Bodies::spelled(members),
    };
    common::inserted(doc, group, tol)
}

/// Every chain of placements a pick on a face of `node` stands through,
/// each face named as the landed evaluation names it there.
fn chains(session: &DocSession, node: RecipeNodeId) -> BTreeSet<Vec<RecipeNodeId>> {
    let (doc, ev) = session.landed_pair().expect("landed");
    let faces = pncad::select::all_faces(ev, node);
    assert!(!faces.is_empty(), "the premise: {node:?} has faces");
    faces
        .iter()
        .map(|name| placements_through(doc, node, Some(name)))
        .collect()
}

/// A face of `node` a pick on which stands through `chain`.
fn face_through(session: &DocSession, node: RecipeNodeId, chain: &[RecipeNodeId]) -> FaceSelection {
    let (doc, ev) = session.landed_pair().expect("landed");
    let name = pncad::select::all_faces(ev, node)
        .into_iter()
        .find(|name| placements_through(doc, node, Some(name)) == chain)
        .expect("a face of that piece");
    FaceSelection {
        name,
        node,
        body: 0,
    }
}

/// The nodes the session's picture draws.
fn drawn(session: &DocSession) -> Vec<RecipeNodeId> {
    Picture::showing(
        session.committed_doc(),
        &session.run_standing(),
        &session.display().picture_shown(),
    )
    .nodes()
}

/// `pick` fed to the open tools as the chrome feeds a click.
fn fed(session: &DocSession, tools: &mut Tools, pick: FaceSelection) {
    let index = common::asm::index_of(session);
    let ops = [SessionOp::Select(Selection::Face(pick))];
    let declined = tools.feed(session.doc(), Ok(&index), &ops);
    assert!(declined.is_empty(), "the pick is taken: {declined:?}");
}

/// The editor's change offered as the panel offers it.
// The door answers the session's own `Refusal`, whatever its width.
#[allow(clippy::result_large_err)]
fn offered(session: &DocSession, tool: &mut PlacementEditor) -> Option<SessionOp> {
    let (doc, ev) = session.landed_pair().expect("landed");
    tool.offer(doc, ev, session.tol(), |op| session.bundle_door(op))
}

fn door_of(tools: &Tools) -> Option<RecipeNodeId> {
    Some(tools.placement()?.door()?.placement)
}

/// **A piece says its own placement, then each group's it is carried
/// through.** The small box's copy and the wide box, native to the wide
/// box's space, in a `⊔` placed into the world: the copy's pieces stand
/// through the copy's placement and the group's, and the wide box's
/// through the group's alone.
///
/// *Breaks if* the walk stops at the group (each chain one long), names
/// the wide box's construction a placement, or puts the group first.
#[test]
fn a_piece_stands_through_its_own_placement_and_the_groups() {
    let tol = Tol::witness();
    let (made, small, wide) = two_boxes("group-pick-two", tol);
    let space = made.committed_doc().node_space(wide).expect("a space");
    let (doc, member) = placed_into(made.committed_doc(), small, space, tol);
    let (doc, group) = group_of(&doc, &[member, wide], tol);
    let (doc, placed) = placed_into(&doc, group, VarId::WORLD, tol);
    let session = session(doc, tol);
    assert_eq!(
        chains(&session, placed),
        BTreeSet::from([vec![placed], vec![member, placed]])
    );
}

/// **A `⊔` inside a `⊔`**: read there without a placement it adds none,
/// since it moves nothing; placed, its placement is a level of its own
/// between the piece's and the outer group's.
///
/// *Breaks if* the walk stops at the inner `⊔`, or skips its placement.
#[test]
fn a_group_in_a_group_adds_a_level_only_where_it_is_placed() {
    let tol = Tol::witness();
    let (made, small, wide) = two_boxes("group-pick-nested", tol);
    let space = made.committed_doc().node_space(wide).expect("a space");
    let (base, member) = placed_into(made.committed_doc(), small, space, tol);
    // Read by the outer `⊔` as it is.
    let (doc, inner) = group_of(&base, &[member], tol);
    let (doc, outer) = group_of(&doc, &[inner, wide], tol);
    let (doc, placed) = placed_into(&doc, outer, VarId::WORLD, tol);
    assert_eq!(viewer::world::hiding_groups(&doc, member), [inner].into());
    assert_eq!(
        chains(&session(doc, tol), placed),
        BTreeSet::from([vec![placed], vec![member, placed]])
    );
    // Placed into a space of its own, whose `⊔` the world places.
    let (doc, inner) = group_of(&base, &[member, wide], tol);
    let (doc, space) = common::inserted(&doc, Node::Space, tol);
    let space = doc.output(space, 0).expect("a space");
    let (doc, level) = placed_into(&doc, inner, space, tol);
    let (doc, outer) = group_of(&doc, &[level], tol);
    let (doc, placed) = placed_into(&doc, outer, VarId::WORLD, tol);
    assert_eq!(viewer::world::hiding_groups(&doc, member), [inner].into());
    assert_eq!(viewer::world::hiding_groups(&doc, level), [outer].into());
    assert_eq!(
        chains(&session(doc, tol), placed),
        BTreeSet::from([vec![level, placed], vec![member, level, placed]])
    );
}

/// **A member that repeats is its pattern's one placement**: every
/// member of a pattern in a placed `⊔` reaches the pattern's placement,
/// whose editor names it as the pattern.
///
/// *Breaks if* a member's pieces stand through the group alone.
#[test]
fn a_patterns_member_in_a_group_reaches_the_patterns_placement() {
    let tol = Tol::witness();
    let mut made = session(Doc::empty_derived("group-pick-pattern", tol), tol);
    let body = common::xy_box_in(&mut made, SMALL);
    let row = common::session_insert(
        &mut made,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(2.0 * SMALL[0]),
            },
        },
    );
    let doc = made.committed_doc();
    assert!(viewer::world::repeats(doc, row), "the premise: a family");
    let family = Node::Assemble {
        members: Bodies::Family(BodyRead::plain(Operand::Node(row))),
    };
    let (doc, group) = common::inserted(doc, family, tol);
    let (doc, placed) = placed_into(&doc, group, VarId::WORLD, tol);
    let session = session(doc, tol);
    assert_eq!(
        chains(&session, placed),
        BTreeSet::from([vec![row, placed]])
    );
    let editor = PlacementEditor::edit(session.committed_doc(), row).expect("a placement");
    assert!(
        editor
            .prompt(session.committed_doc())
            .starts_with("editing the pattern"),
    );
}

/// **The Place tool asks which placement a piece is edited by, and shows
/// the one chosen where it stands**: the pick opens neither editor; the
/// member's own opens with its space drawn, a pick there on the copy is
/// its `on` and on the wide box its `to`, and a value typed moves the
/// member alone. Closing the tool draws the group again.
///
/// *Breaks if* the pick opens the group's editor, the member's space is
/// not drawn, a pick on the wide box there reads a `⊔` the member is in,
/// or the change writes the group's placement.
#[test]
fn the_place_tool_edits_a_member_where_it_stands() {
    let tol = Tol::witness();
    let (made, small, wide) = two_boxes("group-pick-edit", tol);
    let space = made.committed_doc().node_space(wide).expect("a space");
    let (doc, member) = placed_into(made.committed_doc(), small, space, tol);
    let (doc, group) = group_of(&doc, &[member, wide], tol);
    let (doc, placed) = placed_into(&doc, group, VarId::WORLD, tol);
    let mut session = session(doc, tol);
    assert_eq!(drawn(&session), [placed], "the premise: the group alone");
    let mut tools = Tools::new();
    tools.open(ToolKind::Place);
    let piece = face_through(&session, placed, &[member, placed]);
    fed(&session, &mut tools, piece.clone());
    let asked = |tools: &Tools| tools.placement().and_then(PlacementEditor::asking).cloned();
    assert_eq!(
        (door_of(&tools), asked(&tools)),
        (None, Some(PlaceAsk::Placement(vec![member, placed])))
    );
    let doc = session.committed_doc().clone();
    let editor = tools.placement_mut().expect("open");
    editor.edit_chosen(&doc, small);
    assert!(editor.door().is_none(), "no placement offered is opened");
    editor.edit_chosen(&doc, member);
    assert_eq!((door_of(&tools), asked(&tools)), (Some(member), None));
    common::stand_as_the_tool_does(&mut session, &tools);
    assert_eq!(drawn(&session), [wide, member], "its space is shown");

    let coord = pncad::document::Coord::slide(pncad::document::TargetAxis::X);
    let editor = tools.placement_mut().expect("open");
    editor.type_value(coord, common::len(0.003));
    let op = offered(&session, editor).expect("the slide passes");
    let before = session.committed_doc().clone();
    assert!(session.perform(op.clone()).refusal.is_none());
    session.pump();
    let _ = tools.answered(&op, None, true, session.committed_doc());
    let after = session.committed_doc();
    let bundle =
        |doc: &Doc<ProfileProgram>, at: RecipeNodeId| doc.node(at).map(|node| node.written(doc));
    assert_ne!(bundle(&before, member), bundle(after, member));
    assert_eq!(bundle(&before, placed), bundle(after, placed));

    // A pick on each body as it is drawn there: a mate's two sides.
    let editor = tools.placement_mut().expect("open");
    for node in [member, wide] {
        let name = pncad::select::all_faces(session.evaluation().expect("landed"), node)
            .into_iter()
            .next()
            .expect("a face");
        let face = FaceSelection {
            name,
            node,
            body: 0,
        };
        assert!(editor.pick(session.doc(), face).is_none());
    }
    let row = editor.rows().last().expect("the row picked");
    let on = |side| {
        let pick = row.side(side).pick(viewer::placement::MateSeat::One);
        pick.map(|pick| pick.pick().on().node())
    };
    assert_eq!(on(pncad::document::MateSide::On), Some(member));
    assert_eq!(on(pncad::document::MateSide::To), Some(wide));

    tools.close();
    common::stand_as_the_tool_does(&mut session, &tools);
    assert_eq!(drawn(&session), [placed], "the group again");
    // The wide box is no copy there: its pick opens the group's editor.
    tools.open(ToolKind::Place);
    let native = face_through(&session, placed, &[placed]);
    fed(&session, &mut tools, native);
    assert_eq!((door_of(&tools), asked(&tools)), (Some(placed), None));
}

/// The small box placed in the world with the editor on it, and its top
/// mated flush to the wide box's, picked in the wide box's own space:
/// held. Answers the session, the tools and the small box's placement.
fn held_from_the_world(
    label: &str,
    also: impl FnOnce(&mut DocSession, RecipeNodeId),
    tol: Tol,
) -> (DocSession, Tools, RecipeNodeId, RecipeNodeId) {
    let (mut session, small, wide) = two_boxes(label, tol);
    also(&mut session, wide);
    let placed = common::placed_by(
        &mut session,
        SessionOp::Place {
            body: small.into(),
            target: Operand::Var(VarId::WORLD),
            name: None,
        },
    );
    let mut tools = Tools::new();
    tools.open(ToolKind::Place);
    let editor = tools.placement_mut().expect("open");
    editor.placed(session.committed_doc(), placed);
    for (node, body) in [(placed, small), (wide, wide)] {
        let face = FaceSelection {
            name: top_of(session.committed_doc(), body),
            node,
            body: 0,
        };
        assert!(editor.pick(session.doc(), face).is_none());
    }
    editor.set_sense(0, false);
    assert!(
        offered(&session, editor).is_none() && editor.pending().is_some(),
        "the premise: the mate is held"
    );
    (session, tools, placed, wide)
}

/// The end cap of the box `body` extrudes.
fn top_of(doc: &editor_core::ProfileDoc, body: RecipeNodeId) -> pncad::prelude::StableName {
    pncad::prelude::StableName {
        kind: pncad::prelude::EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(
            doc,
            body,
            pncad::prelude::CapEnd::End,
            geom_core::Tol::witness(),
        )],
    }
}

fn relating(session: &DocSession, tools: &Tools) -> Relating {
    session
        .relating(tools.placement().expect("open"))
        .as_deref()
        .cloned()
        .unwrap_or_default()
}

/// **"Place it here" is one press, one undo, and writes to nothing
/// already there**: the wide box, which a `⊔` reads, gets one placement
/// in the world, and the held mate reads that copy; the `⊔` reads the box
/// still. The offer goes with the mate held, an undo puts the document
/// back, and a redo and a reopened file hold what the press wrote.
///
/// *Breaks if* the press takes the `⊔`'s seat over, writes two history
/// states, places the box anywhere but the draft's target, or leaves the
/// mate held.
#[test]
fn placing_the_picked_body_here_writes_only_the_copy_and_the_mate() {
    let tol = Tol::witness();
    let (mut session, mut tools, placed, wide) = held_from_the_world(
        "group-pick-here",
        |session, wide| {
            let (doc, _) = group_of(session.committed_doc(), &[wide], session.tol());
            *session = self::session(doc, session.tol());
        },
        tol,
    );
    let before = session.committed_doc().clone();
    let states = session.history().len();
    let here = relating(&session, &tools).here.expect("the second offer");
    assert_eq!(here.body.node, wide);
    tools
        .placement_mut()
        .expect("open")
        .land(here.op.clone(), here.wrote.clone());
    let outcome = session.perform(here.op.clone());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let notices = tools.answered(&here.op, outcome.made, true, session.committed_doc());
    assert!(notices.is_empty(), "{notices:?}");

    let doc = session.committed_doc();
    assert_eq!(session.history().len(), states + 1, "one undo step");
    let copy = common::copy_of(doc, wide);
    assert_eq!(doc.node_space(copy), Some(VarId::WORLD));
    assert_eq!(doc.node_space(placed), Some(VarId::WORLD));
    let mated: Vec<_> = common::mates_in(doc);
    assert_eq!(mated.len(), 1, "the one mate");
    assert_eq!(mated[0].placement, placed);
    for id in before.ids().into_iter().filter(|&id| id != placed) {
        assert_eq!(doc.node(id), before.node(id), "{id:?} is as it was");
    }
    common::assert_every_row_built(&session, "the mated pair");
    let editor = tools.placement().expect("open");
    assert!(editor.pending().is_none() && editor.closing_loses().is_none());
    assert_eq!(editor.rows().len(), 1, "the mate, loaded");
    assert_eq!(relating(&session, &tools), Relating::default(), "gone");

    let after = doc.clone();
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(session.committed_doc().bit_eq(&before), "one undo");
    assert!(session.perform(SessionOp::Redo).refusal.is_none());
    assert!(session.committed_doc().bit_eq(&after), "one redo");
    common::saves_and_reloads_bit_for_bit(&mut session, "group-pick-here");
}

/// **Each offer says what it leaves behind, and the document it makes
/// holds just that**: beside the wide box stands another body of its
/// space, and beside the small one another in the world. "Into" leaves
/// the world's, the place leaves the space's. The words name what the
/// picture draws in the space left once the act is made.
///
/// *Breaks if* the words are read off the document before the act (the
/// moved bodies among them), or off the wrong space.
#[test]
fn each_offer_names_what_the_document_it_makes_leaves_behind() {
    let tol = Tol::witness();
    let labelled = |session: &mut DocSession, node: RecipeNodeId, label: &str| {
        let label = Some(pncad::document::Label::new(label).expect("a label"));
        let outcome = session.perform(SessionOp::SetLabel { node, label });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    };
    let (mut session, tools, placed, wide) = held_from_the_world(
        "group-pick-leaves",
        |session, wide| {
            let space = session.committed_doc().node_space(wide).expect("a space");
            let peg = common::xy_box_in(session, SMALL);
            let stay = common::xy_box_in(session, SMALL);
            let doc = session.committed_doc();
            let (doc, peg) = placed_into(doc, peg, space, session.tol());
            let (doc, stay) = placed_into(&doc, stay, VarId::WORLD, session.tol());
            *session = self::session(doc, session.tol());
            labelled(session, peg, "peg");
            labelled(session, stay, "stay");
            labelled(session, wide, "slab");
            session.pump();
        },
        tol,
    );
    let doc = session.committed_doc();
    let space = doc.node_space(wide).expect("a space");
    let offers = relating(&session, &tools);
    assert_eq!(
        offers.into.get(&space),
        Some(&Some("leaves stay in the world".to_owned()))
    );
    let here = offers.here.expect("the second offer");
    assert_eq!(
        here.leaves.as_deref(),
        Some("leaves peg in the space of slab, not in the world")
    );

    // What each document holds in the space left, once made.
    let left = |session: &DocSession, space: VarId| -> Vec<String> {
        let doc = session.committed_doc();
        drawn(session)
            .into_iter()
            .filter(|&node| doc.node_space(node) == Some(space))
            .map(|node| viewer::nodes::spelled(&doc.spoken(node)))
            .collect()
    };
    assert!(session.perform(here.op).refusal.is_none());
    session.pump();
    assert_eq!(left(&session, space), ["peg"]);
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    common::into_space(&mut session, placed, space);
    session.pump();
    assert_eq!(left(&session, VarId::WORLD), ["stay"]);
}

/// **"Into" is no press where it would break a reader, and names it**:
/// another copy in the world is mated to the small box's, so moving the
/// small box out leaves that mate reading two spaces. The document it
/// makes fails there, as said; the place offer moves nothing, and strands
/// nobody.
///
/// *Breaks if* the button is offered, the reader is not said, or the
/// place offer says one.
#[test]
fn into_names_the_reader_it_would_strand() {
    let tol = Tol::witness();
    let (mut session, _, placed, wide) = held_from_the_world("group-pick-strands", |_, _| {}, tol);
    let rider = common::xy_box_in(&mut session, SMALL);
    session.pump();
    let place = SessionOp::Place {
        body: rider.into(),
        target: Operand::Var(VarId::WORLD),
        name: None,
    };
    let ridden = common::placed_by(&mut session, place);
    let label = Some(pncad::document::Label::new("rider").expect("a label"));
    let named = session.perform(SessionOp::SetLabel {
        node: ridden,
        label,
    });
    assert!(named.refusal.is_none(), "{:?}", named.refusal);
    session.pump();
    let small = viewer::world::original_of(session.committed_doc(), placed);
    let drawn = session.committed_doc().clone();
    let face = |node: RecipeNodeId, body: RecipeNodeId| FaceSelection {
        name: top_of(&drawn, body),
        node,
        body: 0,
    };
    let mut editor = PlacementEditor::edit(session.committed_doc(), ridden).expect("a placement");
    assert!(editor.pick(session.doc(), face(ridden, rider)).is_none());
    assert!(editor.pick(session.doc(), face(placed, small)).is_none());
    editor.set_sense(0, false);
    let mate = offered(&session, &mut editor).expect("the rider's mate passes");
    assert!(session.perform(mate).refusal.is_none());
    session.pump();

    let mut tools = Tools::new();
    tools.open(ToolKind::Place);
    let editor = tools.placement_mut().expect("open");
    editor.placed(session.committed_doc(), placed);
    assert!(editor.pick(session.doc(), face(placed, small)).is_none());
    assert!(editor.pick(session.doc(), face(wide, wide)).is_none());
    editor.set_sense(0, false);
    let offers = relating(&session, &tools);
    let space = session.committed_doc().node_space(wide).expect("a space");
    assert_eq!(
        (offers.into.get(&space), &offers.stopped[..]),
        (
            None,
            &[(
                space,
                Stopped::IntoBreaks("leaves rider reading two spaces".to_owned())
            )][..]
        )
    );
    let here = offers.here.expect("the second offer");
    assert_eq!(here.leaves, None, "nothing left is not said");
    common::into_space(&mut session, placed, space);
    session.pump();
    let built = |node| {
        let row = common::row_of(&session.node_rows(), node).status.clone();
        row == viewer::nodes::RowStatus::Ok
    };
    assert!(!built(ridden), "the rider fails, as said");
    assert!(built(placed), "and the box moved does not");
}

/// **An offer is drawn only where one press of it lands.** A `to` picked
/// on a copy has no place offer. A body whose one source is anonymous and
/// read already would ask for a name, so it has none either. A placement
/// with a mate written in the world that the held one repeats has
/// neither: the target change would strand the written mate, and the held
/// one would not stand on a copy.
///
/// *Breaks if* either offer is drawn unasked: performing it would refuse
/// or stop to ask.
#[test]
fn an_offer_that_one_press_would_not_land_is_not_made() {
    let tol = Tol::witness();
    // The wide box placed already: its source is anonymous and read.
    let (session, tools, _, wide) = held_from_the_world(
        "group-pick-source",
        |session, wide| {
            let space = session.committed_doc().node_space(wide).expect("a space");
            let (doc, _) = placed_into(session.committed_doc(), wide, space, session.tol());
            *session = self::session(doc, session.tol());
        },
        tol,
    );
    let space = session.committed_doc().node_space(wide).expect("a space");
    let offers = relating(&session, &tools);
    assert!(offers.here.is_none(), "the Place would ask for a name");
    assert!(offers.into.contains_key(&space));

    // The same pick on the box's copy.
    let copy = session.committed_doc().placements_of(wide)[0];
    let mut on_copy = tools.placement().expect("open").clone();
    on_copy.focus(0);
    let face = FaceSelection {
        name: top_of(session.committed_doc(), wide),
        node: copy,
        body: 0,
    };
    assert!(on_copy.pick(session.doc(), face).is_none());
    let offers = session.relating(&on_copy).expect("held between two spaces");
    assert!(offers.here.is_none(), "a copy is not placed again");
    assert!(offers.into.contains_key(&space));

    // A mate already written against a body in the world.
    let (mut session, mut tools, placed, _) =
        held_from_the_world("group-pick-written", |_, _| {}, tol);
    let here = relating(&session, &tools).here.expect("the second offer");
    tools
        .placement_mut()
        .expect("open")
        .land(here.op.clone(), here.wrote.clone());
    assert!(session.perform(here.op.clone()).refusal.is_none());
    session.pump();
    let _ = tools.answered(&here.op, None, true, session.committed_doc());
    let other = common::xy_box_in(&mut session, WIDE);
    session.pump();
    let editor = tools.placement_mut().expect("open");
    let small = viewer::world::original_of(session.committed_doc(), placed);
    let side = |body: RecipeNodeId| {
        pncad::select::all_faces(session.evaluation().expect("landed"), body)
            .into_iter()
            .find(|name| matches!(name.path[..], [pncad::prelude::RoleSeg::Cap(..)]))
            .expect("an end")
    };
    for (node, body) in [(placed, small), (other, other)] {
        let face = FaceSelection {
            name: side(body),
            node,
            body: 0,
        };
        assert!(editor.pick(session.doc(), face).is_none());
    }
    // The written mate reads the world, so the placement cannot leave it;
    // and a second plane parallel to the first adds nothing to it, so the mate
    // would not stand on the copy either. Each says what stopped it.
    let offers = session.relating(editor).expect("held between two spaces");
    assert!(
        offers.into.is_empty() && offers.here.is_none(),
        "{offers:?}"
    );
    let why: Vec<String> = offers
        .stopped
        .iter()
        .map(|(_, stopped)| match stopped {
            Stopped::Into(held) => format!("into: {}", held.refusal()),
            Stopped::Here(body, held) => {
                assert_eq!(body.node, other);
                format!("here: {}", held.refusal())
            }
            Stopped::IntoBreaks(cost) => format!("breaks: {cost}"),
        })
        .collect();
    let [into, here] = &why[..] else {
        panic!("one line for each act tried: {why:?}")
    };
    assert!(into.contains("two spaces"), "{into}");
    assert!(here.contains("already fixes"), "{here}");
}

/// **A press made over a document that has moved is refused, and writes
/// nothing**: the id the offer names its copy by is the one the document
/// it was read from mints.
///
/// *Breaks if* the op writes its mate onto whatever node was minted.
#[test]
fn a_place_offer_read_from_another_document_is_refused() {
    let tol = Tol::witness();
    let (mut session, tools, ..) = held_from_the_world("group-pick-stale", |_, _| {}, tol);
    let here = relating(&session, &tools).here.expect("the second offer");
    common::xy_box_in(&mut session, SMALL);
    let before = session.committed_doc().clone();
    let outcome = session.perform(here.op);
    assert!(
        matches!(
            outcome.refusal,
            Some(viewer::session::Refusal::BundleStale { .. })
        ),
        "{:?}",
        outcome.refusal
    );
    assert!(session.committed_doc().bit_eq(&before));
}
