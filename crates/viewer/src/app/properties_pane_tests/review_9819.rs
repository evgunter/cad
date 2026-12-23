//! **Review rows, through the real app**: the two ways out of a held mate
//! under a resting pointer, and what a person sees as a member's
//! placement opens.

use super::*;
use crate::test_support::{inserted, len};
use pncad::document::{BodyRead, Doc, Operand, ProfileProgram, VarId};
use std::sync::atomic::Ordering;

fn place(body: RecipeNodeId, into: VarId) -> pncad::document::AuthoredNode {
    Node::place(
        BodyRead::plain(Operand::Node(body)),
        Operand::Var(into),
        pncad::document::stand().bundle(),
    )
}
fn group(members: &[RecipeNodeId]) -> pncad::document::AuthoredNode {
    Node::Assemble {
        members: pncad::document::Bodies::spelled(
            members
                .iter()
                .map(|&b| BodyRead::plain(Operand::Node(b)))
                .collect(),
        ),
    }
}
fn gated_on(doc: Doc<ProfileProgram>) -> (Driven, std::sync::Arc<std::sync::atomic::AtomicBool>) {
    let open = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let gate = std::sync::Arc::clone(&open);
    let driven = Driven::with_seams(Vec::new(), |app| {
        app.session = crate::session::DocSession::new(
            doc,
            pncad::tolerance::witness(),
            Box::new(Gated {
                inner: crate::evalseam::InlineEvaluator::new(),
                open: gate,
            }),
        );
    });
    (driven, open)
}
/// The tube in the world, its axis on the elbow's, held: Ev's case.
fn held() -> (
    Driven,
    std::sync::Arc<std::sync::atomic::AtomicBool>,
    RecipeNodeId,
    RecipeNodeId,
) {
    let (session, tube, elbow) = tube_and_elbow();
    let (mut driven, gate) = gated_on(session.committed_doc().clone());
    driven.quiet();
    driven.app.tools.open(crate::tools::ToolKind::Place);
    driven.perform(SessionOp::Place {
        body: tube.into(),
        target: Operand::Var(VarId::WORLD),
        name: None,
    });
    let placed = driven.app.session.committed_doc().placements()[0];
    driven
        .app
        .tools
        .placement_mut()
        .expect("open")
        .add_mate(pncad::document::VarKind::Axis);
    let on = rim_of(&driven, tube, placed);
    driven.select(on);
    let to = rim_of(&driven, elbow, elbow);
    driven.select(to);
    (driven, gate, placed, elbow)
}
fn under(painted: &[(String, egui::Rect)], at: egui::Pos2) -> Vec<String> {
    painted
        .iter()
        .filter(|(_, r)| r.expand(3.0).contains(at))
        .map(|(t, _)| t.clone())
        .collect()
}
/// The tube in the elbow's space, their group, placed (twice nested when `deep`).
fn grouped(
    deep: bool,
    at: f64,
) -> (
    Doc<ProfileProgram>,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
) {
    grouped_at(deep, at, 0.0)
}
/// [`grouped`], the copy turned about the target's Z by `turn` as well.
fn grouped_at(
    deep: bool,
    at: f64,
    turn: f64,
) -> (
    Doc<ProfileProgram>,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
) {
    let tol = pncad::tolerance::witness();
    let (session, tube, elbow) = tube_and_elbow();
    let doc = session.committed_doc();
    let elbows = doc.node_space(elbow).expect("a space");
    let (doc, member) = inserted(doc, place(tube, elbows), tol);
    let (mut doc, g) = inserted(&doc, group(&[member, elbow]), tol);
    let mut top = g;
    if deep {
        let (d, space) = inserted(&doc, Node::Space, tol);
        let space = d.output(space, 0).expect("a space");
        let (d, level) = inserted(&d, place(g, space), tol);
        let (d, outer) = inserted(&d, group(&[level]), tol);
        doc = d;
        top = outer;
    }
    let mut bundle = pncad::document::stand().bundle();
    for c in &mut bundle {
        if let pncad::document::ConstraintKind::Value(v) = &mut c.kind {
            use pncad::document::{Coord, TargetAxis};
            match v.coord {
                Coord::Slide(Some(TargetAxis::X)) => v.by = len(at),
                Coord::Spin(Some(TargetAxis::Z)) => v.by = crate::test_support::ang(turn),
                _ => {}
            }
        }
    }
    let (doc, placed) = inserted(
        &doc,
        Node::place(
            BodyRead::plain(Operand::Node(top)),
            Operand::Var(VarId::WORLD),
            bundle,
        ),
        tol,
    );
    (doc, tube, elbow, member, g, placed)
}
fn piece(driven: &Driven, placed: RecipeNodeId, member: RecipeNodeId) -> Selection {
    let (doc, ev) = driven.app.session.landed_pair().expect("landed");
    let name = pncad::select::all_faces(ev, placed)
        .into_iter()
        .find(|n| crate::world::placements_through(doc, placed, Some(n)).first() == Some(&member))
        .expect("a face of the member");
    Selection::Face(crate::session::FaceSelection {
        name,
        node: placed,
        body: 0,
    })
}

