//! Reviewer rows for PR 9212 (`ux/pattern-member-pick`): a viewport pick
//! on a drawn pattern member reads the family whole at a list seat (a
//! union's or an intersect's member, a subtract's tool) until the
//! member row chooses one; re-seating on an operation change; nested
//! families; a mirror of a pattern; the same-space cut.
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use common::len;
use pncad::document::{BodyRead, Doc, Formula, RecipeNodeId, Speaker};
use pncad::geom_core::Tol;
use pncad::topo::BooleanOp;
use viewer::combine::BooleanTool;
use viewer::session::{BooleanSpec, DocSession, PatternRuleSpec, SessionOp};

const PLATE: [f64; 3] = [0.08, 0.04, 0.01];
const HOLE: [f64; 3] = [0.01, 0.01, 0.03];
const HOLE_AT: [f64; 3] = [-0.02, 0.0, -0.01];
const C_VOL: f64 = PLATE[0] * PLATE[1] * PLATE[2];
const OVERLAP: f64 = 0.01 * 0.01 * 0.01;

fn linear(input: RecipeNodeId, axis: pncad::document::TargetAxis, step: f64) -> SessionOp {
    SessionOp::AddPattern {
        input: input.into(),
        count: 2,
        rule: PatternRuleSpec::Linear {
            direction: viewer::PatternDirection::Axis(axis),
            spacing: len(step),
        },
    }
}

/// The plate, the hole slid into its space, and a pattern of two holes
/// along x, all in one space.
fn plate_and_holes(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut session =
        common::inline_without_door(Doc::empty_derived("review-pattern-member-pick", tol), tol);
    let plate = common::xy_box_in(&mut session, PLATE);
    let raw = common::xy_box_in(&mut session, HOLE);
    let (doc, hole) = crate::fixture::slid(session.committed_doc().clone(), plate, raw, HOLE_AT);
    let mut session = common::inline_without_door(doc, tol);
    let holes = common::session_insert(
        &mut session,
        linear(hole, pncad::document::TargetAxis::X, 0.04),
    );
    (session, plate, holes)
}

fn member(of: RecipeNodeId, k: i64) -> BodyRead<Formula> {
    BodyRead::indexed(of, vec![Formula::count(k)])
}

fn volume_of(session: &mut DocSession, spec: BooleanSpec, tol: Tol) -> f64 {
    let made = common::session_insert(session, SessionOp::AddBoolean { spec });
    session.pump();
    common::body_volume(session, made, tol)
}

/// The plate's top cap, a mirror plane at z = 0.01.
fn top_cap(plate: RecipeNodeId) -> viewer::session::FaceSelection {
    viewer::session::FaceSelection {
        name: pncad::prelude::StableName {
            kind: pncad::prelude::EntityKind::Face,
            node: plate,
            path: vec![pncad::select::RoleSeg::Cap(pncad::select::CapEnd::End)],
        },
        node: plate,
        body: 0,
    }
}

/// **A viewport click on a pattern member, ray-picked, at the tool seat
/// cuts every hole** (claim 6, same space): the click is a real ray
/// through member 1's top, not a hand-made `pick_at`.
#[test]
fn a_ray_picked_member_at_the_tool_seat_cuts_every_hole_in_one_space() {
    let tol = Tol::witness();
    let (mut session, plate, holes) = plate_and_holes(tol);
    session.pump();
    let doc = session.committed_doc().clone();
    let face = common::asm::pick_face(&session, &common::down_at(0.02, 0.0));
    assert_eq!(face.node, holes, "the ray meets the pattern's member");
    assert_eq!(face.body, 1, "member 1");
    let mut tool = BooleanTool::new();
    tool.set_operation(BooleanOp::Subtract);
    tool.pick(&doc, plate);
    tool.pick_at(&doc, face.node, Some(face.body));
    let line = tool.line(Speaker::of(&doc));
    assert!(line.contains(", every member"), "{line}");
    let spec = tool.spec().expect("seated");
    let v = volume_of(&mut session, spec, tol);
    assert!(
        (v - (C_VOL - 2.0 * OVERLAP)).abs() < 1e-12,
        "both holes: {v:e}"
    );
}

