//! **Review rows for the pick on a placed group's piece and the two ways
//! out of a mate held between two spaces** (`group_pick.rs`), over
//! ordinary bodies.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![allow(clippy::print_stdout)]

use std::collections::BTreeSet;

use crate::common;
use pncad::document::{
    Bodies, BodyRead, Doc, Node, Operand, ProfileProgram, RecipeNodeId, VarId, VarKind,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::placement::PlacementEditor;
use viewer::session::{BooleanSpec, DocSession, FaceSelection, Relating, SessionOp};
use viewer::tools::{ToolKind, Tools};
use viewer::tree::RowStatus;
use viewer::world::Picture;

const SMALL: [f64; 3] = [0.02, 0.03, 0.01];
const WIDE: [f64; 3] = [0.04, 0.05, 0.005];

fn empty(label: &str, tol: Tol) -> DocSession {
    let mut session = common::inline_without_door(Doc::empty_derived(label, tol), tol);
    session.pump();
    session
}
fn over(doc: Doc<ProfileProgram>, tol: Tol) -> DocSession {
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    session
}
fn placed_into(
    doc: &Doc<ProfileProgram>,
    body: RecipeNodeId,
    into: VarId,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    common::inserted(
        doc,
        Node::place(
            BodyRead::plain(Operand::Node(body)),
            Operand::Var(into),
            pncad::document::stand().bundle(),
        ),
        tol,
    )
}
fn group_of(
    doc: &Doc<ProfileProgram>,
    members: &[RecipeNodeId],
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let members = members
        .iter()
        .map(|&b| BodyRead::plain(Operand::Node(b)))
        .collect();
    common::inserted(
        doc,
        Node::Assemble {
            members: Bodies::spelled(members),
        },
        tol,
    )
}
fn drawn(session: &DocSession) -> Vec<RecipeNodeId> {
    Picture::showing(
        session.committed_doc(),
        &session.run_standing(),
        &session.display().picture_shown(),
    )
    .nodes()
}
fn says(session: &DocSession, node: RecipeNodeId) -> String {
    viewer::tree::spelled(&session.committed_doc().spoken(node))
}
fn reds(session: &DocSession) -> BTreeSet<String> {
    session
        .tree_rows()
        .iter()
        .filter(|r| !matches!(r.status, RowStatus::Ok))
        .map(|r| {
            format!("{} {:?}", viewer::tree::spelled(&r.spoken), r.status)
                .chars()
                .take(220)
                .collect()
        })
        .collect()
}
fn left_in(session: &DocSession, space: VarId) -> Vec<String> {
    let doc = session.committed_doc();
    drawn(session)
        .into_iter()
        .filter(|&node| doc.node_space(node) == Some(space))
        .map(|node| says(session, node))
        .collect()
}
fn label(session: &mut DocSession, node: RecipeNodeId, text: &str) {
    let label = Some(pncad::document::Label::new(text).expect("a label"));
    assert!(
        session
            .perform(SessionOp::SetLabel { node, label })
            .refusal
            .is_none()
    );
    session.pump();
}
fn cap(body: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![RoleSeg::Cap(end)],
    }
}
fn face(node: RecipeNodeId, name: StableName) -> FaceSelection {
    FaceSelection {
        name,
        node,
        body: 0,
    }
}
#[allow(clippy::result_large_err)]
fn offered(session: &DocSession, tool: &mut PlacementEditor) -> Option<SessionOp> {
    let (doc, ev) = session.landed_pair().expect("landed");
    tool.offer(doc, ev, session.tol(), |op| session.bundle_door(op))
}
fn world_place(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
    common::placed_by(
        session,
        SessionOp::Place {
            body: body.into(),
            target: Operand::Var(VarId::WORLD),
            name: None,
        },
    )
}
fn editing(session: &DocSession, placement: RecipeNodeId) -> Tools {
    let mut tools = Tools::new();
    tools.open(ToolKind::Place);
    tools
        .placement_mut()
        .expect("open")
        .placed(session.committed_doc(), placement);
    tools
}
fn picks(session: &DocSession, tools: &mut Tools, on: FaceSelection, to: FaceSelection) {
    let editor = tools.placement_mut().expect("open");
    editor.add_mate(VarKind::Plane);
    assert!(editor.pick(session.doc(), on).is_none());
    assert!(editor.pick(session.doc(), to).is_none());
    let row = editor.rows().len() - 1;
    editor.set_sense(row, false);
}
fn relating(session: &DocSession, tools: &Tools) -> Relating {
    session
        .relating(tools.placement().expect("open"))
        .as_deref()
        .cloned()
        .unwrap_or_default()
}
/// The panel's own frames: offer, perform, answer, until nothing more is offered.
fn run_out(session: &mut DocSession, tools: &mut Tools) -> usize {
    let mut steps = 0;
    while let Some(op) = offered(session, tools.placement_mut().expect("open")) {
        let out = session.perform(op.clone());
        session.pump();
        let _ = tools.answered(
            &op,
            out.made,
            out.refusal.is_none(),
            session.committed_doc(),
        );
        steps += 1;
        assert!(steps < 6, "it settles");
    }
    steps
}
/// **The second offer lands on every ordinary body it is drawn for**: an
/// extrude, a fillet, and a body a union or an unplaced `⊔` reads. One history state, nothing
/// held or red, the words name what the space left draws, and one undo
/// puts the document back.
#[test]
fn the_second_offer_lands_on_ordinary_bodies() {
    let tol = Tol::witness();
    for kind in ["extrude", "fillet", "union", "group", "split"] {
        let mut s = empty("review-here", tol);
        let small = common::xy_box_in(&mut s, SMALL);
        let wide = common::xy_box_in(&mut s, [0.04, 0.05, 0.02]);
        s.pump();
        let space = s.committed_doc().node_space(wide).expect("a space");
        let mut to = (wide, 0);
        match kind {
            "fillet" => {
                let edge =
                    pncad::select::all_edges(s.evaluation().expect("landed"), wide)[0].clone();
                let radius = common::len(0.002);
                to.0 = common::session_insert(
                    &mut s,
                    SessionOp::AddFillet {
                        target: wide,
                        radius,
                        selection: vec![edge],
                    },
                );
            }
            "split" => {
                let plane = common::cut_across(&s, wide, 0.01);
                to = (
                    common::session_insert(
                        &mut s,
                        SessionOp::AddSplit {
                            target: wide.into(),
                            plane,
                        },
                    ),
                    1,
                );
            }
            "group" => {
                let (doc, _) = group_of(s.committed_doc(), &[wide], tol);
                s = over(doc, tol);
            }
            "union" => {
                let peg = common::xy_box_in(&mut s, SMALL);
                s.pump();
                let (doc, peg) = placed_into(s.committed_doc(), peg, space, tol);
                s = over(doc, tol);
                common::session_insert(
                    &mut s,
                    SessionOp::AddBoolean {
                        spec: BooleanSpec::Union(vec![wide.into(), peg.into()]),
                    },
                );
            }
            _ => {}
        }
        s.pump();
        let placed = world_place(&mut s, small);
        // The first face of it that makes a mate which lands.
        let ev = s.evaluation().expect("landed");
        // A split's halves carry the names of the body it cut.
        let named = if kind == "split" { wide } else { to.0 };
        let names = pncad::select::all_faces(ev, named);
        let found = names.into_iter().find_map(|name| {
            let mut tools = editing(&s, placed);
            let pick = FaceSelection {
                name,
                node: to.0,
                body: to.1,
            };
            picks(&s, &mut tools, face(placed, cap(small, CapEnd::End)), pick);
            Some((relating(&s, &tools).here?, tools))
        });
        let (here, mut tools) = found.unwrap_or_else(|| panic!("{kind}: the second offer"));
        let before = s.committed_doc().clone();
        let states = s.history().len();
        tools.placement_mut().expect("open").land(here.op.clone());
        let out = s.perform(here.op.clone());
        assert!(out.refusal.is_none(), "{kind}: {:?}", out.refusal);
        s.pump();
        let _ = tools.answered(&here.op, out.made, true, s.committed_doc());
        assert_eq!(run_out(&mut s, &mut tools), 0, "{kind}: one press is all");
        assert_eq!(s.history().len(), states + 1, "{kind}");
        let editor = tools.placement().expect("open");
        assert!(
            !editor.holds_changes() && editor.pending().is_none(),
            "{kind}"
        );
        assert_eq!(reds(&s), BTreeSet::new(), "{kind}");
        let left = left_in(&s, space);
        if left.is_empty() {
            assert!(
                here.leaves.starts_with("leaves nothing in "),
                "{kind}: {}",
                here.leaves
            );
        }
        for body in &left {
            assert!(
                here.leaves.contains(body.as_str()),
                "{kind}: {} / {left:?}",
                here.leaves
            );
        }
        assert!(s.perform(SessionOp::Undo).refusal.is_none());
        assert!(s.committed_doc().bit_eq(&before), "{kind}: one undo");
    }
}

