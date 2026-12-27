//! **Failed and Poisoned badges carry the TYPED payload's message.**
//!
//! GQ2's per-node result DAG is the whole subject: a failing node is
//! `Failed(NodeError)` and its descendants are `Poisoned { through }`,
//! independent subgraphs complete, and what a badge says is the typed
//! error's own rendering rather than a sentence this crate wrote.
//!
//! The rows that matter most are the downstream ones. A poisoned row
//! must say where the failure is and must NOT recite what it was —
//! the defect that reading gives is four instance rows carrying the
//! same paragraph of refusal prose — and the row it points at must be
//! one this same status badges FAILED, or "upstream failure at Mate"
//! sends the user somewhere there is nothing to read.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::Bodies;

use editor_core::test_support::evaluate;
use pncad::document::{CancelToken, EvalOptions};
use pncad::geom_core::Tol;
use viewer::frame::Tone;
use viewer::nodes::{self, RowStatus};
use viewer::session::{DocSession, SessionOp};

#[test]
fn a_failing_document_renders_failed_and_poisoned_from_the_typed_payloads() {
    let tol = Tol::witness();
    let (doc, extrude, moved) = common::broken_document(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let rows = session.node_rows();
    assert!(nodes::has_faults(&rows));

    let failed = common::row_of(&rows, extrude);
    let RowStatus::Failed { failure, .. } = &failed.status else {
        panic!("expected Failed, got {:?}", failed.status);
    };
    assert_eq!(failed.status.badge(), "FAILED");
    assert!(!failure.line.is_empty());

    // The failure.line is the payload's, not this crate's: it must be
    // byte-identical to the shipped error's own rendering.
    let evaluation = session.evaluation().expect("a result landed");
    let Some(error) = own_failure(evaluation, extrude) else {
        panic!("the evaluation should report the extrude as failed");
    };
    assert_eq!(
        &failure.line,
        &error.spoken(session.committed_doc(), evaluation)
    );

    let poisoned = common::row_of(&rows, moved);
    match &poisoned.status {
        RowStatus::Poisoned { through, message } => {
            assert_eq!(*through, extrude, "poison names the failure it came from");
            assert_eq!(
                message.as_deref(),
                Some("upstream failure at Extrude — its status says why"),
                "a poisoned row POINTS at the cause's row, spoken by its kind; it does not \
                 recite it"
            );
        }
        other => panic!("expected Poisoned, got {other:?}"),
    }
    assert_eq!(poisoned.status.badge(), "POISONED");
}

/// **Only the row that refused is actionable**, over rows a real
/// evaluation produced rather than hand-built statuses: the colour
/// rule a graph box and a node's status draw is `NodeRow::tone()`'s answer — the
/// status's, on a document with no assertion — so a wrong tone is a
/// wrong colour and this is where it goes red.
#[test]
fn only_the_row_whose_own_operation_refused_is_actionable() {
    let tol = Tol::witness();
    let (doc, extrude, moved) = common::broken_document(tol);
    // A second, unrelated body, so an `Ok` row is in the population.
    let (doc, other_profile) = common::square_profile(&doc, 0.02, tol);
    let mut session = DocSession::inline(doc, tol);

    // Unpumped: nothing has been evaluated, so nothing is actionable.
    assert!(
        session
            .node_rows()
            .iter()
            .all(|row| row.tone() == Tone::Advisory),
        "a document nobody has evaluated yet gives a reader nothing to act on"
    );

    session.pump();
    let rows = session.node_rows();
    let tone_of = |id| common::status_of(&rows, id).tone();
    assert_eq!(tone_of(extrude), Tone::Actionable, "the node that refused");
    assert_eq!(
        tone_of(moved),
        Tone::Advisory,
        "a poisoned row points at the cause; the cause is where a reader acts"
    );
    assert_eq!(tone_of(other_profile), Tone::Advisory, "a healthy row");
    assert_eq!(
        rows.iter()
            .filter(|row| row.tone() == Tone::Actionable)
            .count(),
        1,
        "one broken feature makes one loud row, whatever it poisons"
    );
}

#[test]
fn an_independent_subgraph_completes_beside_a_failure() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = common::broken_document(tol);
    // A second, unrelated body in the same document: GQ2's ratified
    // "a failure poisons only its descendants".
    let (doc, other_profile) = common::square_profile(&doc, 0.02, tol);
    let (doc, other_extrude) = common::inserted(
        &doc,
        pncad::document::Node::Extrude {
            profile: other_profile.into(),
            distance: common::len(0.005),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let rows = session.node_rows();

    let status_of = |id| common::status_of(&rows, id);
    assert!(matches!(status_of(extrude), RowStatus::Failed { .. }));
    assert_eq!(status_of(other_extrude), RowStatus::Ok);
    assert_eq!(status_of(other_profile), RowStatus::Ok);
}

#[test]
fn rows_before_the_first_result_read_as_unevaluated_rather_than_ok() {
    let tol = Tol::witness();
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    let session = DocSession::inline(doc, tol);
    // Deliberately NOT pumped: nothing has been evaluated yet.
    let rows = session.node_rows();
    assert!(rows.iter().all(|row| row.status == RowStatus::Unevaluated));
    assert!(
        !nodes::has_faults(&rows),
        "unevaluated is not a fault; it is an absence of measurement"
    );
    assert_eq!(common::row_of(&rows, extrude).status.badge(), "—");
}

#[test]
fn a_node_added_since_the_run_reads_as_unevaluated() {
    // The run on screen is of the document before the edit, so it has no
    // entry for the new node. The graph shows that as an absence, not as
    // success, and leaves the rows the run answers as they were.
    let tol = Tol::witness();
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    let evaluation = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let (doc, added) = common::square_profile(&doc, 0.02, tol);
    let rows = nodes::rows(
        &doc,
        Some(&evaluation),
        &viewer::parts::PartFiles::default(),
    );
    assert_eq!(common::row_of(&rows, added).status, RowStatus::Unevaluated);
    assert_ne!(
        common::row_of(&rows, extrude).status,
        RowStatus::Unevaluated
    );
    assert!(!nodes::has_faults(&rows));
}

#[test]
fn the_tree_marks_the_bodies_the_world_places() {
    let tol = Tol::witness();
    let (doc, profile, extrude) = common::parametric_plate(tol);
    let rows = nodes::rows(&doc, None, &viewer::parts::PartFiles::default());
    let placed: Vec<_> = rows
        .iter()
        .filter(|row| !row.placements.is_empty())
        .map(|row| row.id)
        .collect();
    assert_eq!(
        placed,
        vec![extrude],
        "the extrude is placed; the profile it reads is not, and the placement's own row is \
         an ordinary one"
    );
    let placement = doc.placements()[0];
    assert!(
        rows.iter()
            .any(|row| row.id == placement && row.placements.is_empty()),
        "the placement is a row of its own, unbadged"
    );
    assert_eq!(
        common::row_of(&rows, profile).spoken.kind(),
        Some("Profile")
    );
}

/// **A refused bundle badges its PLACEMENT as the cause and every
/// placement chained to it as downstream.**
///
/// The kernel records one bundle refusal against the placement whose
/// bundle refused and against every placement chained to it, each as
/// that node's own `Failed` — a constraint's reads are where a copy
/// stands, not a DAG input, so the solve poisons across a graph the
/// result DAG has no edges for. The graph must not read that verbatim:
/// the fault names the constraints it is about, so their placement's
/// row is the cause and every other row it reached reads as downstream
/// of it.
#[test]
fn a_refused_bundle_names_its_placement_and_reads_every_chained_row_downstream() {
    let tol = Tol::witness();
    let bench = common::asm::bench("badge-refusal", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    common::asm::refuse_shelf(&mut session, &bench);

    let rows = session.node_rows();
    assert!(nodes::has_faults(&rows), "the shelf refused: {rows:?}");
    let status_of = |id| common::status_of(&rows, id);

    // The shelf, whose bundle refused, is the cause, and the only row
    // that is.
    let RowStatus::Failed { failure, .. } = status_of(bench.shelf_i) else {
        panic!(
            "the refused placement carries the cause: {:?}",
            status_of(bench.shelf_i)
        );
    };
    assert!(
        failure
            .line
            .to_string()
            .contains("did not evaluate, so the bundle is not folded"),
        "the kernel's own words on the placement's row: {}",
        failure.line
    );
    let causes: Vec<_> = rows
        .iter()
        .filter(|row| matches!(row.status, RowStatus::Failed { .. }))
        .map(|row| row.id)
        .collect();
    assert_eq!(
        causes,
        vec![bench.shelf_i],
        "exactly one actionable row, and it is the placement the fault names"
    );

    // post_b, placed against the shelf, reads as downstream of it: the
    // POINTER, not a second copy of the refusal prose the shelf's row
    // already carries.
    match status_of(bench.post_b) {
        RowStatus::Poisoned { through, message } => {
            assert_eq!(through, bench.shelf_i, "post_b points at the shelf");
            assert_eq!(
                message,
                Some(DOWNSTREAM_AT_INSTANCE.to_owned()),
                "post_b points at the cause's row"
            );
            assert!(
                !message
                    .unwrap_or_default()
                    .contains("did not evaluate, so the bundle is not folded"),
                "post_b must not recite the refusal a user reads once, on the shelf"
            );
        }
        other => panic!("post_b must read as downstream, got {other:?}"),
    }
    assert_eq!(status_of(bench.post_b).badge(), "POISONED");
    // post_a is only read by the shelf's constraints: it keeps its pose.
    assert_eq!(status_of(bench.post_a), RowStatus::Ok);

    std::fs::remove_dir_all(&bench.dir).expect("the fixture directory is removable");
}

/// **A refused bundle blames its placement though it evaluated before.**
///
/// A rest places the shelf and EVALUATES — the memo now holds an
/// `Ok` for the shelf — and then the rest is taken off (the shelf given
/// a space of its own at the identity) and a mate the
/// evaluation refuses put in its place. The shelf's row reports the
/// refusal: a placement's content key carries its bundle, so the memo
/// cannot serve last evaluation's `Ok` into the run whose fault names
/// it.
#[test]
fn a_refused_bundle_badges_the_placement_that_evaluated_before_it() {
    let tol = Tol::witness();
    let bench = common::asm::bench("badge-contradiction", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    common::asm::unpin(&mut session, bench.shelf_i);

    let held = common::commit_mate_in_one_change(
        &mut session,
        common::asm::shelf_rest_op(&bench, bench.post_a, 0.0),
    );
    assert_eq!(
        common::status_of(&session.node_rows(), bench.shelf_i),
        RowStatus::Ok,
        "the premise: one rest places the shelf, which is no refusal"
    );
    // The rest off, by a space of the shelf's own at the identity.
    let removed = session.perform(common::asm::unpin_op(
        session.committed_doc(),
        bench.shelf_i,
    ));
    assert!(removed.refusal.is_none(), "{:?}", removed.refusal);
    let added = common::commit_mate_after_into(
        &mut session,
        common::asm::no_centre_op(&bench, bench.post_a),
    );
    assert_eq!(held.placement, added.placement, "one bundle held each");

    let rows = session.node_rows();
    let status_of = |id| common::status_of(&rows, id);
    let failing: Vec<_> = rows
        .iter()
        .filter(|row| matches!(row.status, RowStatus::Failed { .. }))
        .map(|row| row.id)
        .collect();
    assert_eq!(
        failing,
        vec![bench.shelf_i],
        "the placement whose bundle refused is the one cause: {rows:?}"
    );
    // The posts are in no chain from the shelf: independent subgraphs
    // complete, exactly as GQ2 says.
    assert_eq!(status_of(bench.post_a), RowStatus::Ok);
    assert_eq!(status_of(bench.post_b), RowStatus::Ok);

    std::fs::remove_dir_all(&bench.dir).expect("the fixture directory is removable");
}

/// **Two different faults in succession on one placement never serve
/// a stale one, and the repair re-runs on the faulted run as prior.**
///
/// The shelf's bundle refuses one mate where it evaluates, then, that
/// mate taken off (the shelf given a space of its own at the identity),
/// another against the other post. The memo serves only `Ok` priors, so
/// the second fault is the second mate's and never the first's again;
/// taking it off returns the shelf to `Ok`, re-run.
#[test]
fn two_faults_in_succession_on_one_placement_never_serve_a_stale_one() {
    let tol = Tol::witness();
    let bench = common::asm::bench("badge-succession", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    common::asm::unpin(&mut session, bench.shelf_i);
    let fault = |session: &DocSession| {
        let ev = session.evaluation_arc().expect("a result landed");
        match own_failure(ev, bench.shelf_i) {
            Some(err) => format!("{:?}", err.kind),
            None => panic!("the shelf refuses, got {:?}", ev.stand(bench.shelf_i)),
        }
    };

    let first = common::commit_mate_after_into(
        &mut session,
        common::asm::no_centre_op(&bench, bench.post_a),
    );
    let f1 = fault(&session);
    let removed = session.perform(common::asm::unpin_op(
        session.committed_doc(),
        bench.shelf_i,
    ));
    assert!(removed.refusal.is_none(), "{:?}", removed.refusal);
    let second = common::commit_mate_after_into(
        &mut session,
        common::asm::no_centre_op(&bench, bench.post_b),
    );
    assert_ne!(first, second);
    let f2 = fault(&session);
    assert_ne!(
        f1, f2,
        "a second, different fault, not the first served again"
    );
    assert!(matches!(
        common::status_of(&session.node_rows(), bench.shelf_i),
        RowStatus::Failed { .. }
    ));

    let removed = session.perform(common::asm::unpin_op(
        session.committed_doc(),
        bench.shelf_i,
    ));
    assert!(removed.refusal.is_none(), "{:?}", removed.refusal);
    session.pump();
    let ev = session.evaluation_arc().expect("a result landed");
    assert!(
        ev.usable(bench.shelf_i).is_ok(),
        "repaired: {:?}",
        ev.stand(bench.shelf_i)
    );
    assert!(
        ev.recomputed >= 1,
        "the prior was Failed, so the placement re-ran"
    );
    assert_eq!(
        common::status_of(&session.node_rows(), bench.shelf_i),
        RowStatus::Ok
    );

    std::fs::remove_dir_all(&bench.dir).expect("the fixture directory is removable");
}

/// **A row poisoned through a chained copy points at the terminal cause,
/// not at a POISONED row.**
///
/// The reachable document: a union of two instances' copies, one of
/// which is then chained to a refused bundle. Its mate reads the
/// shelf's copy, so post_b is poisoned through the shelf, and the
/// union, which reads both, through the shelf as well: the user's walk
/// is one hop, onto the row with the words.
#[test]
fn a_union_over_a_chained_copy_points_at_the_refused_placement() {
    let tol = Tol::witness();
    let bench = common::asm::bench("badge-two-hop", tol);
    let boolean = common::asm::store_union(&bench, &[bench.post_b, bench.shelf_i], tol);
    let mut session = common::asm::open_bench(&bench, tol);
    assert_eq!(
        common::status_of(&session.node_rows(), boolean),
        RowStatus::Ok,
        "the union builds before the shelf refuses"
    );

    common::asm::refuse_shelf(&mut session, &bench);

    // The kernel's own reading: post_b poisoned through the shelf its
    // mate reads, and the union through the shelf too.
    let (_, ev) = session.landed_pair().expect("landed");
    assert_eq!(
        poisoned_through(ev, bench.post_b),
        Some(bench.shelf_i),
        "the evaluation poisons the chained copy through the refused shelf"
    );
    assert_eq!(
        poisoned_through(ev, boolean),
        Some(bench.shelf_i),
        "and the union through its nearest failed input"
    );

    let rows = session.node_rows();
    match common::status_of(&rows, boolean) {
        RowStatus::Poisoned { through, message } => {
            assert_eq!(
                through, bench.shelf_i,
                "the union points at the placement that refused"
            );
            assert_eq!(message, Some(DOWNSTREAM_AT_INSTANCE.to_owned()));
        }
        other => panic!("the union reads as downstream, got {other:?}"),
    }

    // The invariant that makes the pointer worth following, over the
    // whole graph: every POISONED row names a row THIS GRAPH badges
    // FAILED, so one hop lands on words to read.
    for row in &rows {
        if let RowStatus::Poisoned { through, .. } = &row.status {
            assert!(
                matches!(common::status_of(&rows, *through), RowStatus::Failed { .. }),
                "{:?} points at {through:?}, which draws {}",
                row.id,
                common::status_of(&rows, *through).badge()
            );
        }
    }

    std::fs::remove_dir_all(&bench.dir).expect("the fixture directory is removable");
}

/// **Every surface that says why a node has no value names the row the
/// tree names** — over one bundle refusal, the chained node and the
/// union that reads it.
///
/// The kernel's standing for `post_a`, whose mate reads the shelf's
/// copy, and for the union is poisoned through the refused shelf, and
/// the graph draws both downstream of it. The properties panel's verdict
/// on a picked face, the
/// placement editor's dropped pick and the blend loader each carry a standing,
/// and each must
/// carry the GRAPH's. The product's gather refusal is drawn by none of
/// them: the status badges the refused copy at its row, and the at-rest
/// badge takes no verdict on a product that did not gather.
#[test]
fn every_surface_names_the_row_the_tree_names_for_a_chained_node() {
    use pncad::document::{NodeStanding, ProductError};
    use pncad::select::{Resolution, ResolveIndeterminate};
    use viewer::blend::{BlendEvent, BlendTool};
    use viewer::nodes::DrawnBody;
    use viewer::placement::{PlacementEditor, PlacementEvent};
    use viewer::session::{FaceSelection, Selection, Standing};

    let tol = Tol::witness();
    let bench = common::asm::bench("panels-agree", tol);
    let boolean = common::asm::store_union(&bench, &[bench.post_a, bench.shelf_i], tol);
    let mut session = common::asm::open_bench(&bench, tol);

    // A face of post_a, selected and held while it still resolves.
    let face = FaceSelection {
        name: bench.post_top.clone(),
        node: bench.post_a,
        body: 0,
    };
    let outcome = session.perform(SessionOp::Select(Selection::Face(face.clone())));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        session.standing().live(),
        "the premise: the picked face resolves before the shelf refuses: {:?}",
        session.standing()
    );
    let mut mate_tool = PlacementEditor::new();
    // The opening pick only chooses the placement.
    mate_tool.pick(session.doc(), face.clone());
    mate_tool.pick(session.doc(), face.clone());
    let index = common::asm::index_of(&session);
    assert_eq!(
        viewer::frame::failed_badge(session.landed_pair()),
        None,
        "a clean run names no failed node"
    );

    common::asm::refuse_shelf_chaining(&mut session, &bench, bench.post_a, bench.post_b);
    let offender = bench.shelf_i;

    let rows = session.node_rows();
    let (doc, ev) = session.landed_pair().expect("landed");
    // The kernel's own standing for each node.
    assert_eq!(
        ev.usable(bench.post_a).err(),
        Some(NodeStanding::Poisoned {
            node: bench.post_a,
            through: offender
        }),
        "the kernel poisons the chained instance through the refused shelf"
    );
    assert_eq!(
        ev.usable(boolean).err(),
        Some(NodeStanding::Poisoned {
            node: boolean,
            through: offender
        }),
        "and the boolean through it too"
    );
    // The graph's answer, which every other surface must carry.
    let drawn = |id| match common::status_of(&rows, id) {
        RowStatus::Poisoned { through, .. } => NodeStanding::Poisoned { node: id, through },
        other => panic!("the graph draws {id:?} downstream, got {other:?}"),
    };
    let post_a = drawn(bench.post_a);
    assert_eq!(
        post_a,
        NodeStanding::Poisoned {
            node: bench.post_a,
            through: offender
        },
        "the graph points post_a at the refused shelf"
    );
    assert_eq!(
        nodes::cause_row(bench.post_a, ev),
        Some(offender),
        "cause_row"
    );

    let indeterminate = |standing| Resolution::Indeterminate(ResolveIndeterminate { standing });
    match session.standing() {
        Standing::Face { resolution, .. } => assert_eq!(
            resolution.as_deref(),
            Some(&indeterminate(post_a)),
            "the properties panel's verdict on the picked face"
        ),
        other => panic!("the face stays selected, got {other:?}"),
    }
    match mate_tool
        .reconcile(session.committed_doc(), (doc, ev))
        .as_slice()
    {
        [
            PlacementEvent::PickLost { resolution, .. },
            PlacementEvent::Reloaded { .. },
        ] => assert_eq!(
            **resolution,
            indeterminate(post_a),
            "the placement editor's dropped pick"
        ),
        other => panic!(
            "the placement editor drops its one pick, then reloads the bundle the chaining changed, \
             got {other:?}"
        ),
    }
    // Each refusal carrying the standing whole says its nodes as the
    // document holds them: post_a by its kind, never `node <tag>`.
    let target = DrawnBody::new(bench.post_a, 0);
    match BlendTool::new().load_all_edges(target, doc, ev, &index) {
        Some(BlendEvent::TargetHasNoValue { standing, .. }) => {
            assert_eq!(standing, post_a, "the blend loader");
        }
        other => panic!("the blend loader refuses post_a, got {other:?}"),
    }
    // The pick index holds post_a undrawn, with its kernel standing, and
    // badges nothing for it: the graph's row, downstream of the refused
    // shelf, is the notice.
    let index = common::index_at(&session, common::asm::delta())
        .expect("a placement with no value does not refuse the index");
    assert!(
        index
            .undrawn()
            .iter()
            .any(|copy| copy.node() == bench.post_a),
        "post_a is held undrawn: {:?}",
        index.undrawn()
    );
    assert_eq!(
        viewer::frame::index_badge(None, Some(&index), session.landed_pair()),
        None,
        "no badge beside the graph's row"
    );

    // The product gather: its value is the kernel's, the graph draws the
    // refused copy downstream of the refused shelf, and the at-rest badge says
    // nothing about it.
    let refused = match session.product_fault() {
        Some(ProductError::Read(
            NodeStanding::Failed { node } | NodeStanding::Poisoned { node, .. },
        )) => *node,
        other => panic!("the gather refuses on a placement, got {other:?}"),
    };
    assert!(
        matches!(common::status_of(&rows, refused), RowStatus::Poisoned { through, .. } if through == offender),
        "the refused copy is drawn downstream of the refused shelf"
    );
    assert_eq!(
        session.at_rest(),
        None,
        "the at-rest badge takes no verdict on a gather refusal; the graph's row carries it"
    );

    // **The failure is loud at its own node and nowhere else**: its
    // box's status indicator, the toolbar badge naming it as a link to
    // the node, and, while the node is selected, the badge at the head
    // of its status (`pane::status::verdict`). Its words are that status's
    // alone (`viewer-rosters.sh`'s `failure-read` census). Every other surface
    // the failure reached is quiet and points at that node. What this
    // test reaches headless is the tone of each row and of the badge.
    let failed: Vec<_> = rows
        .iter()
        .filter(|row| matches!(row.status, RowStatus::Failed { .. }))
        .map(|row| row.id)
        .collect();
    assert_eq!(
        failed,
        [offender],
        "the graph draws the refused shelf alone FAILED"
    );
    for row in &rows {
        let loud = row.tone() == Tone::Actionable;
        assert_eq!(
            loud,
            row.id == offender,
            "{:?} draws {} at {:?}: only the failed row is loud",
            row.id,
            row.status.badge(),
            row.tone()
        );
    }
    let badge = viewer::frame::failed_badge(Some((doc, ev))).expect("a failed run badges");
    assert_eq!(badge.tone(), Tone::Actionable, "the badge is loud");
    let named: Vec<_> = badge
        .said()
        .mentions()
        .filter_map(|mention| mention.node().map(|node| node.id()))
        .collect();
    assert_eq!(
        named, failed,
        "the badge names exactly the rows the graph draws FAILED, none it draws POISONED"
    );
    assert!(
        badge.label().starts_with("failed: "),
        "it says where, never what: {}",
        badge.label()
    );
    assert_eq!(
        viewer::frame::product_badge(session.product_fault(), doc),
        None,
        "the product badge stays silent: the failed badge and the node's status carry it"
    );
    // The held face waits on the refused shelf, said as the graph names
    // it and linked to its node; the standing has no tone of its own, so
    // the Properties pane draws it quiet (`pane::properties`'
    // `verdict_tests`).
    let by = viewer::frame::landed_speaker(Some((doc, ev)));
    let waiting = session
        .standing()
        .said(Some(doc), by)
        .expect("a held face that does not resolve is said");
    assert_eq!(
        waiting
            .mentions()
            .filter_map(|m| m.node().map(|n| n.id()))
            .collect::<Vec<_>>(),
        [offender],
        "the held face names the row carrying the cause: {waiting}"
    );
    assert!(
        waiting.to_string().starts_with("this face waits on ")
            && waiting.to_string().ends_with(", which failed"),
        "{waiting}"
    );

    std::fs::remove_dir_all(&bench.dir).expect("the fixture directory is removable");
}

/// **A document whose only non-`Ok` row is POISONED is not
/// building** — the axis `nodes::has_faults` reads, and the one that
/// is easy to collapse into [`RowStatus::tone`]'s.
///
/// Every other `has_faults` assertion in this tree stands on a
/// document that also carries a `Failed` row, so dropping `Poisoned`
/// from the fault policy — or rewriting that policy as "any
/// actionable row", which is the natural-looking collapse — reddens
/// nowhere but here.
///
/// **Which fixes the shape of the fixture.** A `Poisoned` row's
/// `through` names a row THIS GRAPH badges `Failed`
/// ([`RowStatus::Poisoned`]'s own doc), so no graph can hold a poisoned
/// row, a healthy cause and nothing else — and a graph that did hold a
/// `Failed` row would satisfy the policy through that row instead,
/// which is the case already covered. The one shape that carries this
/// claim is therefore the one the graph draws when the chain does NOT
/// end at a failure: `Poisoned { message: None }`, which
/// `nodes::poisoned_through` mints for exactly that, reporting the
/// broken invariant as absence rather than inventing a cause. `None`
/// is the honest message here for the same reason: the wording
/// `nodes::downstream_wording` writes points at a row that carries the
/// cause, and no row here does.
#[test]
fn a_downstream_failure_alone_is_a_fault_the_reader_cannot_act_on() {
    use pncad::document::RecipeNodeId;
    use viewer::test_support::spoken;

    let row = |id: u64, status: RowStatus| nodes::NodeRow {
        id: RecipeNodeId::new(0, id),
        spoken: spoken(RecipeNodeId::new(0, id), Some("Place")),
        name: "Place".to_owned(),
        which: None,
        placements: Vec::new(),
        status,
        repair_at: None,
        readout: None,
        offers: Vec::new(),
        standing: None,
    };
    let rows = [
        row(1, RowStatus::Ok),
        row(
            2,
            RowStatus::Poisoned {
                through: RecipeNodeId::new(0, 1),
                message: None,
            },
        ),
    ];
    assert!(
        nodes::has_faults(&rows),
        "a row showing someone else's failure still says the document is not building: {rows:?}"
    );
}

/// **An empty value says so on its own row, and the node that refuses
/// it links nowhere.** Each failing arm below names an input that
/// evaluated to a legal value the failing node's own choice does not
/// fit — nothing on the input refused — so its row carries no repair
/// link, and the input's row says what its value is where that is
/// the cause.
///
/// One document, built up: an intersect of two blocks that do not
/// meet, first alone and then under a shell; a
/// split whose tool plane clears the block, with a shell reading its
/// empty side; and a member read indexed past a family's count.
#[test]
fn an_empty_value_reads_empty_and_the_node_refusing_it_links_nowhere() {
    use pncad::document::{
        BooleanValue, Doc, Node, NodeErrorKind, ProfileProgram, SplitSide, TargetAxis, ValuePayload,
    };
    use pncad::select::SplitHalf;
    use viewer::nodes::{Emptiness, EmptyWhy, Readout};

    let tol = Tol::witness();
    let run = |doc: &Doc<ProfileProgram>| {
        let ev = evaluate::<f64>(doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
        let rows = nodes::rows(doc, Some(&ev), &viewer::parts::PartFiles::default());
        (ev, rows)
    };

    let doc: Doc<ProfileProgram> = Doc::empty_derived("tree-empty-readout", tol);
    let block = |doc: &Doc<ProfileProgram>, x: f64| {
        let (doc, profile) = common::inserted(doc, common::rectangle([x, 0.0], 0.02, 0.02), tol);
        common::inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: common::len(0.02),
                slide: pncad::document::straight(),
            },
            tol,
        )
    };
    let (doc, near) = block(&doc, 0.0);
    let (doc, far) = block(&doc, 0.1);
    // The far block in the near one's space, where it was drawn: the
    // operand every combine below reads for it.
    let (doc, far_placed) = crate::fixture::slid(doc, near, far, [0.0; 3]);
    let (doc, apart) = common::inserted(
        &doc,
        Node::Intersect {
            members: Bodies::spelled(vec![near.into(), far_placed.into()]),
        },
        tol,
    );

    // The empty intersect: its row is the only place a reader learns
    // it makes nothing.
    let (ev, rows) = run(&doc);
    assert!(
        matches!(
            ev.usable(apart).ok().map(|value| &value.payload),
            Some(ValuePayload::Boolean(BooleanValue::Empty))
        ),
        "the fixture's blocks do not meet: {:?}",
        ev.stand(apart)
    );
    let row = common::row_of(&rows, apart);
    assert!(matches!(row.status, RowStatus::Ok), "{row:?}");
    assert_eq!(
        row.readout,
        Some(Readout::Empty(Emptiness::Because(EmptyWhy::NothingShared))),
        "an empty boolean says so on its own row"
    );
    assert_eq!(
        Emptiness::Because(EmptyWhy::NothingShared).to_string(),
        "empty: its operands share no material",
        "the phrase a reader sees"
    );
    assert_eq!(
        common::row_of(&rows, near).readout,
        None,
        "a body's `Ok` says everything its value does"
    );

    // A shell of the empty value reads its faces, which ∅ has none of:
    // `EmptyOperand`.
    let shell_of = |doc: &Doc<ProfileProgram>, input: pncad::document::Operand| {
        common::inserted(doc, Node::shell(input, common::len(0.001), Vec::new()), tol)
    };
    let (doc, moved) = shell_of(&doc, apart.into());

    // A tool plane above the block, read off its own geometry: the
    // split's above side is empty, and a shell reading it refuses
    // `EmptyOperand`, naming the split.
    let tool =
        editor_core::test_support::plane_on(&doc, near, [0.0, 0.0, 0.05], [0.0, 0.0, 1.0], tol);
    let (doc, split) = common::inserted(
        &doc,
        Node::Split {
            target: near.into(),
            tool,
        },
        tol,
    );
    let (doc, above) = shell_of(
        &doc,
        pncad::document::Operand::output(split, SplitHalf::Above.port()),
    );

    // Beside them, values with material: a subtract that leaves a
    // body, and a split whose tool plane cuts the block in two.
    let (doc, kept) = common::inserted(
        &doc,
        Node::Subtract {
            from: near.into(),
            tool: far_placed.into(),
        },
        tol,
    );
    let through =
        editor_core::test_support::plane_on(&doc, near, [0.0, 0.0, 0.01], [0.0, 0.0, 1.0], tol);
    let (doc, halved) = common::inserted(
        &doc,
        Node::Split {
            target: near.into(),
            tool: through,
        },
        tol,
    );

    // A three-member family, and a read of member 3.
    let (doc, pattern) = common::row_of_copies(&doc, far, 3, (TargetAxis::X, 0.05), tol);
    let (doc, past) = common::member_read(&doc, pattern, 3, tol);

    let (ev, rows) = run(&doc);
    assert!(
        matches!(
            ev.usable(split).ok().map(|value| &value.payload),
            Some(ValuePayload::Split {
                above: SplitSide::Empty,
                below: SplitSide::Body(_),
            })
        ),
        "the fixture's tool plane clears the block: {:?}",
        ev.stand(split)
    );
    assert_eq!(
        common::row_of(&rows, split).readout,
        Some(Readout::Empty(Emptiness::Half(SplitHalf::Above))),
        "a split with an empty side says which"
    );
    assert_eq!(
        Emptiness::Half(SplitHalf::Above).to_string(),
        "above half empty"
    );
    assert_eq!(
        Emptiness::Half(SplitHalf::Below).to_string(),
        "below half empty"
    );
    assert_eq!(
        common::row_of(&rows, apart).readout,
        Some(Readout::Empty(Emptiness::Because(EmptyWhy::NothingShared))),
        "the intersect still says so under a shell"
    );
    assert_eq!(
        common::row_of(&rows, pattern).readout,
        None,
        "a family's count is authored, and the refusal's words state it"
    );
    assert!(
        matches!(
            ev.usable(kept).ok().map(|value| &value.payload),
            Some(ValuePayload::Boolean(BooleanValue::Body { .. }))
        ),
        "the subtract leaves the block: {:?}",
        ev.stand(kept)
    );
    assert_eq!(
        common::row_of(&rows, kept).readout,
        None,
        "a boolean with a body says everything its value does"
    );
    assert!(
        matches!(
            ev.usable(halved).ok().map(|value| &value.payload),
            Some(ValuePayload::Split {
                above: SplitSide::Body(_),
                below: SplitSide::Body(_),
            })
        ),
        "the tool plane cuts the block: {:?}",
        ev.stand(halved)
    );
    assert_eq!(
        common::row_of(&rows, halved).readout,
        None,
        "a split with two bodies says everything its value does"
    );

    // The arm each row raised, among the three under test.
    let raised = |id| match ev.node_error(id).map(|error| &error.kind) {
        Some(NodeErrorKind::EmptyOperand { input }) => Some(("EmptyOperand", *input)),
        Some(NodeErrorKind::MemberOutOfRange { input, .. }) => Some(("MemberOutOfRange", *input)),
        _ => None,
    };
    let arms = [
        (moved, ("EmptyOperand", apart)),
        (above, ("EmptyOperand", split)),
        (past, ("MemberOutOfRange", pattern)),
    ];
    for (id, (arm, input)) in arms {
        assert_eq!(
            raised(id),
            Some((arm, input)),
            "the fixture raises {arm}: {:?}",
            ev.stand(id)
        );
        let failed = common::row_of(&rows, id);
        assert!(
            matches!(failed.status, RowStatus::Failed { .. }),
            "{arm}: {failed:?}"
        );
        assert_eq!(
            failed.repair_at, None,
            "{arm}: the input it names refused nothing, so the row links nowhere"
        );
    }
}

/// **A placement's constraint rows are its bundle**, in bundle order,
/// each by its address — a mate and the values on the freedoms it
/// leaves; the world, which every document holds and nothing deletes,
/// has no row; and removing the mate through its op writes the bundle
/// whole without it, each freedom it fixed written `0`, so the copy
/// stays pinned and its constraint rows are values alone.
#[test]
fn a_placements_constraint_rows_are_its_bundle() {
    use viewer::nodes::ConstraintRow;

    let tol = Tol::witness();
    let bench = common::asm::bench("auth16-children", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    common::asm::unpin(&mut session, bench.post_b);
    let seat = common::commit_mate_in_one_change(
        &mut session,
        common::asm::seat_op(&bench, bench.post_b, common::asm::middle_seat_values()),
    );

    let rows = session.node_rows();
    assert!(
        rows.iter()
            .all(|row| row.id != pncad::document::RecipeNodeId::WORLD),
        "the world has no row"
    );
    let ids: Vec<_> = crate::fixture::bundle(session.committed_doc(), bench.post_b)
        .iter()
        .map(|c| pncad::document::MateRef::new(bench.post_b, c.id))
        .collect();
    assert_eq!(ids.first(), Some(&seat), "the seat leads post_b's bundle");
    assert_eq!(
        common::constraints_of(&session, bench.post_b),
        ids.into_iter()
            .zip([
                "constraint 1: mate",
                "constraint 2: slide along x value",
                "constraint 3: slide along y value",
                "constraint 4: spin value",
            ])
            .map(|(mate, said)| ConstraintRow {
                mate,
                said: said.to_owned(),
                is_mate: said.ends_with(": mate"),
            })
            .collect::<Vec<_>>(),
        "post_b's constraints are the seat that places it, and its values"
    );
    let shelf: Vec<_> = crate::fixture::bundle(session.committed_doc(), bench.shelf_i)
        .iter()
        .enumerate()
        .map(|(at, c)| ConstraintRow {
            mate: pncad::document::MateRef::new(bench.shelf_i, c.id),
            is_mate: false,
            said: format!(
                "constraint {}: {} value",
                at + 1,
                c.value().expect("the shelf's pin is values").coord.name()
            ),
        })
        .collect();
    assert_eq!(shelf.len(), 6, "the shelf's pin sets every freedom");
    assert_eq!(
        common::constraints_of(&session, bench.shelf_i),
        shelf,
        "the shelf's constraints are the values it stands on"
    );

    let outcome = session.perform(SessionOp::RemoveConstraint { mate: seat });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let bundle = crate::fixture::bundle(session.committed_doc(), bench.post_b);
    assert!(
        bundle.iter().all(|c| c.value().is_some()),
        "the seat is gone, the copy pinned by values: {bundle:?}"
    );
    let rows = session.node_rows();
    assert_eq!(
        common::constraints_of(&session, bench.post_b).len(),
        bundle.len(),
        "the rows are the bundle the door wrote"
    );
    assert_eq!(common::status_of(&rows, bench.post_b), RowStatus::Ok);
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// What a row downstream of a refused placement says: the unlabelled
/// instance by its kind.
const DOWNSTREAM_AT_INSTANCE: &str = "upstream failure at Instance — its status says why";

/// One relation as an edge: the reader, the seat, the node it reads.
type Edge = (
    pncad::document::RecipeNodeId,
    viewer::relations::Seat,
    pncad::document::RecipeNodeId,
);

/// Every node-to-node edge `doc`'s Properties draw, read off each node's
/// reads (`reads`) or off each node's read-by rows, flipped (`read_by`).
fn relation_edges(
    doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
) -> (Vec<Edge>, Vec<Edge>) {
    use viewer::session::Selection;
    let files = viewer::parts::PartFiles::default();
    let index = doc.read_index();
    let (mut reads, mut read_by) = (Vec::new(), Vec::new());
    for node in doc.ids() {
        let related = viewer::relations::relations(doc, index, node, &files);
        for row in related.reads {
            for entry in &row.entries {
                if let Some(Selection::Node(at)) = entry.selects() {
                    reads.push((node, row.seat, at));
                }
            }
        }
        for row in related.read_by {
            for entry in &row.entries {
                let Some(Selection::Node(reader)) = entry.selects() else {
                    panic!("a reader is a node: {entry:?}")
                };
                read_by.push((reader, row.seat, node));
            }
        }
    }
    for edges in [&mut reads, &mut read_by] {
        edges.sort();
        edges.dedup();
    }
    (reads, read_by)
}

/// **Every link the Properties draw has its way back**: over the
/// corpus, a node read at a seat lists its reader at that seat, and a
/// reader listed reads it — no exemption.
///
/// *Breaks if* either direction answers a read the other does not: a
/// seat whose read reaches no node one way (a space's definer), or an
/// exclusion (an instance's own copy) applied on one side only.
#[test]
fn read_by_is_the_inverse_of_reads_over_the_corpus() {
    let mut bad = Vec::new();
    let mut edges = 0;
    for d in crate::corpus::documents()
        .into_iter()
        .chain(crate::corpus::stage6_beside_the_registry())
    {
        let (reads, read_by) = relation_edges(&d.doc);
        edges += reads.len();
        bad.extend(
            reads
                .iter()
                .filter(|e| !read_by.contains(e))
                .map(|e| format!("{}: reads only {e:?}", d.name)),
        );
        bad.extend(
            read_by
                .iter()
                .filter(|e| !reads.contains(e))
                .map(|e| format!("{}: read-by only {e:?}", d.name)),
        );
    }
    assert!(edges > 0, "the corpus has reads to compare");
    assert!(
        bad.is_empty(),
        "{} asymmetries:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// **A held pick whose node an undo took away reads as gone from the
/// document, and quietly** — never as "not a node of the document this evaluation ran
/// over", which describes the run's pairing and asks the person to
/// "evaluate the document the node is in", which they cannot.
///
/// Ev's report, reproduced through the session doors: subtracting two
/// bodies in separate spaces writes a `Place` bringing the tool into the
/// kept body's space, then the subtract, which refuses on this pair. The
/// `Place` is drawn as the failed node's stand-in; a face picked on it
/// and held, and the commit undone, leaves a pick on a node the document
/// no longer holds. The run's standing for it is `NotInDocument`, and
/// the selection's words read the landed document, not the run.
#[test]
fn a_held_pick_on_a_node_an_undo_took_away_reads_as_gone() {
    use pncad::document::{Bodies, BodyRead, Doc, Node, NodeStanding, Operand};
    use pncad::select::Resolution;
    use viewer::session::{BooleanSpec, FaceSelection, Selection};

    let tol = Tol::witness();
    let block = |doc: &Doc<pncad::document::ProfileProgram>, [w, h]: [f64; 2], depth: f64| {
        let (doc, profile) = common::inserted(doc, common::rectangle([0.0, 0.0], w, h), tol);
        common::inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: common::len(depth),
                slide: pncad::document::straight(),
            },
            tol,
        )
    };
    let doc = Doc::empty_derived("vnews-undone-stand-in", tol);
    let (doc, plain) = block(&doc, [0.02, 0.02], 0.02);
    // The block with a clasp that touches it along two upright edges, which
    // refuses the block drawn again
    // (`work/boxfinish/a-body-met-with-itself-refuses-coincident-shell-where-two-of-its-faces-only-touch.md`).
    let at = |doc, w, by: [f64; 2]| {
        let (doc, raw) = block(&doc, [w, w], 0.02);
        crate::fixture::slid(doc, plain, raw, [by[0], by[1], 0.0])
    };
    let (mut doc, mut clasp) = at(doc, 0.08, [-0.02, -0.04]);
    for (w, by) in [(0.06, [-0.04, 0.0]), (0.04, [0.0, -0.02])] {
        let tool;
        (doc, tool) = at(doc, w, by);
        (doc, clasp) = common::inserted(
            &doc,
            Node::Subtract {
                from: clasp.into(),
                tool: Bodies::spelled(vec![BodyRead::plain(Operand::from(tool))]),
            },
            tol,
        );
    }
    let members = [clasp, plain].map(|m| BodyRead::plain(Operand::from(m)));
    let (doc, kept) = common::inserted(
        &doc,
        Node::Union {
            members: Bodies::spelled(members.to_vec()),
        },
        tol,
    );
    let (doc, other) = block(&doc, [0.02, 0.02], 0.02);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let combine = common::named(
        &session,
        BooleanSpec::Subtract {
            from: kept.into(),
            tool: vec![other.into()],
        },
    );

    let outcome = session.perform(combine);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let place = outcome.minted[0];
    let made = outcome.made.expect("the subtract is written");
    let (doc, ev) = session.landed_pair().expect("landed");
    assert!(
        matches!(doc.node(place), Some(Node::Place { .. })),
        "the premise: the commit wrote a Place first"
    );
    assert!(
        nodes::own_error(made, ev).is_some(),
        "the premise: the subtract refuses on this pair"
    );
    let index = common::plate_index(&session);
    let id = *index
        .ids_of_node(place)
        .first()
        .expect("the Place is drawn, as the failed node's stand-in");
    let face = FaceSelection {
        name: index.name_of(id).expect("a drawn patch is named").clone(),
        node: place,
        body: 0,
    };
    session.perform(SessionOp::Select(Selection::Face(face)));
    session.pump();

    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    session.pump();
    let standing = session.standing();
    assert!(
        matches!(
            standing.unresolved(),
            Some(Resolution::Indeterminate(cause))
                if cause.standing == NodeStanding::NotInDocument { node: place }
        ),
        "the premise: the run does not hold the undone Place: {standing:?}"
    );
    let (doc, ev) = session.landed_pair().expect("the undo landed");
    assert!(doc.node(place).is_none(), "undone");
    let by = viewer::frame::landed_speaker(Some((doc, ev))).or_held(session.selection_said());
    let said = standing
        .said(Some(doc), by)
        .expect("a pick that does not resolve is said")
        .to_string();
    assert!(
        said.starts_with("this face was on ") && said.ends_with(", which is not in this document"),
        "{said}"
    );
    assert!(
        !said.contains("evaluation ran over") && !said.contains("Recourse"),
        "no pairing and no impossible recourse: {said}"
    );
    assert_eq!(
        viewer::frame::failed_badge(Some((doc, ev))),
        None,
        "the undo took the failure away, and the badge with it"
    );
}

/// **A held pick whose own feature an undo took away reads as gone
/// from the document**, as [`a_held_pick_on_a_node_an_undo_took_away_reads_as_gone`]'s
/// `Place` does: the undo rolls the document's mint back with the
/// extrude, so the name's minting node reads to the resolution
/// machinery as one this document never minted (`RecipeEditRef::ForeignNode`),
/// which is not the history the person made.
#[test]
fn a_held_pick_on_a_feature_an_undo_took_away_reads_as_gone() {
    use pncad::document::Doc;
    use pncad::select::{Resolution, ResolutionFailure, ResolveError};
    use viewer::session::{FaceSelection, Selection};

    let tol = Tol::witness();
    let mut session =
        common::inline_without_door(Doc::empty_derived("vnews-undone-extrude", tol), tol);
    let extrude = common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    session.pump();
    let index = common::plate_index(&session);
    let id = *index
        .ids_of_node(extrude)
        .first()
        .expect("the extrude is drawn");
    let face = FaceSelection {
        name: index.name_of(id).expect("a drawn patch is named").clone(),
        node: extrude,
        body: 0,
    };
    session.perform(SessionOp::Select(Selection::Face(face)));
    session.pump();
    assert!(session.standing().live(), "the premise: the face resolves");

    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    session.pump();
    let (doc, ev) = session.landed_pair().expect("the undo landed");
    assert!(
        doc.node(extrude).is_none() && !doc.has_minted(extrude),
        "the premise: the undo took the extrude and its mint"
    );
    let standing = session.standing();
    assert!(
        matches!(
            standing.unresolved(),
            Some(Resolution::Failed(ResolutionFailure {
                error: ResolveError::NodeGone { .. },
                ..
            }))
        ),
        "the premise: the name's minting node is gone: {standing:?}"
    );
    let by = viewer::frame::landed_speaker(Some((doc, ev))).or_held(session.selection_said());
    let said = standing
        .said(Some(doc), by)
        .expect("a pick that does not resolve is said")
        .to_string();
    assert!(
        said.starts_with("this face was on ") && said.ends_with(", which is not in this document"),
        "{said}"
    );
    assert!(
        !said.contains("never minted") && !said.contains("Recourse"),
        "no false history and no recourse: {said}"
    );
}

/// **The error `id` itself failed with**: `Some` exactly where its
/// standing is `Failed` (a poisoned node's cause is its ancestor's).
fn own_failure(
    ev: &pncad::document::Evaluation<f64>,
    id: pncad::document::RecipeNodeId,
) -> Option<&pncad::document::NodeError> {
    match ev.usable(id) {
        Err(pncad::document::NodeStanding::Failed { .. }) => ev.node_error(id),
        _ => None,
    }
}

/// The nearest failed ancestor `id` is poisoned through, if it is.
fn poisoned_through(
    ev: &pncad::document::Evaluation<f64>,
    id: pncad::document::RecipeNodeId,
) -> Option<pncad::document::RecipeNodeId> {
    match ev.usable(id) {
        Err(pncad::document::NodeStanding::Poisoned { through, .. }) => Some(through),
        _ => None,
    }
}