/// **A run landing moves nothing under a pointer resting on an offer**:
/// the elbow renamed, its run held back, then landed.
///
/// *Red at the head reviewed*: the offers leave while the run is out, the
/// `copy of` row's link comes up under the pointer resting on "Into", and
/// stays there once they are back.
#[test]
fn an_offer_under_the_pointer_stays_through_a_solve() {
    for which in ["Into ", "Place Hollow"] {
        let (mut driven, gate, _, elbow) = held();
        let painted = driven.quiet();
        let at = painted
            .iter()
            .find(|(run, _)| run.starts_with(which))
            .expect("offered")
            .1
            .center();
        let mut seen = vec![under(&driven.hovered(at), at)];
        gate.store(false, Ordering::SeqCst);
        driven.app.perform_batch(vec![SessionOp::SetLabel {
            node: elbow,
            label: label("bend"),
        }]);
        for _ in 0..3 {
            seen.push(under(
                &driven.frame(vec![egui::Event::PointerMoved(at)]),
                at,
            ));
        }
        gate.store(true, Ordering::SeqCst);
        driven.settled(quiescent, Some(at));
        for _ in 0..3 {
            seen.push(under(&driven.hovered(at), at));
        }
        for runs in &seen {
            assert!(
                runs.iter()
                    .all(|run| run.starts_with(which) || run.starts_with("Place bend")),
                "resting on {which:?}, the pointer was on: {seen:?}"
            );
        }
        assert!(
            !seen.last().expect("frames").is_empty(),
            "back under the pointer: {which:?}: {seen:?}"
        );
    }
}

/// **Each placement a piece offers is said apart from the others**: a
/// member of a `⊔` placed in a space whose `⊔` the world places.
///
/// *Red at the head reviewed*: two buttons read "edit placement of
/// Assemble", one moving the inner group and one the outer.
#[test]
fn a_nested_pieces_buttons_read_apart() {
    let (doc, _, _, member, _, placed) = grouped(true, 0.0);
    let mut driven = Driven::with_seams(Vec::new(), |app| {
        app.session = crate::session::DocSession::inline(doc, pncad::tolerance::witness());
        app.session.pump();
    });
    let pick = piece(&driven, placed, member);
    driven.select(pick);
    let painted = driven.quiet();
    let runs: Vec<&String> = painted
        .iter()
        .map(|(run, _)| run)
        .filter(|run| run.starts_with(crate::pane::properties::EDIT_PLACEMENT))
        .collect();
    assert_eq!(runs.len(), 3, "{runs:?}");
    let apart: std::collections::BTreeSet<_> = runs.iter().collect();
    assert_eq!(apart.len(), runs.len(), "{runs:?}");
}

/// **Opening a member's placement keeps the member in view.** The group
/// stands 0.3 m from the world's origin, and the window is framed on it.
///
/// *Red at the head reviewed*: the member is drawn in its own space, at
/// that space's origin, and the camera stays on the group: the viewport
/// is empty.
#[test]
fn a_member_opened_from_its_group_is_in_view() {
    let (doc, _, _, member, _, placed) = grouped(false, 0.3);
    let mut driven = Driven::with_seams(Vec::new(), |app| {
        app.session = crate::session::DocSession::inline(doc, pncad::tolerance::witness());
        app.session.pump();
    });
    let pick = piece(&driven, placed, member);
    driven.select(pick);
    let framed = driven.app.scene.bounds().expect("the group is drawn");
    driven.app.camera = crate::camera::Camera::framing(Some(framed), 1.0)
        .and_then(|camera| camera.fitted(Some(framed), 1.0))
        .expect("a camera on the group");
    let in_view = |driven: &Driven| {
        let b = driven.app.scene.bounds().expect("drawn");
        let mid = |a: f64, b: f64| (a + b) / 2.0;
        let centre = pncad::geom_core::Point3::new(
            mid(b.min_x, b.max_x),
            mid(b.min_y, b.max_y),
            mid(b.min_z, b.max_z),
        );
        let at = driven.app.camera.project(centre, 1.0).expect("projects");
        at.is_some_and(|[x, y, _]| x.abs() < 1.0 && y.abs() < 1.0)
    };
    assert!(in_view(&driven), "the premise: the group is framed");
    let painted = driven.quiet();
    let own = painted
        .iter()
        .find(|(run, _)| run.starts_with("edit placement of Extrude"))
        .expect("the member's own")
        .1
        .center();
    driven.click_at(own);
    driven.quiet();
    assert!(
        driven
            .app
            .tools
            .placement()
            .is_some_and(|tool| tool.door().is_some()),
        "the premise: it opened"
    );
    assert!(
        in_view(&driven),
        "what is drawn is off the screen: {:?}",
        driven.app.scene.bounds()
    );
}