/// **A fused pattern is unchanged**: a click on its drawn body seats the
/// fused node plainly, offers no member row, and cuts both holes.
#[test]
fn a_fused_pattern_clicked_at_the_tool_seat_is_read_as_it_was() {
    let tol = Tol::witness();
    let mut session =
        common::inline_without_door(Doc::empty_derived("review-pattern-member-pick", tol), tol);
    let plate = common::xy_box_in(&mut session, PLATE);
    let raw = common::xy_box_in(&mut session, HOLE);
    let (doc, hole) = crate::fixture::slid(session.committed_doc().clone(), plate, raw, HOLE_AT);
    let mut session = common::inline_without_door(doc, tol);
    let fused = common::session_insert(
        &mut session,
        SessionOp::AddFusedPattern {
            input: hole.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.04),
            },
        },
    );
    session.pump();
    let doc = session.committed_doc().clone();
    let face = common::asm::pick_face(&session, &common::down_at(0.02, 0.0));
    assert_eq!(face.node, fused);
    let mut tool = BooleanTool::new();
    tool.set_operation(BooleanOp::Subtract);
    tool.pick(&doc, plate);
    tool.pick_at(&doc, face.node, Some(face.body));
    assert!(tool.family_picks().is_empty(), "no member row on a fused body");
    let line = tool.line(Speaker::of(&doc));
    assert!(!line.contains("every member") && !line.contains('['), "{line}");
    let spec = tool.spec().expect("seated");
    assert_eq!(
        spec,
        BooleanSpec::Subtract {
            from: plate.into(),
            tool: vec![fused.into()],
        }
    );
    let v = volume_of(&mut session, spec, tol);
    assert!((v - (C_VOL - 2.0 * OVERLAP)).abs() < 1e-12, "{v:e}");
}

/// **A family made by "each member" (a mirror of the pattern, in the
/// pattern's binder) reads whole at the tool seat too**: a ray click on
/// one mirrored member seats the mirror family whole, and the cut takes
/// both mirrored holes. The pattern itself, read only member by member
/// by the mirror, is not seen, so a click on it reads it whole as well.
#[test]
fn a_mirror_each_member_family_clicked_at_the_tool_seat_cuts_every_member() {
    let tol = Tol::witness();
    let (mut session, plate, holes) = plate_and_holes(tol);
    session.pump();
    let out = session.perform(SessionOp::AddMirror {
        body: holes.into(),
        plane: viewer::session::ToolPlane::Face(top_cap(plate)),
    });
    let refusal = out.refusal.expect("a family at the mirror's body is refused by kind");
    let each = viewer::test_support::refusal_commits(&refusal)
        .into_iter()
        .next()
        .expect("each member is offered")
        .op;
    let out = session.perform(each);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let mirrored = out.made.expect("the mirror");
    session.pump();
    let doc = session.committed_doc().clone();
    assert!(!viewer::world::is_seen(&doc, holes), "the mirror reads members, not the family");
    let face = common::asm::pick_face(&session, &common::down_at(0.02, 0.0));
    assert_eq!((face.node, face.body), (mirrored, 1), "the ray meets mirrored member 1");
    for (node, body) in [(mirrored, face.body), (holes, 1)] {
        let mut tool = BooleanTool::new();
        tool.set_operation(BooleanOp::Subtract);
        tool.pick(&doc, plate);
        tool.pick_at(&doc, node, Some(body));
        assert_eq!(
            tool.spec().expect("seated"),
            BooleanSpec::Subtract {
                from: plate.into(),
                tool: vec![node.into()],
            },
            "{node} read whole"
        );
    }
    let mut tool = BooleanTool::new();
    tool.set_operation(BooleanOp::Subtract);
    tool.pick(&doc, plate);
    tool.pick_at(&doc, face.node, Some(face.body));
    let spec = tool.spec().expect("seated");
    let v = volume_of(&mut session, spec, tol);
    assert!(
        (v - (C_VOL - 2.0 * OVERLAP)).abs() < 1e-12,
        "both mirrored holes: {v:e}"
    );
}

