//! Review tests of PR 10098: what the re-pick tool opens on, over reads
//! the corpus has none of.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common::{self, len, session_insert};
use crate::re_pick_holds_its_read::assert_opens_on_what_it_reads;
use pncad::document::{Doc, OperandSlot, RecipeNodeId};
use pncad::geom_core::Tol;
use viewer::combine::RepickTool;
use viewer::session::{DocSession, SessionOp};

const S: f64 = 0.02;

fn session() -> DocSession {
    DocSession::inline(
        Doc::empty_derived("review-10098", Tol::witness()),
        Tol::witness(),
    )
}

fn names(session: &DocSession, node: RecipeNodeId, body: u32) -> Vec<pncad::prelude::StableName> {
    let index = common::plate_index(session);
    index
        .edges_in(node, body)
        .iter()
        .map(|&id| index.edge_name_of(id).expect("named").clone())
        .collect()
}

fn pattern(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
    session_insert(
        session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(S * 2.0),
            },
        },
    )
}

/// A cylinder's fillet of a whole rim, and of every edge.
#[test]
fn a_cylinders_rims() {
    let mut s = session();
    let profile = session_insert(
        &mut s,
        SessionOp::AddProfile {
            loops: vec![common::circle_at([0.0, 0.0], S * 0.5).into()],
        },
    );
    let body = session_insert(
        &mut s,
        SessionOp::AddExtrude {
            profile,
            distance: len(S),
        },
    );
    s.pump();
    let node = common::drawn_node(s.committed_doc(), body);
    let all = names(&s, node, 0);
    session_insert(
        &mut s,
        SessionOp::AddFillet {
            target: body,
            radius: len(0.001),
            selection: all,
        },
    );
    s.pump();
    assert_opens_on_what_it_reads(&s, &["edges"]);
}

/// A shell of one member of a pattern, opening one face and opening none.
#[test]
fn a_members_shell() {
    let mut s = session();
    let body = common::xy_box_in(&mut s, [S; 3]);
    let family = pattern(&mut s, body);
    s.pump();
    let index = common::plate_index(&s);
    let face = common::displayed_face_at(&s, &index, &common::down_at(S * 4.0, 0.0));
    let shell = session_insert(
        &mut s,
        SessionOp::AddShell {
            target: family,
            thickness: len(0.001),
            open: crate::common::flat(vec![face.name.clone()]),
        },
    );
    s.pump();
    let tool = RepickTool::aimed(s.committed_doc(), shell, OperandSlot::Open, s.tol())
        .expect("aimed")
        .reading(s.committed_doc(), s.evaluation());
    assert_eq!(
        tool.faces().expect("faces").picks(),
        std::slice::from_ref(&face)
    );
}

/// **A selection a person named is held as any other**, with nothing to
/// commit.
#[test]
fn a_named_selection_is_held() {
    let mut s = session();
    let body = common::xy_box_in(&mut s, [S; 3]);
    s.pump();
    let node = common::drawn_node(s.committed_doc(), body);
    let edges = names(&s, node, 0);
    let fillet = session_insert(
        &mut s,
        SessionOp::AddFillet {
            target: body,
            radius: len(0.001),
            selection: vec![edges[0].clone()],
        },
    );
    let var = (s.committed_doc().node(fillet).expect("the fillet"))
        .operand_rows()
        .into_iter()
        .find_map(|(at, var)| (at == OperandSlot::Selection).then_some(var))
        .expect("its selection");
    let out = s.perform(SessionOp::RenameVar {
        var,
        name: Some(pncad::document::VarName::new("rim").expect("a name")),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    s.pump();
    let tool = RepickTool::aimed(s.committed_doc(), fillet, OperandSlot::Selection, s.tol())
        .expect("aimed")
        .reading(s.committed_doc(), s.evaluation());
    assert_eq!(
        tool.op(s.committed_doc(), s.evaluation()),
        Err(viewer::seats::SeatError::AsRead)
    );
    assert_eq!(tool.edges().expect("edges").count(), 1);
}

/// **Edges of a body a boolean made are held** (a mirror's union), and so
/// is the mirror's own body; its plane, moved off a face, is not.
#[test]
fn a_unions_edges_and_a_mirrors_body_are_held() {
    let mut s = session();
    let body = common::xy_box_in(&mut s, [S; 3]);
    let plane = common::cut_across(&s, body, S);
    let mirror = session_insert(
        &mut s,
        SessionOp::AddMirror {
            body: body.into(),
            plane,
        },
    );
    s.pump();
    let index = common::plate_index(&s);
    let (node, at) = (index.parts().iter())
        .map(|part| (part.node(), part.body()))
        .next()
        .expect("a part");
    let edges = names(&s, node, at);
    let fillet = session_insert(
        &mut s,
        SessionOp::AddFillet {
            target: node,
            radius: len(0.001),
            selection: vec![edges[0].clone(), edges[3].clone()],
        },
    );
    s.pump();
    let opened = |node, slot| {
        RepickTool::aimed(s.committed_doc(), node, slot, s.tol())
            .expect("aimed")
            .reading(s.committed_doc(), s.evaluation())
    };
    let reads = |node, slot| opened(node, slot).reads(s.committed_doc(), s.evaluation());
    let tool = opened(fillet, OperandSlot::Selection);
    assert_eq!(tool.edges().expect("edges").count(), 2);
    assert!(reads(mirror, OperandSlot::Body).is_some());
    assert!(reads(mirror, OperandSlot::Plane).is_none());
}

/// **A circle's several arcs come back as one pick**: a click on one arc
/// lets go of them all, and the other rim stays.
#[test]
fn a_rim_of_arcs_is_let_go_of_whole() {
    use viewer::session::{EdgeSelection, Selection};
    let mut s = session();
    let profile = session_insert(
        &mut s,
        SessionOp::AddProfile {
            loops: vec![common::circle_at([0.0, 0.0], S * 0.5).into()],
        },
    );
    let body = session_insert(
        &mut s,
        SessionOp::AddExtrude {
            profile,
            distance: len(S),
        },
    );
    s.pump();
    let node = common::drawn_node(s.committed_doc(), body);
    let index = common::plate_index(&s);
    let rims: Vec<_> = names(&s, node, 0)
        .into_iter()
        .filter(|name| {
            let edge = EdgeSelection {
                name: name.clone(),
                node,
                body: 0,
            };
            index.whole_edge(&edge).is_ok_and(|whole| whole.len() > 1)
        })
        .collect();
    assert_eq!(rims.len(), 4, "the premise: two rims of two arcs");
    let fillet = session_insert(
        &mut s,
        SessionOp::AddFillet {
            target: body,
            radius: len(0.001),
            selection: rims.clone(),
        },
    );
    s.pump();
    let mut tools = viewer::tools::Tools::new();
    tools.open_repick(
        RepickTool::aimed(s.committed_doc(), fillet, OperandSlot::Selection, s.tol())
            .expect("aimed")
            .reading(s.committed_doc(), s.evaluation()),
    );
    let said = tools.feed(
        s.committed_doc(),
        Ok(&index),
        &[SessionOp::Select(Selection::Edge(EdgeSelection {
            name: rims[0].clone(),
            node,
            body: 0,
        }))],
    );
    let left = tools.edges().expect("edges").selection();
    assert_eq!(
        (said.len(), left.len()),
        (0, 2),
        "one whole rim is left: {said:?}"
    );
}
