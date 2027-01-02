//! **Fillet and chamfer authoring, replayed headlessly** (GAUTH-5):
//! the blend tool accumulating edge picks and committing exactly one
//! `Node::Fillet` or `Node::Chamfer` through the real `DocSession`,
//! with no renderer anywhere.
//!
//! # The box every row is about
//!
//! A 10 mm cube authored through the creation vocabulary alone
//! (`common::xy_box_in`: a rectangle profile, one extrude) — twelve edges, all
//! straight, meeting three at a corner. Its whole-body blend is the
//! set these rows load, through the all-edges door.
//!
//! # Where the edge names come from
//!
//! The pick index, through the door the viewport pick answers with
//! (`PickIndex::edges_in` + `edge_name_of`). Turning a cursor into one
//! of those edges is `edge_pick`'s subject and is not re-tested here;
//! what these rows drive is everything after: the set the tool
//! accumulates, the node it commits, and what evaluation and the graph
//! say about it.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use viewer::session::BooleanSpec;

use common::{len, plate_index, session_insert};
use pncad::document::{
    Dimension, Doc, Evaluation, Formula, Node, NodeError, NodeErrorKind, NodeStanding,
    ProfileProgram, RecipeNodeId, Said, SlotId, Speaker,
};

/// The error `node` itself failed with, where its standing is a failure.
fn own_error(eval: &Evaluation<f64>, node: RecipeNodeId) -> Option<&NodeError> {
    match eval.usable(node) {
        Err(NodeStanding::Failed { .. }) => eval.node_error(node),
        _ => None,
    }
}
use pncad::geom_core::Tol;
use pncad::prelude::{StableName, ValuePayload};
use viewer::blend::FREEZE_NOTE;
use viewer::blend::{BlendEvent, BlendKindChoice, BlendTool};
use viewer::display::DisplayView;
use viewer::nodes::DrawnBody;
use viewer::nodes::{self, RowStatus};
use viewer::pickindex::{PickIndex, PickKinds};
use viewer::session::{
    DocSession, EdgeSelection, FaceSelection, NodeKindWanted, Refusal, Selection, SessionOp,
};
use viewer::tools::{ToolKind, ToolNotice, Tools};

/// The cube every row blends: 10 mm on a side.
const SIDE: f64 = 0.01;
/// The blend size every row authors, well inside half the side.
const BLEND: f64 = 0.001;
/// A box has twelve edges, and a row that accumulated eleven would
/// otherwise pass while pinning nothing.
const BOX_EDGES: usize = 12;

/// A session over a throwaway document.
fn session(tol: Tol) -> DocSession {
    DocSession::inline(Doc::empty_derived("blend-start", tol), tol)
}

/// Every drawn edge of a node's body 0, as the pick selections a
/// viewport click would produce: on the node's drawn copy.
fn drawn_edges(session: &DocSession, node: RecipeNodeId) -> Vec<EdgeSelection> {
    let node = common::drawn_node(session.committed_doc(), node);
    let index = plate_index(session);
    index
        .edges_in(node, 0)
        .iter()
        .map(|&id| EdgeSelection {
            name: index
                .edge_name_of(id)
                .expect("a drawn edge has a name")
                .clone(),
            node,
            body: 0,
        })
        .collect()
}

/// Every edge name of a node, through the shipped all-edges door.
fn all_edge_names(session: &DocSession, node: RecipeNodeId) -> Vec<StableName> {
    let eval = session.evaluation().expect("the inline seam landed");
    pncad::select::all_edges(eval, node)
}

/// Drive the all-edges affordance the way the panel does: the landed
/// evaluation for the names, the pick index for the (node, body)
/// narrowing.
fn load_all(tools: &mut Tools, session: &DocSession, target: DrawnBody) -> Option<BlendEvent> {
    let index = plate_index(session);
    let (doc, eval) = session.landed_pair().expect("the inline seam landed");
    tools
        .edges_mut()
        .expect("the blend tool is open")
        .load_all_edges(target, doc, eval, &index)
}

/// The whole body of a node, as the blend tool's target: its drawn
/// copy.
fn whole(session: &DocSession, node: RecipeNodeId) -> DrawnBody {
    DrawnBody::new(common::drawn_node(session.committed_doc(), node), 0)
}

/// Feed one edge pick to the open tool the way the application does —
/// through the selection op stream, which is what makes single-select
/// and tool accumulation one mechanism rather than two — with the pick
/// index of the picture the pick was made on.
fn pick(tools: &mut Tools, session: &DocSession, edge: &EdgeSelection) -> Vec<ToolNotice> {
    pick_on(tools, session.committed_doc(), &plate_index(session), edge)
}

/// [`pick`] against an index already in hand.
fn pick_on(
    tools: &mut Tools,
    doc: &Doc<ProfileProgram>,
    index: &PickIndex,
    edge: &EdgeSelection,
) -> Vec<ToolNotice> {
    tools.feed(
        doc,
        Ok(index),
        &[SessionOp::Select(Selection::Edge(edge.clone()))],
    )
}

/// A node's volume, with the seam pumped — **only if its value is a
/// plain `ValuePayload::Body`**.
///
/// Narrower than `common::body_volume`, which also takes a boolean's
/// body: a fillet or chamfer evaluates to a plain body, so a blend
/// node answering a boolean value here is a failure, not a volume.
fn plain_body_volume(session: &mut DocSession, node: RecipeNodeId, tol: Tol) -> f64 {
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    let ValuePayload::Body(body) = &eval
        .value(node)
        .unwrap_or_else(|| panic!("the node evaluated: {:?}", own_error(eval, node)))
        .payload
    else {
        panic!("a blend evaluates to a body");
    };
    pncad::topo::test_support::pinned_volume(
        "mass properties",
        &pncad::topo::finish(topo::Built::of(pncad::topo::Body::clone(body.body())), tol)
            .expect("the measured body passes tier 3"),
        tol,
    )
    .volume
}

/// The blend tool with every edge of `node` held, accumulated by
/// PICKING them one at a time in a scrambled order — the affordance
/// the plan specifies, not the all-edges shortcut.
fn picked_all(session: &DocSession, node: RecipeNodeId) -> Tools {
    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    let mut edges = drawn_edges(session, node);
    assert_eq!(edges.len(), BOX_EDGES, "a box draws twelve edges");
    // Reversed, so a row that only passed for the index's own order
    // would fail: the stored set is canonical whatever order the
    // clicks arrived in.
    edges.reverse();
    let index = plate_index(session);
    for edge in &edges {
        assert!(
            pick_on(&mut tools, session.committed_doc(), &index, edge).is_empty(),
            "every pick lands"
        );
    }
    tools
}

/// The tool the tools value holds open, for a row that reads it.
fn blend(tools: &Tools) -> &BlendTool {
    tools.blend().expect("the blend tool is open")
}

