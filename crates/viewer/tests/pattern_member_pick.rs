//! **A pick on a drawn pattern member at a list seat reads the family**
//! (`work/ux/subtracting-a-pattern-takes-only-the-member-clicked.md`, PR
//! 9212, first written as its reviewer's rows): a viewport click on one
//! member reads the family whole at a union's member, an intersect's
//! member and a subtract's tool until the member row chooses one, and
//! reads the member clicked at the body kept; a re-seat decides a
//! clicked read again for its new seat and keeps a row's choice; nested
//! families; a mirror of a pattern; the same-space cut; the combine's
//! space across operands.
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
    let made = common::session_insert(
        session,
        SessionOp::AddBoolean {
            spec,
            relates: Vec::new(),
        },
    );
    session.pump();
    common::body_volume(session, made, tol)
}

/// The plate's top cap, a mirror plane at z = 0.01.
fn top_cap(doc: &editor_core::ProfileDoc, plate: RecipeNodeId) -> viewer::session::FaceSelection {
    viewer::session::FaceSelection {
        name: pncad::prelude::StableName {
            kind: pncad::prelude::EntityKind::Face,
            node: plate,
            path: vec![editor_core::test_support::cap_role(
                doc,
                plate,
                pncad::select::CapEnd::End,
            )],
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
    let line = viewer::nodes::said(&tool.line(Speaker::of(&doc)));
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
    assert!(
        tool.family_picks().is_empty(),
        "no member row on a fused body"
    );
    let line = viewer::nodes::said(&tool.line(Speaker::of(&doc)));
    assert!(
        !line.contains("every member") && !line.contains('['),
        "{line}"
    );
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
        plane: viewer::session::ToolPlane::Face(top_cap(session.committed_doc(), plate)),
    });
    let refusal = out
        .refusal
        .expect("a family at the mirror's body is refused by kind");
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
    assert!(
        !viewer::world::is_seen(&doc, holes),
        "the mirror reads members, not the family"
    );
    let face = common::asm::pick_face(&session, &common::down_at(0.02, 0.0));
    assert_eq!(
        (face.node, face.body),
        (mirrored, 1),
        "the ray meets mirrored member 1"
    );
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

/// **A family picked whole in the graph keeps its read through every
/// operation pair, both ways**, and the line says "every member" at each
/// step: a graph pick names the family, whatever the seat. (A click on a
/// member is decided again at each seat: the rows below.)
#[test]
fn a_family_picked_in_the_graph_keeps_its_read_through_every_operation_pair() {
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
            tool.pick(&doc, holes);
            for op in [next, start] {
                tool.set_operation(op);
                let line = viewer::nodes::said(&tool.line(Speaker::of(&doc)));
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
                let line = viewer::nodes::said(&tool.line(Speaker::of(&doc)));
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
    let line = viewer::nodes::said(&tool.line(Speaker::of(&doc)));
    assert_eq!(
        tool.spec().expect("held"),
        BooleanSpec::Union(vec![holes.into(), plate.into()]),
        "a list seat reads the family whole until the row narrows it: {line}"
    );
}

/// **An intersect of a plate with a clicked row of separate pins is
/// empty, and says why** on the intersect's own row: the click reads the
/// row whole, as at every seat that takes one, and pins that stand apart
/// share no material. The member row narrows the read to the one pin.
#[test]
fn an_intersect_with_a_clicked_row_is_empty_and_says_why() {
    let tol = Tol::witness();
    let (mut session, plate, holes) = plate_and_holes(tol);
    let doc = session.committed_doc().clone();
    let mut tool = BooleanTool::new();
    tool.set_operation(BooleanOp::Intersect);
    tool.pick(&doc, plate);
    tool.pick_at(&doc, holes, Some(1));
    let spec = tool.spec().expect("held");
    assert_eq!(
        spec,
        BooleanSpec::Intersect(vec![plate.into(), holes.into()])
    );
    let made = common::session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec,
            relates: Vec::new(),
        },
    );
    session.pump();
    let row = session.node_row(made).expect("a row");
    let said = match row.readout {
        Some(viewer::nodes::Readout::Empty(emptiness)) => emptiness.to_string(),
        other => panic!("the row intersected whole is empty: {other:?}"),
    };
    assert_eq!(said, "empty: its operands share no material");

    tool.choose_member(1, vec![1]);
    assert_eq!(
        tool.spec().expect("held"),
        BooleanSpec::Intersect(vec![plate.into(), member(holes, 1)]),
        "the member row narrows it to the pin"
    );
}

/// **A click on a row reads the same at every seat that takes one**:
/// the family whole at a member and at a tool, through every change of
/// operation.
#[test]
fn a_click_on_a_row_reads_the_same_through_every_operation() {
    let tol = Tol::witness();
    let (session, plate, holes) = plate_and_holes(tol);
    let doc = session.committed_doc().clone();
    let mut tool = BooleanTool::new();
    tool.pick(&doc, plate);
    tool.pick_at(&doc, holes, Some(1));
    for op in [
        BooleanOp::Intersect,
        BooleanOp::Subtract,
        BooleanOp::Union,
        BooleanOp::Intersect,
    ] {
        tool.set_operation(op);
        assert_eq!(
            tool.spec().expect("held").operands(),
            [plate.into(), holes.into()],
            "{op:?}"
        );
    }
}