/// The small box placed in the wide one's space, their `⊔` placed into the
/// world. Answers the session, the member, the wide box and the copy.
fn grouped(
    tol: Tol,
) -> (
    DocSession,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
) {
    let mut s = empty("review-group", tol);
    let small = common::xy_box_in(&mut s, SMALL);
    let wide = common::xy_box_in(&mut s, WIDE);
    s.pump();
    let space = s.committed_doc().node_space(wide).expect("a space");
    let (doc, member) = placed_into(s.committed_doc(), small, space, tol);
    let (doc, group) = group_of(&doc, &[member, wide], tol);
    let (doc, placed) = placed_into(&doc, group, VarId::WORLD, tol);
    (over(doc, tol), small, member, wide, placed)
}

/// **"Into" names what the space left still draws, where it breaks a
/// reader**: the member of a placed `⊔`, taken into the world to meet a
/// post there. The `⊔` then has no value, so the wide box it read stands
/// alone in the space the member left.
///
/// *Red at the head reviewed*: the words are read under the standing of the run
/// before the press, in which the `⊔` still draws the wide box.
#[test]
fn into_names_the_bodies_a_broken_reader_gives_back() {
    let tol = Tol::witness();
    let (mut s, small, member, wide, _) = grouped(tol);
    let post = common::xy_box_in(&mut s, WIDE);
    s.pump();
    let post_placed = world_place(&mut s, post);
    label(&mut s, wide, "plate");
    let space = s.committed_doc().node_space(member).expect("a space");
    let mut tools = editing(&s, member);
    common::stand_as_the_tool_does(&mut s, &tools);
    picks(
        &s,
        &mut tools,
        face(member, cap(small, CapEnd::End)),
        face(post_placed, cap(post, CapEnd::End)),
    );
    let said = relating(&s, &tools)
        .into
        .get(&VarId::WORLD)
        .cloned()
        .expect("into the world is offered");
    tools
        .placement_mut()
        .expect("open")
        .retarget_into(VarId::WORLD);
    run_out(&mut s, &mut tools);
    tools.close();
    common::stand_as_the_tool_does(&mut s, &tools);
    let left = left_in(&s, space);
    assert!(
        left.iter().any(|body| body.contains("plate")),
        "the premise: {left:?}"
    );
    assert!(
        said.split(" in ")
            .next()
            .is_some_and(|bodies| bodies.contains("plate")),
        "{left:?} stays there, and the words are: {said}"
    );
}