/// Perform the op a tool committed, closing the tool exactly as the
/// application does — when the edit LANDS, not when the button was
/// clicked.
fn commit(session: &mut DocSession, tools: &mut Tools, op: SessionOp) -> RecipeNodeId {
    assert!(
        tools.commits_open_tool(&op),
        "the op is the open tool's one committed edit"
    );
    let node = session_insert(session, op);
    tools.close();
    assert_eq!(tools.open_kind(), None, "a landed edit closes its tool");
    node
}

/// **The acceptance row**: a box authored from nothing, its twelve
/// edges accumulated one click at a time, one fillet committed, and
/// the inserted node's selection canonical.
#[test]
fn a_box_fillet_authors_from_picks_with_a_canonical_selection() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let mut tools = picked_all(&session, target);
    assert_eq!(blend(&tools).count(), BOX_EDGES, "twelve edges held");
    assert_eq!(blend(&tools).target(), Some(whole(&session, target)));

    let op = blend(&tools)
        .fillet_op(len(BLEND))
        .expect("a tool holding edges commits");
    let fillet = commit(&mut session, &mut tools, op);

    let Some(Node::Fillet { radius, selection }) = session.committed_doc().node(fillet) else {
        panic!("the door minted a fillet");
    };
    let stored = session
        .committed_doc()
        .selection(*selection)
        .expect("the fillet reads a selection");
    assert_eq!(
        Some(stored.body.read),
        session.committed_doc().output(target, 0)
    );
    let selection = &stored.names;
    assert!(
        session.committed_doc().free(*radius).is_some(),
        "the radius is a written Length: the slot's own free variable"
    );
    assert_eq!(
        Formula::from(
            session
                .committed_doc()
                .slot_expansion(fillet, SlotId::Radius)
                .expect("the radius slot")
        ),
        len(BLEND)
    );
    // CANONICAL: sorted, deduplicated, and equal as a set to what the
    // all-edges door answers — the same twelve names either way.
    let mut canonical = selection.clone();
    canonical.sort();
    canonical.dedup();
    assert_eq!(
        canonical, *selection,
        "the stored selection is sorted and deduplicated"
    );
    assert_eq!(*selection, all_edge_names(&session, target));

    // And it is a solid: a filleted cube has less volume than the cube.
    let filleted = plain_body_volume(&mut session, fillet, tol);
    assert!(
        filleted < SIDE.powi(3) && filleted > 0.9 * SIDE.powi(3),
        "a 1 mm fillet takes a little off a 10 mm cube: {filleted}"
    );
}

/// **A blend is inserted at its default size, and the size is its row**:
/// the tool holds no size field, so the commit writes
/// `blend::default_size` in the working unit, a round number: a quarter
/// of the body's shortest edge, rounded down, or a millimetre where no
/// edge is read; the fillet's radius row then takes a formula over a
/// variable, and the body follows the variable.
///
/// Red if the default is not a round number in the working unit, if it
/// does not scale with the edge, if the radius is no row of the fillet,
/// or if the body does not follow a formula written there.
#[test]
fn a_blend_inserted_with_no_size_field_takes_a_formula_at_its_size_row() {
    use pncad::quantity::{CM, IN, M, MM};
    let at = |unit, shortest| {
        let written = viewer::blend::default_size(unit, shortest).expect("a finite size");
        let doc = Doc::<ProfileProgram>::empty_derived("blend-default", Tol::witness());
        doc.unparse(&written)
    };
    assert_eq!(
        [at(MM, None), at(CM, None), at(M, None), at(IN, None)],
        ["1 mm", "0.1 cm", "0.001 m", "0.04 in"],
        "a millimetre, at one significant figure in the working unit"
    );
    assert_eq!(
        [at(MM, Some(0.02)), at(MM, Some(0.039)), at(MM, Some(0.002))],
        ["5 mm", "9 mm", "0.5 mm"],
        "a quarter of the shortest edge, rounded down to one figure"
    );

    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let mut tools = picked_all(&session, target);
    let size = viewer::blend::default_size(MM, None).expect("a finite size");
    let op = blend(&tools).fillet_op(size).expect("commits");
    let fillet = commit(&mut session, &mut tools, op);
    let rows = viewer::props::slot_rows(session.committed_doc(), fillet);
    assert_eq!(
        rows.iter().map(|row| row.slot).collect::<Vec<_>>(),
        [SlotId::Radius],
        "the size is the fillet's one row"
    );
    let at_default = plain_body_volume(&mut session, fillet, tol);

    let r = pncad::document::VarName::new("r").expect("a name");
    let declared = session.perform(SessionOp::DeclareVar {
        name: r,
        value: pncad::document::FreeVar::continuous(Dimension::Length, 0.002),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    let written = session.perform(SessionOp::SetSlotExpression {
        node: fillet,
        slot: SlotId::Radius,
        text: "r".to_owned(),
    });
    assert!(written.refusal.is_none(), "{:?}", written.refusal);
    let at_r = plain_body_volume(&mut session, fillet, tol);
    assert!(
        at_r < at_default,
        "a 2 mm radius takes more off than 1 mm: {at_r} vs {at_default}"
    );
    let var = session
        .committed_doc()
        .var_named("r")
        .expect("r is declared");
    let moved = session.perform(SessionOp::SetVariableText {
        var,
        text: "3 mm".to_owned(),
    });
    assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
    let at_moved = plain_body_volume(&mut session, fillet, tol);
    assert!(
        at_moved < at_r,
        "the body follows r from 2 mm to 3 mm: {at_moved} vs {at_r}"
    );
}

/// **The chamfer twin**: the same picks, the other door, the other
/// node — and a different solid, because the size means a setback
/// rather than a radius.
#[test]
fn the_chamfer_twin_authors_the_other_node_from_the_same_picks() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let mut tools = picked_all(&session, target);

    let op = blend(&tools)
        .chamfer_op(len(BLEND))
        .expect("a tool holding edges commits");
    let chamfer = commit(&mut session, &mut tools, op);

    let Some(Node::Chamfer {
        distance,
        selection,
    }) = session.committed_doc().node(chamfer)
    else {
        panic!("the door minted a chamfer");
    };
    let stored = session
        .committed_doc()
        .selection(*selection)
        .expect("the chamfer reads a selection");
    assert_eq!(
        Some(stored.body.read),
        session.committed_doc().output(target, 0)
    );
    let selection = &stored.names;
    assert_eq!(
        session
            .committed_doc()
            .slot(chamfer, SlotId::ChamferDistance),
        Some(*distance)
    );
    assert_eq!(
        Formula::from(
            session
                .committed_doc()
                .slot_expansion(chamfer, SlotId::ChamferDistance)
                .expect("the distance slot")
        ),
        len(BLEND)
    );
    assert_eq!(*selection, all_edge_names(&session, target));
    // The size lands in the chamfer's OWN slot, which is what makes a
    // reader able to tell what the number means off the node kind.
    assert_eq!(
        session
            .committed_doc()
            .node(chamfer)
            .expect("the node is there")
            .own_slots(),
        vec![SlotId::ChamferDistance]
    );

    // A flat chamfer of setback d removes more than a fillet of radius
    // d does: the fillet keeps the quarter-disc the chamfer cuts flat
    // across. Asserted as an inequality between two authored solids
    // rather than against a recorded number.
    let chamfered = plain_body_volume(&mut session, chamfer, tol);
    let mut twin = session_with_fillet(tol);
    let filleted = plain_body_volume(&mut twin.0, twin.1, tol);
    assert!(
        chamfered < filleted,
        "chamfer {chamfered} vs fillet {filleted}"
    );
}

/// A second session holding the fillet the chamfer row compares
/// against — same box, same set, same size.
fn session_with_fillet(tol: Tol) -> (DocSession, RecipeNodeId) {
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let mut tools = picked_all(&session, target);
    let op = blend(&tools).fillet_op(len(BLEND)).expect("commits");
    let fillet = commit(&mut session, &mut tools, op);
    (session, fillet)
}

/// **The all-edges affordance**: the shipped door's answer, loaded
/// into tool state as an ORDINARY set — the same twelve names twelve
/// clicks would have accumulated, and nothing about the node it
/// commits says where they came from.
#[test]
fn the_all_edges_door_loads_the_set_twelve_clicks_would_have() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();

    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    let loaded = load_all(&mut tools, &session, whole(&session, target));
    assert!(loaded.is_none(), "the box has edges to load: {loaded:?}");
    assert_eq!(blend(&tools).count(), BOX_EDGES);

    // Identical to the picked set, tool state and all — which is the
    // whole claim: "all edges" is materialized once and stored, never
    // a live query the node would have to know about.
    let picked = picked_all(&session, target);
    assert_eq!(blend(&tools), blend(&picked));

    let op = blend(&tools).fillet_op(len(BLEND)).expect("commits");
    let fillet = commit(&mut session, &mut tools, op);
    assert_eq!(
        session.committed_doc().node(fillet),
        session_with_fillet(tol).0.committed_doc().node(fillet),
        "the node is the one the clicks would have authored"
    );
}