/// **The steps said where neither press lands can be taken.** The tube is
/// mated in the world already, and its second mate is picked on a body
/// with no copy there.
///
/// *Red at the head reviewed*: "pick it again in the world", where the
/// body does not stand.
#[test]
fn the_steps_said_name_a_body_that_is_there() {
    let (mut driven, _, placed, elbow) = held();
    let painted = driven.quiet();
    let place = painted
        .iter()
        .find(|(run, _)| run.starts_with("Place Hollow"))
        .expect("offered")
        .0
        .clone();
    driven.click(&place);
    driven.quiet();
    let ring = driven
        .app
        .session
        .perform(SessionOp::AddHollowTube {
            major_radius: len(0.03),
            window: pncad::document::TubeWindow::Full,
            minor_radius: len(0.005),
            wall: len(0.001),
        })
        .made
        .expect("a ring");
    driven.app.session.pump();
    driven
        .app
        .tools
        .placement_mut()
        .expect("open")
        .add_mate(pncad::document::VarKind::Axis);
    let tube = crate::world::original_of(driven.app.session.committed_doc(), placed);
    let on = rim_of(&driven, tube, placed);
    driven.select(on);
    let name = pncad::select::all_edges(driven.app.session.evaluation().expect("landed"), ring)
        .into_iter()
        .next()
        .expect("an edge");
    driven.select(Selection::Edge(crate::session::EdgeSelection {
        name,
        node: ring,
        body: 0,
    }));
    let painted = driven.quiet();
    assert!(
        driven
            .app
            .session
            .committed_doc()
            .placements_of(ring)
            .is_empty(),
        "the premise: it has no copy"
    );
    let said: Vec<&String> = painted
        .iter()
        .map(|(run, _)| run)
        .filter(|run| run.contains("pick it again in the world"))
        .collect();
    assert!(said.is_empty(), "{said:?}");
    let _ = elbow;
}

/// **What was clicked stays where it was seen**, the group moved, and
/// turned as well: opening the member's own placement draws the tube in
/// the elbow's space, and the middle of it is at the same place on the
/// screen, at the same distance and angle. A pan made meanwhile is kept
/// when the tool closes and the group is drawn again.
///
/// *Breaks if* the camera stays, moves by the group's offset alone (the
/// turned group), follows the wrong body, or snaps back on the way out.
#[test]
fn the_member_opened_stays_where_it_was_seen() {
    for (at, turn) in [(0.3, 0.0), (0.3, 1.2)] {
        let (doc, _, _, member, _, placed) = grouped_at(false, at, turn);
        let mut driven = Driven::with_seams(Vec::new(), |app| {
            app.session = crate::session::DocSession::inline(doc, pncad::tolerance::witness());
            app.session.pump();
        });
        let pick = piece(&driven, placed, member);
        driven.select(pick);
        let framed = driven.app.scene.bounds().expect("the group is drawn");
        driven.app.camera = crate::camera::Camera::framing(Some(framed), 1.0)
            .and_then(|camera| camera.fitted(Some(framed), 1.0))
            .expect("a camera on the group");
        // The member's middle, as each picture draws it: in the group's
        // copy its pose there carries it, and alone it is drawn as it is.
        let alone = |driven: &Driven| {
            let index = driven.app.picks.index().expect("an index");
            index.centre_in_space(member).expect("drawn")
        };
        let on_screen = |driven: &Driven, at| {
            let [x, y, _] = driven
                .app
                .camera
                .project(at, 1.0)
                .expect("projects")
                .expect("before the eye");
            [x, y]
        };
        let was = driven.app.camera;
        let painted = driven.quiet();
        let own = painted
            .iter()
            .find(|(run, _)| run.contains("within its group"))
            .expect("the member's own")
            .1
            .center();
        driven.click_at(own);
        driven.quiet();
        let own_centre = alone(&driven);
        let (doc, ev) = driven.app.session.landed_pair().expect("landed");
        let seen = pncad::document::SolvedPoses::of(doc, ev)
            .relative(placed)
            .expect("stands")
            .affine()
            .transform_point(own_centre);
        let open = driven.app.camera;
        assert_eq!(
            (open.distance(), open.yaw(), open.pitch()),
            (was.distance(), was.yaw(), was.pitch())
        );
        let expected = {
            driven.app.camera = was;
            let at = on_screen(&driven, seen);
            driven.app.camera = open;
            at
        };
        let found = on_screen(&driven, own_centre);
        for (a, b) in expected.into_iter().zip(found) {
            assert!(
                (a - b).abs() < 1e-5,
                "turned {turn}: seen at {expected:?}, now at {found:?}"
            );
        }
        // A pan, then the tool closed.
        let pan = pncad::geom_core::Vec3::new(0.01, -0.02, 0.005);
        driven.app.camera = open.moved_by(pan).expect("a camera");
        driven.app.tools.close();
        driven.quiet();
        driven.quiet();
        let (back, wanted) = (
            driven.app.camera.target(),
            was.moved_by(pan).expect("a camera").target(),
        );
        assert!(
            (back - wanted).norm() < 1e-6,
            "turned {turn}: {back:?}, wanted {wanted:?}"
        );
    }
}