/// **A family whole held at a list seat keeps its read through every
/// operation pair, both ways**, and the line says it at each step:
/// "every member" at a member or a tool, the node plainly at the body
/// kept (where the door refuses it by kind and offers each member).
#[test]
fn a_family_whole_keeps_its_read_through_every_operation_pair() {
    let tol = Tol::witness();
    let (session, plate, holes) = plate_and_holes(tol);
    let doc = session.committed_doc().clone();
    let ops = [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract];
    for &start in &ops {
        for &next in &ops {
            // The plate first, so the family is a member or a tool.
            let mut tool = BooleanTool::new();
            tool.set_operation(start);
            tool.pick(&doc, plate);
            tool.pick_at(&doc, holes, Some(1));
            for op in [next, start] {
                tool.set_operation(op);
                let line = tool.line(Speaker::of(&doc));
                assert!(line.contains(", every member"), "{start:?}->{op:?}: {line}");
                let reads = match tool.spec().expect("held") {
                    BooleanSpec::Union(m) | BooleanSpec::Intersect(m) => m,
                    BooleanSpec::Subtract { from, tool } => {
                        std::iter::once(from).chain(tool).collect()
                    }
                };
                assert_eq!(reads, vec![plate.into(), holes.into()], "{start:?}->{op:?}");
            }
        }
    }
}

/// **A member narrowed in the row keeps its index through every
/// operation pair, both ways**, and the line says `[1]`, never "every
/// member".
#[test]
fn a_narrowed_member_keeps_its_index_through_every_operation_pair() {
    let tol = Tol::witness();
    let (session, plate, holes) = plate_and_holes(tol);
    let doc = session.committed_doc().clone();
    let ops = [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract];
    for &start in &ops {
        for &next in &ops {
            let mut tool = BooleanTool::new();
            tool.set_operation(start);
            tool.pick(&doc, plate);
            tool.pick_at(&doc, holes, Some(1));
            tool.choose_member(1, vec![1]);
            for op in [next, start] {
                tool.set_operation(op);
                let line = tool.line(Speaker::of(&doc));
                assert!(
                    line.contains("[1]") && !line.contains("every member"),
                    "{start:?}->{op:?}: {line}"
                );
                assert_eq!(tool.family_picks(), [(1, holes)], "the row stays offered");
            }
        }
    }
}

/// **A member clicked at the body kept, re-seated into a list seat by an
/// operation change, reads the family whole** — the README's rule ("any
/// pick of a family there ... reads the family whole until the panel's
/// member row chooses one"). Red at head: the subtract's body-kept
/// click `holes[1]` re-seats as union member 1 still reading `holes[1]`,
/// a viewport pick reaching a list seat as one member with no member
/// row touched.
#[test]
fn a_member_clicked_at_the_body_kept_reseated_as_a_union_member_reads_the_family_whole() {
    let tol = Tol::witness();
    let (session, plate, holes) = plate_and_holes(tol);
    let doc = session.committed_doc().clone();
    let mut tool = BooleanTool::new();
    tool.set_operation(BooleanOp::Subtract);
    tool.pick_at(&doc, holes, Some(1));
    tool.pick(&doc, plate);
    assert_eq!(
        tool.spec().expect("seated"),
        BooleanSpec::Subtract {
            from: member(holes, 1),
            tool: vec![plate.into()],
        },
        "the body kept reads the member clicked"
    );
    tool.set_operation(BooleanOp::Union);
    let line = tool.line(Speaker::of(&doc));
    assert_eq!(
        tool.spec().expect("held"),
        BooleanSpec::Union(vec![holes.into(), plate.into()]),
        "a list seat reads the family whole until the row narrows it: {line}"
    );
}

/// **An intersect of a plate with one clicked pin of a row is not
/// silently empty.** The intersect's member seat is a list seat, so the
/// click reads the row whole and the intersect spreads it: plate ∩ pin 0
/// ∩ pin 1, which is empty for any row of disjoint members. Red at head:
/// the commit lands `Boolean(Empty)` with no refusal, where before this
/// PR the same click intersected the plate with the one pin.
#[test]
fn an_intersect_with_a_clicked_member_is_not_silently_empty() {
    let tol = Tol::witness();
    let (mut session, plate, holes) = plate_and_holes(tol);
    let doc = session.committed_doc().clone();
    let mut tool = BooleanTool::new();
    tool.set_operation(BooleanOp::Intersect);
    tool.pick(&doc, plate);
    tool.pick_at(&doc, holes, Some(1));
    let spec = tool.spec().expect("held");
    let out = session.perform(SessionOp::AddBoolean { spec });
    if out.refusal.is_some() {
        return;
    }
    let made = out.made.expect("made");
    session.pump();
    let eval = session.evaluation().expect("landed");
    let payload = eval.value(made).map(|v| format!("{:?}", v.payload));
    assert!(
        !payload.as_deref().is_some_and(|p| p.contains("Empty")),
        "the click on one pin intersected the plate with the whole row, landing {payload:?} with no refusal"
    );
}