/// **The all-edges door loads a pattern member's edges**: a pattern of
/// a box built, as its members did, so a blend on one of its members
/// reads that member's twelve edges rather than refusing the target as
/// having no value. Red if the door asks for one value
/// (`Evaluation::usable`), which a family evaluated once per member is
/// not.
#[test]
fn the_all_edges_door_loads_a_pattern_members_edges() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, [SIDE; 3]);
    let pattern = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(SIDE * 2.0),
            },
        },
    );
    session.pump();
    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    let loaded = load_all(&mut tools, &session, DrawnBody::new(pattern, 1));
    assert!(loaded.is_none(), "the member has edges to load: {loaded:?}");
    assert_eq!(
        blend(&tools).count(),
        BOX_EDGES,
        "one member's twelve edges"
    );
    // The fillet of them is re-picked from them: the member it reads, and
    // the entities by the names the family has for that member's.
    let held = blend(&tools).held_edges().expect("held").names.clone();
    let op = blend(&tools).fillet_op(len(BLEND)).expect("commits");
    let fillet = commit(&mut session, &mut tools, op);
    session.pump();
    let tool = viewer::combine::RepickTool::aimed(
        session.committed_doc(),
        fillet,
        pncad::document::OperandSlot::Selection,
        tol,
    )
    .expect("a fillet's edges re-pick")
    .reading(session.committed_doc(), session.evaluation());
    let opened = tool.edges().and_then(BlendTool::held_edges).expect("held");
    assert_eq!((opened.node, opened.body), (pattern, 1), "the member");
    assert_eq!(opened.names, &held, "and its edges");
    // One edge let go of, the rest are committed.
    let mut rest = held.clone();
    let edge = EdgeSelection {
        name: rest.pop_first().expect("an edge"),
        node: pattern,
        body: 1,
    };
    tools.open_repick(tool);
    let said = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Edge(edge))],
    );
    assert!(said.is_empty(), "{said:?}");
    let tool = tools.repick().expect("open");
    let op = tool
        .op(session.committed_doc(), session.evaluation())
        .expect("eleven edges are held");
    let steps = session.history().len();
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(session.history().len(), steps + 1, "one step");
    session.pump();
    let reads = viewer::combine::RepickTool::aimed(
        session.committed_doc(),
        fillet,
        pncad::document::OperandSlot::Selection,
        tol,
    )
    .expect("a fillet's edges re-pick")
    .reading(session.committed_doc(), session.evaluation());
    let reads = reads.edges().and_then(BlendTool::held_edges).expect("held");
    assert_eq!((reads.node, reads.body, reads.names), (pattern, 1, &rest));
    // The fillet deleted, what it read goes with it.
    let outcome = session.perform(SessionOp::DeleteNode { node: fillet });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
}

/// **A pattern target's stale picks drop, as one body's do.** A member's
/// edges are held; the family is recounted so that member is gone. The
/// pattern built, so the survival step reads its live edges and names
/// the strand, where a step that asked only for one value would see no
/// value and say nothing, holding names no body has.
#[test]
fn a_pattern_targets_lost_member_drops_its_picks() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let body = common::xy_box_in(&mut session, [SIDE; 3]);
    let pattern = session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(SIDE * 2.0),
            },
        },
    );
    session.pump();
    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    let loaded = load_all(&mut tools, &session, DrawnBody::new(pattern, 1));
    assert!(loaded.is_none(), "the member has edges to load: {loaded:?}");
    assert!(
        tools
            .reconcile(session.doc(), session.landed_pair())
            .is_empty(),
        "an untouched pattern drops nothing"
    );

    let recount = common::recount_op(&session, pattern, 1);
    assert!(session.perform(recount).refusal.is_none());
    session.pump();
    let notices = tools.reconcile(session.doc(), session.landed_pair());
    let [ToolNotice::Blend(BlendEvent::EdgesLost { names, kept, .. })] = notices.as_slice() else {
        panic!("expected the lost member's picks dropped, got {notices:?}");
    };
    assert_eq!(names.len(), BOX_EDGES, "the lost member's twelve edges");
    assert_eq!(*kept, 0);
    assert_eq!(blend(&tools).count(), 0, "no name no body has is held");
    assert!(
        blend(&tools).fillet_op(len(BLEND)).is_err(),
        "and nothing is left to commit"
    );
}