/// **"Into" is drawn only where one press brings the pair together.** Two
/// held rows, the second repeating the first: the target change lands and
/// the mates are held still, now for another reason.
///
/// *Red at the head reviewed*: `left_by_into` tries the target alone.
#[test]
fn into_is_not_offered_where_the_mate_stays_held() {
    let tol = Tol::witness();
    let mut s = empty("review-into", tol);
    let small = common::xy_box_in(&mut s, SMALL);
    let wide = common::xy_box_in(&mut s, WIDE);
    s.pump();
    let placed = world_place(&mut s, small);
    let mut tools = editing(&s, placed);
    for end in [CapEnd::End, CapEnd::Start] {
        picks(
            &s,
            &mut tools,
            face(placed, cap(small, end)),
            face(wide, cap(wide, end)),
        );
    }
    let space = s.committed_doc().node_space(wide).expect("a space");
    if !relating(&s, &tools).into.contains_key(&space) {
        return;
    }
    tools.placement_mut().expect("open").retarget_into(space);
    run_out(&mut s, &mut tools);
    let editor = tools.placement().expect("open");
    assert!(
        !editor.holds_changes(),
        "pressed, and still held: {:?}",
        editor.pending()
    );
}

/// **A member two placed groups read is drawn while its editor is open.**
///
/// *Red at the head reviewed*: the picture stands before the first group,
/// and the second still takes the member over.
#[test]
fn a_member_of_two_placed_groups_is_drawn_while_it_is_edited() {
    let tol = Tol::witness();
    let (s, _, member, _, _) = grouped(tol);
    let (doc, second) = group_of(s.committed_doc(), &[member], tol);
    let (doc, second) = placed_into(&doc, second, VarId::WORLD, tol);
    let mut s = over(doc, tol);
    let tools = editing(&s, member);
    common::stand_as_the_tool_does(&mut s, &tools);
    let drawn = drawn(&s);
    assert!(
        drawn.contains(&member),
        "the member edited is on screen: {drawn:?}"
    );
    assert!(
        !drawn.contains(&second),
        "and no group it is in, which a pick would read: {drawn:?}"
    );
}

