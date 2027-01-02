//! **A family at a seat for one body offers "each member"** (D10
//! `[repetition]`): the seat refuses the family by kind, and its refusal
//! offers the creation once per member, `{k in xs: op(xs[k])}`, written
//! inside the binder the family is yielded from and yielded by it.
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use common::len;
use pncad::document::{Doc, RecipeNodeId};
use pncad::geom_core::Tol;
use viewer::session::{
    BooleanSpec, DocSession, EachMember, NodeKindWanted, PatternRuleSpec, Refusal, SessionOp,
};

/// The box every family repeats: x, y in [-0.01, 0.01], z in [0, 0.01].
const BOX: [f64; 3] = [0.02, 0.02, 0.01];
/// The pattern's pitch along x.
const PITCH: f64 = 0.04;
/// Where the split cuts the box, up from its start cap.
const CUT: f64 = 0.0025;

/// The box and a two-member row of it through the pattern door, landed.
fn boxed_pattern(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut session = common::inline_without_door(Doc::empty_derived("each-member", tol), tol);
    let body = common::xy_box_in(&mut session, BOX);
    let pattern = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(PITCH),
            },
        },
    );
    session.pump();
    (session, body, pattern)
}

/// The end cap of the extrude `body`, as a viewport pick on it selects it.
fn end_cap(doc: &editor_core::ProfileDoc, body: RecipeNodeId) -> viewer::session::FaceSelection {
    viewer::session::FaceSelection {
        name: pncad::prelude::StableName {
            kind: pncad::prelude::EntityKind::Face,
            node: body,
            path: vec![editor_core::test_support::cap_role(
                doc,
                body,
                pncad::select::CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: body,
        body: 0,
    }
}

/// **`op` refuses by kind and offers each member**: the one commit its
/// refusal draws, labelled [`viewer::recourse::EACH_MEMBER`], whose op
/// is answered.
fn refused_offering_each(session: &mut DocSession, op: SessionOp) -> SessionOp {
    refused_offering(session, op, viewer::recourse::EACH_MEMBER)
}

/// [`refused_offering_each`], the commit labelled `label`.
fn refused_offering(session: &mut DocSession, op: SessionOp, label: &str) -> SessionOp {
    let before = session.committed_doc().clone();
    let out = session.perform(op);
    let refusal = out
        .refusal
        .expect("a family at a seat for one body refuses");
    assert!(
        matches!(
            &refusal,
            Refusal::WrongNodeKind {
                wanted: NodeKindWanted::Body,
                each: Some(_),
                ..
            }
        ),
        "refused by kind, offering each member: {refusal:?}"
    );
    assert!(
        session.committed_doc().bit_eq(&before),
        "the refusal moved nothing"
    );
    let commits = viewer::test_support::refusal_commits(&refusal);
    let labels: Vec<&str> = commits.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(labels, [label], "the refusal offers each member alone");
    commits.into_iter().next().expect("one commit").op
}

/// **`op` lands, the binder the family `pattern` is yielded from
/// yielding every output of the node it made**, which the graph shows
/// evaluated; answers the made node.
fn lands_in_the_binder(
    session: &mut DocSession,
    op: SessionOp,
    pattern: RecipeNodeId,
) -> RecipeNodeId {
    let out = session.perform(op);
    assert!(
        out.refusal.is_none(),
        "each member lands: {:?}",
        out.refusal
    );
    let made = out.made.expect("each member makes a node");
    let doc = session.committed_doc();
    let binder = doc
        .yielding(doc.output(pattern, 0).expect("a copy"))
        .expect("the pattern is a binder's yield");
    let outputs = doc.outputs(made);
    assert!(!outputs.is_empty(), "the made node defines outputs");
    for out in outputs {
        assert_eq!(
            doc.yielding(out),
            Some(binder),
            "the pattern's binder yields {out:?}"
        );
    }
    session.pump();
    let eval = session.evaluation().expect("landed");
    assert!(
        eval.node_error(made).is_none(),
        "each member evaluates: {:?}",
        eval.node_error(made).map(|e| &e.kind)
    );
    let row = session
        .node_rows()
        .into_iter()
        .find(|row| row.id == made)
        .expect("the graph shows the node the binder holds");
    assert!(
        matches!(row.status, viewer::nodes::RowStatus::Ok),
        "its row reads Ok: {:?}",
        row.status
    );
    made
}

/// The least and greatest corner of each member's body at `port` of the
/// family `node` evaluated to, in member order, in the family's space.
fn member_bounds(session: &DocSession, node: RecipeNodeId, port: u8) -> Vec<([f64; 3], [f64; 3])> {
    let eval = session.evaluation().expect("landed");
    let family = eval
        .stand(node)
        .ok()
        .and_then(editor_core::Stand::family)
        .unwrap_or_else(|| panic!("{node:?} is one result per member"));
    family
        .bodies(port)
        .unwrap_or_else(|e| panic!("port {port} holds bodies: {e:?}"))
        .places
        .iter()
        .map(|place| {
            let body = place.body.as_ref().expect("each member holds a body");
            let points: Vec<[f64; 3]> = crate::fixture::in_space(body)
                .points()
                .map(|(_, p)| p.to_array())
                .collect();
            common::drawn::bounds(&points)
        })
        .collect()
}

/// `got` is `want` to 1e-12 m at every coordinate.
fn assert_box(got: ([f64; 3], [f64; 3]), want: ([f64; 3], [f64; 3]), what: &str) {
    let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= 1e-12);
    assert!(
        near(got.0, want.0) && near(got.1, want.1),
        "{what}: spans {:?}..{:?}, want {:?}..{:?}",
        got.0,
        got.1,
        want.0,
        want.1
    );
}

/// Member `k`'s box, between heights `z0` and `z1`.
fn member_box(k: usize, z0: f64, z1: f64) -> ([f64; 3], [f64; 3]) {
    #[allow(clippy::cast_precision_loss)]
    let x = PITCH * k as f64;
    ([x - 0.01, -0.01, z0], [x + 0.01, 0.01, z1])
}

/// **A pattern picked at the mirror's body seat offers each member, and
/// taking it reads one mirror per member**: the mirror tool's commit
/// refuses the family by kind, offering each member; taken, the binder
/// yields one image per member, member `k`'s image standing over member
/// `k` across the end cap. Red if the offer is missing, if the mirror
/// reads the family whole, or if every image is member 0's.
#[test]
fn a_pattern_at_the_mirrors_body_seat_reads_one_mirror_per_member() {
    let tol = Tol::witness();
    let (mut session, body, pattern) = boxed_pattern(tol);
    let doc = session.committed_doc();
    let mut mirror = viewer::combine::MirrorTool::new();
    mirror.pick_plane(doc, end_cap(doc, body));
    mirror.pick(doc, pattern);
    let op = mirror.op().expect("the body and the plane are held");
    let each = refused_offering_each(&mut session, op);
    assert!(
        matches!(&each, SessionOp::EachMember(EachMember::Mirror { .. })),
        "the offer mirrors each member: {each:?}"
    );
    let made = lands_in_the_binder(&mut session, each, pattern);
    let images = member_bounds(&session, made, 0);
    assert_eq!(images.len(), 2, "one mirror per member");
    for (k, image) in images.into_iter().enumerate() {
        assert_box(
            image,
            member_box(k, BOX[2], 2.0 * BOX[2]),
            &format!("member {k}'s image"),
        );
    }
}

/// **A pattern at the split's target offers each member, and taking it
/// splits every member**: the binder yields both halves, each a family
/// of one half per member. Red if a half is read of the family whole.
#[test]
fn a_pattern_at_the_splits_target_splits_each_member() {
    let tol = Tol::witness();
    let (mut session, body, pattern) = boxed_pattern(tol);
    let plane = common::cut_across(&session, body, CUT);
    let each = refused_offering_each(
        &mut session,
        SessionOp::AddSplit {
            target: pattern.into(),
            plane,
        },
    );
    let made = lands_in_the_binder(&mut session, each, pattern);
    let mut halves: Vec<Vec<([f64; 3], [f64; 3])>> = (0..2)
        .map(|port| member_bounds(&session, made, port))
        .collect();
    // Which port is the lower half is the split's to say; the row asks
    // that the two are the two halves.
    halves.sort_by(|a, b| a[0].0[2].total_cmp(&b[0].0[2]));
    for (half, (z0, z1)) in halves.into_iter().zip([(0.0, CUT), (CUT, BOX[2])]) {
        assert_eq!(half.len(), 2, "one half per member");
        for (k, got) in half.into_iter().enumerate() {
            assert_box(
                got,
                member_box(k, z0, z1),
                &format!("member {k}'s half from {z0} to {z1}"),
            );
        }
    }
}

/// **A pattern at a subtract's kept body offers each member, and taking
/// it cuts every member by the tool**: a cutter covering member 0
/// alone cuts member 0 away and leaves member 1 whole. Red if the tool
/// cuts every member as member 0.
#[test]
fn a_pattern_at_a_subtracts_kept_body_cuts_each_member() {
    let tol = Tol::witness();
    let (mut session, _body, pattern) = boxed_pattern(tol);
    // A box over member 0 alone, in a space of its own: the subtract
    // places it into the family's space at the identity, and the offer
    // says so.
    let cutter = common::xy_box_in(&mut session, [0.04, 0.04, 0.02]);
    session.pump();
    let each = refused_offering(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: pattern.into(),
                tool: vec![cutter.into()],
            },
            relates: Vec::new(),
        },
        "Each member: Place Extrude into space 1 of Extrude and subtract",
    );
    assert!(
        matches!(&each, SessionOp::EachMember(EachMember::Subtract { .. })),
        "the offer cuts each member: {each:?}"
    );
    let made = lands_in_the_binder(&mut session, each, pattern);
    let eval = session.evaluation().expect("landed");
    let kept: Vec<bool> = crate::fixture::gathered(eval, made)
        .iter()
        .map(Option::is_some)
        .collect();
    assert_eq!(
        kept,
        [false, true],
        "member 0 is cut away whole and member 1 is untouched"
    );
    let whole = crate::fixture::gathered(eval, made)[1]
        .clone()
        .expect("member 1 is kept");
    let points: Vec<[f64; 3]> = crate::fixture::in_space(&whole)
        .points()
        .map(|(_, p)| p.to_array())
        .collect();
    assert_box(
        common::drawn::bounds(&points),
        member_box(1, 0.0, BOX[2]),
        "member 1",
    );
}