/// **A body with no edges loads nothing and says so**, rather than
/// emptying the held set on the way to a refusal.
#[test]
fn the_all_edges_door_refuses_a_target_with_no_edges() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    // A profile: a node with a name table and no body, so no edges.
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![common::rectangle_loop([0.0, 0.0], SIDE, SIDE).into()],
        },
    );
    session.pump();

    let mut tools = picked_all(&session, target);
    let refused = load_all(&mut tools, &session, whole(&session, profile));
    assert_eq!(
        refused,
        Some(BlendEvent::NoEdgesOnTarget {
            target: DrawnBody::new(profile, 0)
        })
    );
    assert_eq!(
        blend(&tools).count(),
        BOX_EDGES,
        "a refused load costs no held edge"
    );
}

/// **One target, and a mis-aimed click costs nothing.** A pick on a
/// second body is refused typed; the eleven good picks stay.
#[test]
fn a_pick_on_another_body_is_refused_and_keeps_the_held_edges() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let first = common::xy_box_in(&mut session, [SIDE; 3]);
    let second = common::xy_box_in(&mut session, [SIDE * 0.5; 3]);
    session.pump();

    let mut tools = picked_all(&session, first);
    let stray = drawn_edges(&session, second)
        .into_iter()
        .next()
        .expect("the second box draws edges");
    let notices = pick(&mut tools, &session, &stray);
    assert_eq!(notices.len(), 1, "the declined pick is reported once");
    let ToolNotice::Blend(BlendEvent::OtherTarget { held, picked }) = &notices[0] else {
        panic!("expected a cross-target refusal, got {notices:?}");
    };
    assert_eq!(
        held.node(),
        common::drawn_node(session.committed_doc(), first)
    );
    assert_eq!(
        picked.node,
        common::drawn_node(session.committed_doc(), second)
    );
    assert!(
        notices[0].to_string().starts_with("blend tool: "),
        "the sentence names its tool: {}",
        notices[0]
    );
    assert_eq!(blend(&tools).count(), BOX_EDGES, "no held edge was lost");
    assert!(!blend(&tools).holds(&stray.name), "and none was gained");

    // The committed node is still the first box's, unchanged by the
    // stray click.
    let op = blend(&tools).fillet_op(len(BLEND)).expect("commits");
    let fillet = commit(&mut session, &mut tools, op);
    assert!(matches!(
        session.committed_doc().node(fillet),
        Some(Node::Fillet { selection, .. })
            if session.committed_doc().output(first, 0)
                == session.committed_doc().selection(*selection).map(|s| s.body.read)
    ));
}

/// **Per-pick add and remove**: picking a held edge again takes it
/// out, and the live count follows.
#[test]
fn picking_a_held_edge_again_removes_it() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let edges = drawn_edges(&session, target);

    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    for edge in &edges[..3] {
        assert!(pick(&mut tools, &session, edge).is_empty());
    }
    assert_eq!(blend(&tools).count(), 3);
    assert!(pick(&mut tools, &session, &edges[1]).is_empty());
    assert_eq!(blend(&tools).count(), 2, "the second pick came back out");
    assert!(!blend(&tools).holds(&edges[1].name));
    assert!(pick(&mut tools, &session, &edges[1]).is_empty());
    assert_eq!(blend(&tools).count(), 3, "and goes back in");
    assert!(blend(&tools).holds(&edges[1].name));
}

/// **The survival step is all-or-nothing.** Losing the target body
/// voids the whole set at once and says how many went; nothing here
/// shrinks a set quietly.
#[test]
fn losing_the_target_voids_the_whole_set_and_says_so() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let mut tools = picked_all(&session, target);

    assert!(
        tools
            .reconcile(session.doc(), session.landed_pair())
            .is_empty(),
        "a live target drops nothing"
    );

    let copy = common::drawn_node(session.committed_doc(), target);
    assert!(
        session
            .perform(SessionOp::DeleteNode { node: target })
            .refusal
            .is_none()
    );
    session.pump();
    let notices = tools.reconcile(session.doc(), session.landed_pair());
    assert_eq!(notices.len(), 1, "one notice for the whole set");
    let ToolNotice::Blend(BlendEvent::TargetLost {
        target: lost,
        node,
        edges,
    }) = &notices[0]
    else {
        panic!("expected a lost target, got {notices:?}");
    };
    assert_eq!(
        lost.node(),
        copy,
        "the picks were on the box, drawn unplaced"
    );
    assert_eq!(
        node.kind(),
        Some("Extrude"),
        "the lost body is said as the document held it when it was picked: {node}",
        node = viewer::nodes::spelled(node)
    );
    assert_eq!(*edges, BOX_EDGES);
    assert_eq!(blend(&tools).count(), 0);
    assert_eq!(blend(&tools).target(), None);
    assert!(
        matches!(
            blend(&tools).fillet_op(len(BLEND)),
            Err(viewer::SeatError::NoEdges {
                role: viewer::EdgeRole::Blended
            })
        ),
        "and a tool holding no edges has no op to commit"
    );
}

/// **A stranded selection refuses on the badge and does NOT shrink**
/// — the ratified #217 semantics, seen from the authoring side.
///
/// The strand is minted the way a stale pick becomes one: a name from
/// a body that is not the target. The TOOL cannot author this — its
/// cross-target rule is exactly what stops it — so the row drives the
/// session door, which is the API the tool is one caller of.
#[test]
fn a_stranded_selection_refuses_typed_rather_than_shrinking() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    let spare = common::xy_box_in(&mut session, [SIDE * 0.5; 3]);
    session.pump();

    let mut selection = all_edge_names(&session, target);
    let stray = all_edge_names(&session, spare)
        .into_iter()
        .next()
        .expect("the spare box has edges");
    selection.push(stray.clone());
    let wanted = selection.len();

    let fillet = session_insert(
        &mut session,
        SessionOp::AddFillet {
            target,
            radius: len(BLEND),
            selection,
        },
    );
    session.pump();

    // The set is stored whole: thirteen names, one of which cannot
    // resolve. Nothing dropped it on the way in.
    let Some(Node::Fillet { selection, .. }) = session.committed_doc().node(fillet) else {
        panic!("a fillet was authored");
    };
    let selection = &session
        .committed_doc()
        .selection(*selection)
        .expect("the fillet reads a selection")
        .names;
    assert_eq!(selection.len(), wanted, "the stranded name is still stored");
    assert!(selection.contains(&stray));

    // And evaluation refuses it, typed, on the node's own badge.
    let eval = session.evaluation().expect("the inline seam landed");
    let error = own_error(eval, fillet).expect("the fillet refuses");
    assert!(
        matches!(error.kind, NodeErrorKind::SelectResolve { .. }),
        "expected a selection-resolve refusal, got {:?}",
        error.kind
    );
    let rows = nodes::rows(
        session.committed_doc(),
        Some(eval),
        &viewer::parts::PartFiles::default(),
    );
    let row = common::row_of(&rows, fillet);
    let RowStatus::Failed { failure, .. } = &row.status else {
        panic!("the authored blend badges FAILED, got {:?}", row.status);
    };
    assert_eq!(
        failure.line,
        error.spoken(session.committed_doc(), eval),
        "the badge is the typed error's own rendering"
    );
}