/// **No pick seats what reads the group the member is in**: a datum mated
/// to the group's copy, picked in the graph, as the picture leaves it out.
///
/// *Red at the head reviewed*: the datum is seated, and "into the world"
/// is offered for it, which takes the member out of the group and still
/// cannot land the mate.
#[test]
fn a_datum_on_the_group_is_no_far_side_of_its_member() {
    let tol = Tol::witness();
    let (mut s, small, member, _, placed) = grouped(tol);
    let datum = s
        .perform(SessionOp::AddDatum {
            space: VarId::WORLD,
        })
        .made
        .expect("a datum");
    s.pump();
    let mut tools = editing(&s, datum);
    let name = pncad::select::all_faces(s.evaluation().expect("landed"), placed)
        .into_iter()
        .next()
        .expect("a face");
    let editor = tools.placement_mut().expect("open");
    editor.add_mate(VarKind::Plane);
    assert!(editor.pick(s.doc(), face(placed, name)).is_none());
    assert_eq!(
        run_out(&mut s, &mut tools),
        1,
        "the premise: the datum reads the group"
    );
    let mut tools = editing(&s, member);
    common::stand_as_the_tool_does(&mut s, &tools);
    let editor = tools.placement_mut().expect("open");
    editor.add_mate(VarKind::Plane);
    assert!(
        editor
            .pick(s.doc(), face(member, cap(small, CapEnd::End)))
            .is_none()
    );
    let said = editor.pick_node(s.committed_doc(), datum);
    let offers = relating(&s, &tools);
    assert!(said.is_some(), "the pick is declined");
    assert_eq!(
        offers,
        Relating::default(),
        "and no press is offered for it"
    );
}

/// What one held pick costs on each corpus document that has mates.
#[test]
#[ignore = "a measurement: prints, asserts nothing of the time"]
fn what_a_held_pick_costs() {
    let tol = Tol::witness();
    let mut docs: Vec<_> = crate::corpus::documents()
        .into_iter()
        .filter(|c| !common::mates_in(&c.doc).is_empty())
        .collect();
    docs.sort_by_key(|c| std::cmp::Reverse(c.doc.ids().len()));
    for c in docs.into_iter().take(4) {
        let ids = c.doc.ids().len();
        let mut s = over(c.doc, tol);
        let base = std::time::Instant::now();
        let _: pncad::document::Evaluation<f64> = pncad::document::evaluate(
            s.committed_doc(),
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            tol,
        );
        let base = base.elapsed();
        let small = common::xy_box_in(&mut s, SMALL);
        let wide = common::xy_box_in(&mut s, WIDE);
        s.pump();
        let p = world_place(&mut s, small);
        let mut t = editing(&s, p);
        picks(
            &s,
            &mut t,
            face(p, cap(small, CapEnd::End)),
            face(wide, cap(wide, CapEnd::End)),
        );
        let door = std::time::Instant::now();
        assert!(offered(&s, t.placement_mut().expect("open")).is_none());
        let door = door.elapsed();
        let first = std::time::Instant::now();
        let r = relating(&s, &t);
        let first = first.elapsed();
        let again = std::time::Instant::now();
        for _ in 0..100 {
            relating(&s, &t);
        }
        println!(
            "{} {ids} nodes: one evaluation {base:?}; the held offer (as on main) {door:?}; relating {first:?}; 100 more {:?}; both {}",
            c.name,
            again.elapsed(),
            r.into.len() == 1 && r.here.is_some()
        );
    }
}