/// **The member row widens a narrowed read back to every member**, where
/// the seat takes every member: offered only once the read is narrowed,
/// and a re-seat keeps the row's choice.
#[test]
fn the_member_row_widens_a_narrowed_read_back_to_every_member() {
    let tol = Tol::witness();
    let (session, plate, holes) = plate_and_holes(tol);
    let doc = session.committed_doc().clone();
    let mut tool = BooleanTool::new();
    tool.set_operation(BooleanOp::Subtract);
    tool.pick(&doc, plate);
    tool.pick_at(&doc, holes, Some(1));
    assert!(!tool.widens(1), "the family whole has nothing to widen");
    tool.choose_member(1, vec![1]);
    assert!(tool.widens(1), "narrowed at a tool seat, it widens");
    tool.choose_every_member(1);
    assert!(!tool.widens(1));
    assert_eq!(
        tool.spec().expect("held"),
        BooleanSpec::Subtract {
            from: plate.into(),
            tool: vec![holes.into()],
        },
        "every member again"
    );
    let line = viewer::nodes::said(&tool.line(Speaker::of(&doc)));
    assert!(line.contains(", every member"), "{line}");
    // The row chose every member: an intersect keeps it whole.
    tool.set_operation(BooleanOp::Intersect);
    assert_eq!(
        tool.spec().expect("held"),
        BooleanSpec::Intersect(vec![plate.into(), holes.into()]),
        "the row's choice survives the re-seat"
    );
    // The body kept reads one member, and offers no widening there.
    let mut kept = BooleanTool::new();
    kept.set_operation(BooleanOp::Subtract);
    kept.pick_at(&doc, holes, Some(1));
    assert!(!kept.widens(0), "the body kept takes no family whole");
}

/// **A combine homes on its FIRST operand's space**
/// (`session::relations`): the plate and a pattern of a hole drawn in a
/// space of its own. A union of [plate, a click on a member] reads the
/// family whole and moves the pattern into the plate's space; the same
/// picks in the other order place the plate into the pattern's. Neither
/// lands by an op that names no relation.
#[test]
fn a_union_across_spaces_homes_on_its_first_operand() {
    use viewer::session::Relation;
    let tol = Tol::witness();
    let mut session =
        common::inline_without_door(Doc::empty_derived("pattern-member-spaces", tol), tol);
    let plate = common::xy_box_in(&mut session, PLATE);
    let hole = common::xy_box_in(&mut session, HOLE);
    let holes = common::session_insert(
        &mut session,
        linear(hole, pncad::document::TargetAxis::X, 0.04),
    );
    let doc = session.committed_doc().clone();
    let space = |node| doc.node_space(node).expect("a space");
    assert_ne!(space(plate), space(holes), "the premise: two spaces");
    let union = |first_is_plate: bool| {
        let mut tool = BooleanTool::new();
        if first_is_plate {
            tool.pick(&doc, plate);
            tool.pick_at(&doc, holes, Some(1));
        } else {
            tool.pick_at(&doc, holes, Some(1));
            tool.pick(&doc, plate);
        }
        tool.spec().expect("held")
    };
    for (first_is_plate, home, writes) in [
        (
            true,
            plate,
            Relation::Move {
                placement: holes,
                into: space(plate),
            },
        ),
        (
            false,
            holes,
            Relation::Place {
                body: plate.into(),
                into: space(holes),
            },
        ),
    ] {
        let spec = union(first_is_plate);
        let mut session = common::inline_without_door(doc.clone(), tol);
        let unnamed = session.perform(SessionOp::AddBoolean {
            spec: spec.clone(),
            relates: Vec::new(),
        });
        assert!(
            matches!(
                unnamed.refusal,
                Some(viewer::session::Refusal::OperandInAnotherSpace { .. })
            ),
            "{:?}",
            unnamed.refusal
        );
        let combine = common::named(&session, spec);
        assert!(
            matches!(&combine, SessionOp::AddBoolean { relates, .. } if *relates == [writes]),
            "{combine:?}"
        );
        let made = common::session_insert(&mut session, combine);
        assert_eq!(
            session.committed_doc().node_space(made),
            Some(space(home)),
            "the union stands in its first operand's space"
        );
    }
}

/// **An empty subtract says why on its own row**: the tool, or several
/// between them, hold all of the body kept, and a body kept that is
/// empty already is said as that. A copy of an empty body says it is
/// empty and no reason, which is the subtract's.
#[test]
fn an_empty_subtract_says_what_took_the_material() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("empty-subtract", tol), tol);
    let small = common::xy_box_in(&mut session, HOLE);
    let subtract = |from: RecipeNodeId, tool: Vec<BodyRead<Formula>>| BooleanSpec::Subtract {
        from: from.into(),
        tool,
    };
    let made = |session: &mut DocSession, spec| {
        common::session_insert(
            session,
            SessionOp::AddBoolean {
                spec,
                relates: Vec::new(),
            },
        )
    };
    let gone = made(&mut session, subtract(small, vec![small.into()]));
    let twice = made(
        &mut session,
        subtract(small, vec![small.into(), small.into()]),
    );
    let after = made(&mut session, subtract(gone, vec![small.into()]));
    let joined = made(&mut session, BooleanSpec::Union(vec![gone.into()]));
    session.pump();
    for (node, said) in [
        (gone, "empty: the tool removes all of it"),
        // One body, however often it is spelled.
        (twice, "empty: the tool removes all of it"),
        (after, "empty: the body it cuts is empty"),
        (joined, "empty: its operands hold no material"),
    ] {
        let row = session.node_row(node).expect("a row");
        assert!(
            matches!(&row.readout, Some(viewer::nodes::Readout::Empty(why)) if why.to_string() == said),
            "{said}: {row:?}"
        );
    }
}