/// **The kernel's own blend refusal reaches the status badge** from the
/// authored path: a radius the geometry cannot take fails the node,
/// and the row shows the kernel's words unaltered.
#[test]
fn a_blend_the_kernel_refuses_badges_on_the_authored_node() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let mut tools = picked_all(&session, target);

    // A radius the size of the whole cube: the rolling ball does not
    // fit, and the op refuses rather than passing the sharp box
    // through.
    let op = blend(&tools).fillet_op(len(SIDE)).expect("commits");
    let fillet = commit(&mut session, &mut tools, op);
    session.pump();

    let eval = session.evaluation().expect("the inline seam landed");
    let error = own_error(eval, fillet).expect("an over-large fillet refuses");
    assert!(
        matches!(error.kind, NodeErrorKind::Blend { .. }),
        "the kernel's own refusal, carried unaltered: {:?}",
        error.kind
    );
    let rows = nodes::rows(
        session.committed_doc(),
        Some(eval),
        &viewer::parts::PartFiles::default(),
    );
    let row = common::row_of(&rows, fillet);
    assert!(
        matches!(&row.status, RowStatus::Failed { failure, .. } if **failure == error.failure(
            session.committed_doc(),
            pncad::document::Speaker::of(session.committed_doc()).within(eval),
        )),
        "the row draws the typed refusal's own failure value: {:?}",
        row.status
    );
}

/// **An authored blend saves and reloads**, bit for bit — which is
/// also the canonical-form claim's other half: `persist`'s strict door
/// treats a non-canonical selection on the wire as a corrupt file, so
/// a reload that succeeds is a set that was canonical.
#[test]
fn an_authored_blend_saves_and_reloads() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let mut tools = picked_all(&session, target);
    let op = blend(&tools).fillet_op(len(BLEND)).expect("commits");
    let fillet = commit(&mut session, &mut tools, op);
    let volume = plain_body_volume(&mut session, fillet, tol);

    let dir = common::tempdir("gauth5-blend");
    let path = dir.join("blended.pncad");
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
    let reloaded = plain_body_volume(&mut session, fillet, tol);
    assert_eq!(
        volume.to_bits(),
        reloaded.to_bits(),
        "same solid after reload"
    );
}

/// **The door's seat is a BODY**, and a target that is not one refuses
/// typed at the door rather than after the edit lands.
#[test]
fn the_blend_door_refuses_a_target_that_is_not_a_body() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let selection = all_edge_names(&session, target);
    let profile = common::rectangle_in(&mut session, SIDE, SIDE);

    for op in [
        SessionOp::AddFillet {
            target: profile,
            radius: len(BLEND),
            selection: selection.clone(),
        },
        SessionOp::AddChamfer {
            target: profile,
            distance: len(BLEND),
            selection: selection.clone(),
        },
    ] {
        let outcome = session.perform(op);
        assert!(outcome.committed.is_empty(), "nothing was authored");
        assert!(
            matches!(
                &outcome.refusal,
                Some(Refusal::WrongNodeKind {
                    node,
                    wanted: NodeKindWanted::Body,
                    each: None,
                }) if node.id() == profile
            ),
            "expected a body-seat refusal, got {:?}",
            outcome.refusal
        );
    }
}

/// **An empty set has no op at the tool, and refuses at the insert**:
/// a tool holding no edges holds no body, so it authors nothing, and
/// an op that names a body and no edges is the edit door's refusal (a
/// set of edges holds at least one name), forwarded whole — the answer
/// a hand-written recipe gets too.
#[test]
fn an_empty_set_has_no_op_and_refuses_at_the_insert() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();

    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    assert!(
        matches!(
            blend(&tools).fillet_op(len(BLEND)),
            Err(viewer::SeatError::NoEdges {
                role: viewer::EdgeRole::Blended
            })
        ),
        "no fillet op"
    );
    assert!(
        matches!(
            blend(&tools).chamfer_op(len(BLEND)),
            Err(viewer::SeatError::NoEdges {
                role: viewer::EdgeRole::Blended
            })
        ),
        "no chamfer op"
    );

    for op in [
        SessionOp::AddFillet {
            target,
            radius: len(BLEND),
            selection: Vec::new(),
        },
        SessionOp::AddChamfer {
            target,
            distance: len(BLEND),
            selection: Vec::new(),
        },
    ] {
        let outcome = session.perform(op);
        assert!(outcome.committed.is_empty(), "nothing was authored");
        assert!(
            matches!(
                outcome.refusal.as_ref(),
                Some(Refusal::Edit(edit)) if matches!(
                    edit.as_ref(),
                    pncad::document::EditError::SelectionShape {
                        fault: pncad::document::SelectionFault::Count { count: 0, .. },
                        ..
                    }
                )
            ),
            "an empty selection refuses at the insert, got {:?}",
            outcome.refusal
        );
    }
}

/// **The blend tool is one of the modal tools**: it narrows the cursor
/// to edges, it closes whatever was open, and whatever it opens over
/// is closed.
///
/// It no longer asserts that `ToolKind::ALL` contains `Blend`. That
/// line rested on `ALL` being a hand-written list a kind could be
/// missing from; `ALL` is projected from `ToolKind`'s own declaration,
/// so the assertion cannot fail and says nothing.
#[test]
fn the_blend_tool_takes_its_place_among_the_modal_tools() {
    assert_eq!(ToolKind::Blend.pick_kinds(), PickKinds::EdgesOnly);

    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    assert_eq!(tools.pick_kinds(), PickKinds::EdgesOnly);
    for kind in ToolKind::ALL {
        tools.open(kind);
        if matches!(
            kind,
            ToolKind::Repick | ToolKind::RevolveAxis | ToolKind::ScrewAxis
        ) {
            // The re-pick tool opens aimed at a node's slot
            // (`Tools::open_repick`), and the axis tool on a node
            // (`Tools::open_axis`); opened by kind each is nothing, and
            // still closes whatever was open.
            assert_eq!(
                tools.open_kind(),
                None,
                "{kind:?} with no aim opens nothing"
            );
            continue;
        }
        assert_eq!(tools.open_kind(), Some(kind), "one tool open, and it is it");
        assert!(
            ToolKind::ALL
                .into_iter()
                .filter(|&other| other != kind)
                .all(|other| tools.open_kind() != Some(other))
        );
    }
    tools.close();
    assert_eq!(tools.open_kind(), None);
    assert_eq!(tools.pick_kinds(), PickKinds::Any, "the bare cursor's rule");
}