/// **`op` refuses a family at its seat for one body with no offer**:
/// taking "each member" would be refused for another seat, so the
/// refusal offers nothing. Red if an offer is drawn that its own door
/// refuses.
fn refused_with_no_offer(session: &mut DocSession, op: SessionOp) {
    let out = session.perform(op);
    let refusal = out
        .refusal
        .expect("a family at a seat for one body refuses");
    assert!(
        matches!(
            &refusal,
            Refusal::WrongNodeKind {
                wanted: NodeKindWanted::Body,
                each: None,
                ..
            }
        ),
        "refused by kind with no offer: {refusal:?}"
    );
    assert!(
        viewer::test_support::refusal_commits(&refusal).is_empty(),
        "nothing is offered"
    );
}

/// **A split of a pattern along a plane of another space offers
/// nothing**: each member's split would be refused `SpaceMismatch`.
#[test]
fn a_split_of_a_pattern_along_another_spaces_plane_offers_nothing() {
    let tol = Tol::witness();
    let (mut session, _body, pattern) = boxed_pattern(tol);
    let other = common::xy_box_in(&mut session, BOX);
    session.pump();
    let plane = common::cut_across(&session, other, CUT);
    refused_with_no_offer(
        &mut session,
        SessionOp::AddSplit {
            target: pattern.into(),
            plane,
        },
    );
}