/// **A closed tool takes no picks**, and neither does an open tool of
/// another kind — the one-open rule is what makes the selection stream
/// unambiguous.
#[test]
fn only_the_open_blend_tool_accumulates_edges() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let edge = drawn_edges(&session, target)
        .into_iter()
        .next()
        .expect("the box draws edges");

    let mut tools = Tools::new();
    assert!(pick(&mut tools, &session, &edge).is_empty());
    assert!(tools.blend().is_none(), "nothing open takes nothing");

    tools.open(ToolKind::Blend);
    assert!(pick(&mut tools, &session, &edge).is_empty());
    assert_eq!(blend(&tools).count(), 1);
    // Opening another tool replaces the whole value, picks and all.
    tools.open(ToolKind::Boolean);
    assert!(pick(&mut tools, &session, &edge).is_empty());
    tools.open(ToolKind::Blend);
    assert_eq!(blend(&tools).count(), 0, "a re-opened tool starts over");
}

/// The two kinds' labels — the chrome's radio row read as a value, so
/// the words a user sees are checked without a window.
#[test]
fn the_kind_choice_names_each_kind() {
    assert_eq!(
        BlendKindChoice::ALL,
        [
            (BlendKindChoice::Fillet, "fillet"),
            (BlendKindChoice::Chamfer, "chamfer"),
        ]
    );
    assert_eq!(BlendKindChoice::default(), BlendKindChoice::Fillet);
}

// --- the fix pass -----------------------------------------------------

/// **The all-edges door narrows to the DRAWN body it was asked about.**
///
/// `all_edges` reads one node's name table, and a split's table covers
/// both halves: unnarrowed, the panel counted every edge of both sides
/// while the picture marked one, which is this tool's own one-target
/// rule broken from the inside. The count the panel shows and the set
/// the picture marks are asserted to be the same number here, per body
/// and on a node the commit door would refuse — because the lie was
/// visible long before any commit.
#[test]
fn the_all_edges_door_narrows_to_the_body_it_was_asked_about() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    let plane = common::cut_across(&session, target, SIDE / 2.0);
    let split = session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: target.into(),
            plane,
        },
    );
    // Each half placed by its port: the split took the unplaced box
    // over.
    let doc = session.committed_doc().clone();
    let doc_with_both = {
        let (with_first, first) =
            common::placed_read(&doc, pncad::document::Operand::output(split, 0), tol);
        let (with_both, second) =
            common::placed_read(&with_first, pncad::document::Operand::output(split, 1), tol);
        (with_both, [first, second])
    };
    let (doc, copies) = doc_with_both;
    let mut session = DocSession::inline(doc, tol);
    session.pump();

    // The two halves' reads together hold every edge name of the split;
    // each drawn half has fewer edges than that.
    let node_wide: usize = (0..2)
        .map(|port| {
            let read = session
                .committed_doc()
                .output(split, port)
                .expect("a split's half");
            let eval = session.evaluation().expect("the inline seam landed");
            pncad::select::all_edges(eval, read).len()
        })
        .sum();
    let index = plate_index(&session);
    let mut tools = Tools::new();
    for (half, node) in copies.into_iter().enumerate() {
        let drawn = index.edges_in(node, 0).len();
        assert!(drawn > 0, "the split's half {half} is drawn");
        assert!(
            drawn < node_wide,
            "half {half} draws {drawn} of the split's {node_wide} edge names"
        );
        tools.open(ToolKind::Blend);
        let loaded = load_all(&mut tools, &session, DrawnBody::new(node, 0));
        assert!(loaded.is_none(), "{loaded:?}");
        assert_eq!(
            blend(&tools).count(),
            drawn,
            "the count the panel shows is the set the picture marks"
        );
        assert_eq!(
            blend(&tools).marks().len(),
            drawn,
            "and the marks are that same set"
        );
    }
}

/// **The held set marks exactly the edges it names** — the value claim
/// (`marks`) and the per-frame path (`held_edges`, walked by
/// `HeldEdges::mark`) agree, so the fast one cannot drift from the
/// one the rest of the crate reads.
#[test]
fn a_held_set_marks_exactly_the_edges_it_names() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let index = plate_index(&session);
    let display = DisplayView::none();

    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    assert!(
        blend(&tools).marks().is_empty() && blend(&tools).held_edges().is_none(),
        "a tool holding nothing marks nothing"
    );

    let edges = drawn_edges(&session, target);
    for edge in &edges[..5] {
        assert!(pick(&mut tools, &session, edge).is_empty());
    }
    let tool = blend(&tools);
    let named = tool.marks();
    assert_eq!(named.len(), 5, "five held, five named");
    // The per-name door and the one-pass door produce the same
    // segments, in the index's own edge order either way.
    let mut per_name: Vec<[f32; 3]> = Vec::new();
    for id in index.edges_in(common::drawn_node(session.committed_doc(), target), 0) {
        if let Ok(name) = index.edge_name_of(*id)
            && named.iter().any(|mark| mark.name == *name)
        {
            per_name.extend(viewer::marks::edge_id_segments(&index, &display, *id));
        }
    }
    assert!(!per_name.is_empty(), "five box edges draw segments");
    let held = tool.held_edges().expect("five edges are held");
    assert_eq!(
        held.mark(&index, &display),
        (per_name, None),
        "the same segments, and a box whose every edge is named refuses none"
    );
}

/// **An upstream edit that strands a held edge drops it, loudly.**
///
/// The demonstrated degrade direction: a union of two boxes, every
/// edge of the result held, then one operand MOVED so the two no
/// longer meet the same way. The union node survives — so the
/// deleted-target arm says nothing — but six of the held names are no
/// longer edges of it. Before the fix the panel went on counting
/// thirty and the commit authored a node that refused on arrival.
#[test]
fn an_upstream_edit_that_strands_held_edges_drops_them_and_says_so() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let a = common::xy_box_in(&mut session, [SIDE; 3]);
    let raw_b = common::xy_box_in(&mut session, [SIDE; 3]);
    let home = session.committed_doc().node_space(a).expect("a's space");
    let b = common::moved_in_space(
        &mut session,
        raw_b,
        [SIDE * 0.5, SIDE * 0.25, SIDE * 0.25],
        home,
    );
    let union = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![a.into(), b.into()]),
            relates: Vec::new(),
        },
    );
    session.pump();

    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    assert!(load_all(&mut tools, &session, whole(&session, union)).is_none());
    let held = blend(&tools).count();
    assert!(
        held > BOX_EDGES,
        "an overlapping union has more edges than a box: {held}"
    );
    assert!(
        tools
            .reconcile(session.doc(), session.landed_pair())
            .is_empty(),
        "an untouched document drops nothing"
    );

    // Move the operand clear of the other box: the union still
    // evaluates — nothing is deleted, so the target-lost arm has
    // nothing to say — but the six edges the two solids met along are
    // gone, and six of the held names with them.
    assert!(
        session
            .perform(SessionOp::SetSlot {
                node: b,
                slot: crate::fixture::value_slot(
                    session.committed_doc(),
                    b,
                    pncad::document::Coord::slide(pncad::document::TargetAxis::X),
                ),
                value: viewer::props::SlotValue::of(Dimension::Length, SIDE * 2.0)
                    .expect("a finite length is a value"),
            })
            .refusal
            .is_none()
    );
    session.pump();
    assert!(
        session.committed_doc().node(union).is_some(),
        "the target survived the edit"
    );
    let live = all_edge_names(&session, common::drawn_node(session.committed_doc(), union));
    assert_eq!(
        live.len(),
        BOX_EDGES * 2,
        "two disjoint boxes: no intersection edges left"
    );
    assert!(
        blend(&tools).selection().iter().any(|n| !live.contains(n)),
        "the move stranded held names"
    );

    let notices = tools.reconcile(session.doc(), session.landed_pair());
    assert_eq!(notices.len(), 1, "one notice for the drop: {notices:?}");
    let ToolNotice::Blend(BlendEvent::EdgesLost {
        target,
        names,
        picks,
        kept,
    }) = &notices[0]
    else {
        panic!("expected a strand drop, got {notices:?}");
    };
    assert_eq!(
        target.node(),
        common::drawn_node(session.committed_doc(), union)
    );
    assert!(!names.is_empty());
    assert_eq!(*picks, names.len(), "on a box every pick is one edge");
    assert_eq!(*kept, blend(&tools).count());
    assert_eq!(
        *kept + names.len(),
        held,
        "every held edge is kept or named"
    );
    // And what is still held is exactly what the target still has —
    // so the commit authors a node with no strand in it.
    assert!(
        blend(&tools).selection().iter().all(|n| live.contains(n)),
        "no strand survives the drop"
    );
    assert!(
        notices[0].to_string().starts_with("blend tool: "),
        "{}",
        notices[0]
    );
}

/// **Nothing landed is not "it is gone"**, and a target that failed
/// outright costs no picks: the strand test needs an evaluation with
/// an answer, and a run that has none says nothing rather than
/// emptying the set. Loading all its edges refuses under its
/// standing, not as a body with no edges.
#[test]
fn the_strand_check_is_not_asked_without_an_answer() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let mut tools = picked_all(&session, target);
    // The picture's index from the run in which the target built: a
    // run with a failed placed body indexes nothing.
    let index = plate_index(&session);

    // No landed pair at all.
    assert!(
        tools.reconcile(session.doc(), None).is_empty(),
        "we cannot tell is not it is gone"
    );
    assert_eq!(blend(&tools).count(), BOX_EDGES);

    // A target that FAILS: the extrude's distance goes to zero and the
    // node has no value.
    assert!(
        session
            .perform(SessionOp::SetSlot {
                node: target,
                slot: SlotId::Distance,
                value: viewer::props::SlotValue::of(Dimension::Length, 0.0)
                    .expect("a finite length is a value"),
            })
            .refusal
            .is_none()
    );
    session.pump();
    assert!(
        all_edge_names(&session, target).is_empty(),
        "the failed target names no edges"
    );
    assert!(
        tools
            .reconcile(session.doc(), session.landed_pair())
            .is_empty(),
        "a failed run costs no picks"
    );
    assert_eq!(blend(&tools).count(), BOX_EDGES, "the set is intact");

    // The body the picks were on, drawn unplaced, has no value: the
    // extrude failed.
    let standing = NodeStanding::Failed { node: target };
    let refused = tools
        .edges_mut()
        .expect("the blend tool is open")
        .load_all_edges(
            whole(&session, target),
            session.doc(),
            session.evaluation().expect("the inline seam landed"),
            &index,
        );
    assert_eq!(
        refused,
        Some(BlendEvent::TargetHasNoValue {
            target: whole(&session, target),
            standing
        }),
        "the load says the target's standing"
    );
    assert_eq!(
        refused.map(|event| event.to_string()),
        Some(format!(
            "{} has no edges to select: {}",
            whole(&session, target),
            Said(&standing, Speaker::TAG.about(target)).sentence()
        )),
    );
    assert_eq!(
        blend(&tools).count(),
        BOX_EDGES,
        "a refused load costs no held edge"
    );
}

/// **Un-picking the last edge releases the target**, so the next click
/// may start on any body and the commit door's one sentence is true of
/// the one state.
#[test]
fn an_emptied_set_releases_its_target() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let first = common::xy_box_in(&mut session, [SIDE; 3]);
    let second = common::xy_box_in(&mut session, [SIDE * 0.5; 3]);
    session.pump();
    let one = drawn_edges(&session, first)
        .into_iter()
        .next()
        .expect("edges");
    let other = drawn_edges(&session, second)
        .into_iter()
        .next()
        .expect("edges");

    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    assert!(pick(&mut tools, &session, &one).is_empty());
    assert_eq!(blend(&tools).target(), Some(whole(&session, first)));
    // Un-pick it: the tool is holding nothing, so it is latched to
    // nothing.
    assert!(pick(&mut tools, &session, &one).is_empty());
    assert_eq!(blend(&tools).count(), 0);
    assert_eq!(blend(&tools).target(), None, "an empty set holds no target");
    assert!(
        matches!(
            blend(&tools).fillet_op(len(BLEND)),
            Err(viewer::SeatError::NoEdges {
                role: viewer::EdgeRole::Blended
            })
        ),
        "and no op"
    );
    // And the next click starts wherever the user aims it.
    assert!(pick(&mut tools, &session, &other).is_empty());
    assert_eq!(blend(&tools).target(), Some(whole(&session, second)));
    assert_eq!(blend(&tools).count(), 1);

    // `clear` is the same state by the panel's own door.
    tools.edges_mut().expect("open").clear();
    assert_eq!(blend(&tools).target(), None);
    assert_eq!(blend(&tools).count(), 0);
}

/// **A drawn pick names a body; a graph click does not.** The all-edges
/// affordance's fallback target reads the selection, and answering
/// `body: 0` for a feature would be a guess that reads wrong on
/// exactly the multi-body nodes the narrowing is for.
#[test]
fn only_a_drawn_selection_names_a_body_for_the_all_edges_door() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let index = plate_index(&session);
    let edge = drawn_edges(&session, target)
        .into_iter()
        .next()
        .expect("edges");
    let drawn = common::drawn_node(session.committed_doc(), target);
    let face = index
        .ids_in(drawn, 0)
        .first()
        .and_then(|&id| index.name_of(id).ok())
        .map(|name| FaceSelection {
            name: name.clone(),
            node: drawn,
            body: 0,
        })
        .expect("the box draws named patches");

    assert_eq!(
        DrawnBody::of_selection(&Selection::Edge(edge.clone())),
        Some(whole(&session, target))
    );
    assert_eq!(
        DrawnBody::of_selection(&Selection::Face(face)),
        Some(whole(&session, target))
    );
    assert_eq!(
        DrawnBody::of_selection(&Selection::Node(target)),
        None,
        "a box picked in the graph does not say which body"
    );
    assert_eq!(DrawnBody::of_selection(&Selection::None), None);
}