/// **A subtract of a profile from a pattern offers nothing**: each
/// member's subtract would be refused at its tool seat.
#[test]
fn a_subtract_of_a_profile_from_a_pattern_offers_nothing() {
    let tol = Tol::witness();
    let (mut session, _body, pattern) = boxed_pattern(tol);
    let profile = common::rectangle_in(&mut session, 0.01, 0.01);
    refused_with_no_offer(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: pattern.into(),
                tool: vec![profile.into()],
            },
            relates: Vec::new(),
        },
    );
}

/// **A family read by its name offers each member**: the mirror of
/// `row`, the pattern's copies named, offers it, and taking it reads one
/// mirror per member. Red if a named family is refused with no offer.
#[test]
fn a_family_read_by_its_name_offers_each_member() {
    let tol = Tol::witness();
    let (session, body, pattern) = boxed_pattern(tol);
    let doc = session.committed_doc();
    let doc = doc
        .apply(
            &pncad::document::DocEdit::RenameVar {
                var: doc.output(pattern, 0).expect("a copy").into(),
                name: Some(pncad::document::VarName::from_static("row")),
            },
            tol,
        )
        .expect("the copies are named")
        .doc;
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let plane = viewer::session::ToolPlane::Face(end_cap(session.committed_doc(), body));
    let each = refused_offering_each(
        &mut session,
        SessionOp::AddMirror {
            body: pncad::document::Operand::Name(pncad::document::VarName::from_static("row")),
            plane,
        },
    );
    let made = lands_in_the_binder(&mut session, each, pattern);
    assert_eq!(
        member_bounds(&session, made, 0).len(),
        2,
        "one mirror per member"
    );
}