/// **The freeze sentence the panel shows is true of the node it is
/// about.** It says the set does not grow on an upstream edit, that a
/// removed edge refuses rather than shrinking the stored set, and that
/// a rebind is the one thing that rewrites one — `Node::Fillet`'s
/// three clauses, no wider.
#[test]
fn the_freeze_note_states_the_ratified_semantics_and_no_more() {
    // Not a spelling check: each clause is a claim `Node::Fillet`'s
    // docs make, and the fourth clause the note used to imply — that
    // nothing shrinks a stored selection — is one they do NOT, because
    // a rebind onto an already-selected name shrinks it by one.
    assert!(FREEZE_NOTE.contains("upstream edit that adds an edge does not extend"));
    assert!(FREEZE_NOTE.contains("refuses on the node rather than shrinking it"));
    assert!(
        FREEZE_NOTE.contains("rebind"),
        "the one door that rewrites a stored selection is named: {FREEZE_NOTE}"
    );
    assert!(
        !FREEZE_NOTE.contains("never"),
        "no unqualified never-shrinks claim: {FREEZE_NOTE}"
    );
}

/// A full revolve of a rectangle with one side on the axis: a cylinder
/// whose two cap circles are each one closed edge, its `BandRim`.
fn axis_cylinder(session: &mut DocSession) -> RecipeNodeId {
    let profile = session_insert(
        session,
        SessionOp::AddProfile {
            loops: vec![common::rectangle_loop([0.0, 0.0], SIDE * 0.5, SIDE).into()],
        },
    );
    session_insert(
        session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: common::ang(core::f64::consts::TAU),
        },
    )
}

/// **One click on a drawn circle blends the whole circle.** On a full
/// revolve touching the axis the cap rim is one closed edge, and the
/// picture draws one circle: the index answers the circle as that edge,
/// a click holds it as one pick, a second click drops it, and the fillet
/// one click commits builds a tier-3 valid body.
#[test]
fn a_click_on_a_revolves_rim_blends_the_whole_rim() {
    use pncad::select::RoleSeg;
    let tol = Tol::witness();
    let mut session = session(tol);
    let cylinder = axis_cylinder(&mut session);
    session.pump();
    let index = plate_index(&session);
    let drawn = drawn_edges(&session, cylinder);
    let rim = drawn
        .iter()
        .find(|edge| matches!(edge.name.path.as_slice(), [.., RoleSeg::BandRim(_)]))
        .unwrap_or_else(|| panic!("a cap rim is drawn: {drawn:?}"));
    assert_eq!(
        index.whole_edge(rim),
        Ok(vec![rim.name.clone()]),
        "the drawn circle is one edge"
    );

    let mut tools = Tools::new();
    tools.open(ToolKind::Blend);
    let click = |tools: &mut Tools, edge: &EdgeSelection| {
        tools.feed(
            session.committed_doc(),
            Ok(&index),
            &[SessionOp::Select(Selection::Edge(edge.clone()))],
        )
    };
    assert!(click(&mut tools, rim).is_empty());
    assert_eq!(blend(&tools).count(), 1, "the circle is one pick");
    assert_eq!(
        blend(&tools).selection(),
        vec![rim.name.clone()],
        "the circle's edge is held"
    );
    assert!(click(&mut tools, rim).is_empty());
    assert_eq!(blend(&tools).count(), 0, "un-picking drops the circle");
    assert_eq!(blend(&tools).target(), None);

    assert!(click(&mut tools, rim).is_empty());
    let op = blend(&tools).fillet_op(len(BLEND)).expect("commits");
    let fillet = commit(&mut session, &mut tools, op);
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    if let Some(error) = own_error(eval, fillet) {
        panic!("the one-click rim fillet builds: {:?}", error.kind);
    }
    let radius = SIDE * 0.5;
    let solid = core::f64::consts::PI * radius * radius * SIDE;
    let filleted = plain_body_volume(&mut session, fillet, tol);
    assert!(
        filleted < solid && filleted > 0.95 * solid,
        "a 1 mm fillet round one cap takes a little off the cylinder: {filleted} of {solid}"
    );
}

/// **A live fillet's edges re-pick on its input as it stood, after the
/// insert, and land**: a cube with all twelve edges filleted. At the
/// document's end the cube is not drawn — the fillet took it over — so
/// no edge a person can click is the cube's. With the re-pick tool open
/// on the fillet's selection the picture stands before the fillet
/// (`SessionOp::ShowBefore`), the cube is drawn, and four of its edges
/// picked there are the fillet's selection from then on: one
/// `SetParam`, the solid with more of its corners left square, and the
/// document saves and reloads bit for bit.
///
/// *Breaks if* the picture does not stand before the fillet while the
/// tool is open, or the re-pick writes anything but the selection.
#[test]
fn a_live_fillets_edges_re_pick_on_its_input_as_it_stood() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let target = common::xy_box_in(&mut session, [SIDE; 3]);
    session.pump();
    let mut tools = picked_all(&session, target);
    let op = blend(&tools).fillet_op(len(BLEND)).expect("commits");
    let fillet = commit(&mut session, &mut tools, op);
    let all = plain_body_volume(&mut session, fillet, tol);
    assert!(
        !viewer::world::is_drawn(session.committed_doc(), &session.run_standing(), target),
        "the fillet took the cube over"
    );

    tools.open_repick(
        viewer::combine::RepickTool::aimed(
            session.committed_doc(),
            fillet,
            pncad::document::OperandSlot::Selection,
            session.tol(),
        )
        .expect("a fillet's edges re-pick"),
    );
    common::stand_as_the_tool_does(&mut session, &tools);
    let edges = drawn_edges(&session, target);
    assert_eq!(
        edges.len(),
        BOX_EDGES,
        "standing before the fillet, the cube is drawn"
    );
    let index = plate_index(&session);
    for edge in &edges[..4] {
        assert!(
            pick_on(&mut tools, session.committed_doc(), &index, edge).is_empty(),
            "the edge is held"
        );
    }
    let op = tools
        .repick()
        .expect("the re-pick tool is open")
        .op(session.committed_doc(), session.evaluation())
        .expect("edges are held");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        matches!(
            &outcome.committed[..],
            [pncad::document::DocEdit::SetParam {
                node,
                slot: SlotId::Operand(pncad::document::OperandSlot::Selection),
                ..
            }] if *node == fillet
        ),
        "one write of the fillet's selection: {:?}",
        outcome.committed
    );
    let four = plain_body_volume(&mut session, fillet, tol);
    assert!(
        four > all,
        "four edges rounded leave more material than twelve: {four} vs {all}"
    );
    tools.close();
    common::stand_as_the_tool_does(&mut session, &tools);
    common::saves_and_reloads_bit_for_bit(&mut session, "repick-fillet");
}
