//! **A node's standing: one type, one read, every door.**
//!
//! "This node has no usable value" is one fact with four shapes — the
//! run stopped before it, not a node of this document, failed,
//! poisoned through its nearest failed ancestor — and it is
//! [`NodeStanding`], read by [`Evaluation::usable`]. Each door that
//! needs a node's value refuses with the standing as its payload, under
//! its own subject; none re-spells the arms or their sentences.
//!
//! A reader outside the evaluator cannot re-spell them: the result
//! the evaluator holds is visible inside it alone, and a reader reads
//! what stands for a node (`Evaluation::stand`), its standing, or a
//! failure's own error (`Evaluation::node_error`).
//!
//! The rows:
//!
//! - every standing renders one way through every door that carries
//!   it, each door's subject in front;
//! - no door that runs no hit test says "hit test" for a standing;
//! - the checks registry's placement refusal names the node the repair is
//!   at;
//! - `RunStatus`, the standing's persisted projection, keeps its JSON
//!   words and its key bytes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, insert, len, minted, on_frame, step};
use editor_core::analysis::ParamBox;
use editor_core::clearance::{ClearanceRefusal, ClearanceVerdict, Selection, SelectionRefusal};
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, ChecksConfig, ChecksError, DocEdit, EntityKind, EvalOptions, Evaluation, Halted,
    HitTestError, InterrogateError, NameLookupError, Node, NodePick, NodePickError, NodeStanding,
    NotStanding, Owed, ProfileDoc, RecipeNodeId, Resolution, ResolveIndeterminate, RoleSeg, RunCtx,
    SlotId, denotation, resolve::RunStatus, resolve::VerdictRow, resolve::VerdictVector,
    resolve::body_name, run_checks,
};
use geom_core::Tol;

const DELTA: f64 = 0.1;

fn run(doc: &ProfileDoc, cancel: &CancelToken) -> Evaluation<f64> {
    evaluate::<f64>(doc, None, cancel, &EvalOptions::default(), Tol::witness())
}

/// One document in the three standings.
struct Standings {
    /// The document with `failed`'s extrude degenerate.
    doc: ProfileDoc,
    /// The sketch the extrude reads — it evaluates in every run but
    /// the canceled one.
    profile: RecipeNodeId,
    /// The degenerate extrude.
    failed: RecipeNodeId,
    /// A transform of it, poisoned through it.
    poisoned: RecipeNodeId,
    /// A run of the document before the extrude went degenerate, in
    /// which both nodes built: the picks are built against it.
    good: Evaluation<f64>,
    /// A run of the same document after it did.
    broken: Evaluation<f64>,
}

impl Standings {
    fn new() -> Self {
        let (doc, profile) = on_frame(
            ProfileDoc::empty_derived("node_standing", Tol::witness()),
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
        );
        let (doc, failed) = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        );
        // A world copy of the extrude, poisoned through it once it fails.
        let (doc, poisoned) = fixture::in_world(
            doc,
            failed,
            &editor_core::test_support::shift([2.0, 0.0, 0.0]),
        );
        let good = run(&doc, &CancelToken::new());
        let (doc, _) = step(
            doc,
            DocEdit::SetParam {
                node: failed,
                slot: SlotId::Distance,
                value: len(0.0).into(),
                fresh: Vec::new(),
            },
        );
        let broken = run(&doc, &CancelToken::new());
        Self {
            doc,
            profile,
            failed,
            poisoned,
            good,
            broken,
        }
    }

    /// The failed and poisoned standings, in the broken run.
    fn broken_standings(&self) -> [NodeStanding; 2] {
        [
            NodeStanding::Failed { node: self.failed },
            NodeStanding::Poisoned {
                node: self.poisoned,
                through: self.failed,
            },
        ]
    }
}

/// `door`'s refusal renders as `prefix` followed by the standing's own
/// sentence, exactly.
fn speaks(door: &str, prefix: &str, refusal: &dyn core::fmt::Display, standing: NodeStanding) {
    assert_eq!(
        refusal.to_string(),
        format!("{prefix}{standing}"),
        "{door} renders {standing:?} as its subject and then the standing's own words"
    );
}

/// **A stopped run says of each node whether it settled or was stopped
/// before it**, and no door reads one: they take an [`Evaluation`], where
/// every node has its result. Red if a node a stopped run did not reach
/// reads as one the document lacks, or if one that settled reads as
/// stopped.
#[test]
fn a_stopped_run_says_of_each_node_that_it_was_stopped_before_it() {
    let s = Standings::new();
    let cancel = CancelToken::new();
    cancel.cancel();
    let run = editor_core::test_support::evaluate_to_a_stop::<f64>(
        &s.doc,
        None,
        &cancel,
        &EvalOptions::default(),
        Tol::witness(),
    );
    assert_eq!(run.halted(), Some(Halted::Canceled));
    for node in [s.profile, s.failed, s.poisoned] {
        assert_eq!(run.owed(node), Some(Owed::Stopped));
        let refusal = run.stand(node).expect_err("nothing ran");
        let owed = Owed::Stopped;
        assert_eq!(refusal, NotStanding::Owed { node, owed });
        let said = refusal.to_string();
        for word in ["no result", "canceled", "re-evaluate"] {
            assert!(said.contains(word), "{word:?} in {said}");
        }
        assert_eq!(
            run.reads(&[node]).expect_err("nothing ran"),
            (node, Owed::Stopped)
        );
    }
    let node = RecipeNodeId::new(0, 9999);
    assert_eq!(run.owed(node), None, "no run owes what no document holds");
    assert_eq!(
        run.stand(node).expect_err("it is no node"),
        NotStanding::Settled(NodeStanding::NotInDocument { node })
    );
}

/// **A node that a run was not asked for is neither owed nor missing**:
/// a stopped run of the sketch alone says so of the extrude, and what it
/// hands out of the extrude refuses it as [`NodeStanding::NotAsked`]. Red
/// if it reads as stopped, or as a node the document lacks.
#[test]
fn a_stopped_run_says_of_a_node_nothing_asked_for_that_it_was_not() {
    let s = Standings::new();
    let cancel = CancelToken::new();
    cancel.cancel();
    let run = editor_core::eval::evaluate_reads::<f64>(
        &s.doc,
        &[s.profile],
        None,
        &cancel,
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect_err("it was canceled");
    assert_eq!(run.owed(s.profile), Some(Owed::Stopped));
    let node = s.failed;
    let unasked = NodeStanding::NotAsked { node };
    assert_eq!(run.owed(node), None);
    assert_eq!(
        run.stand(node).expect_err("nothing asked for it"),
        NotStanding::Settled(unasked)
    );
    let read = run.reads(&[node]).expect("it is not owed");
    assert_eq!(read.stand(node).err(), Some(unasked));
}

/// **A door that answers for a whole document says so of a run that was
/// asked for some nodes only**: the checks refuse it by the first node left
/// out, and the comparison of two runs says of that node that it was not
/// asked for, and not that the document has none.
#[test]
fn a_run_of_some_nodes_is_taken_for_no_whole_documents() {
    let s = Standings::new();
    let sketch = editor_core::eval::evaluate_reads::<f64>(
        &s.doc,
        &[s.profile],
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing stops the run")
    .into_evaluation();
    let checks = run_checks(
        &s.doc,
        &sketch,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect_err("the checks are of a whole document");
    let unasked = NodeStanding::NotAsked { node: s.failed };
    assert_eq!(checks, ChecksError::Placement(unasked));
    let summary = editor_core::resolve::verdict_summary(&sketch);
    let of = |node| summary.nodes[&node].status;
    assert_eq!(of(s.profile), editor_core::resolve::RunStatus::Ok);
    assert_eq!(of(s.failed), editor_core::resolve::RunStatus::NotAsked);
}

/// **Every standing renders one way through every door that carries
/// it**, each under that door's own subject: the hit test, the
/// pick-index build, the name lookup, the name read, the resolution
/// verdict, the checks registry, the
/// product gather and the clearance engine's selection (`pncad`'s suite holds the export door
/// to the same shape, and `viewer`'s the duplicate and the blend tool).
/// Each door's payload IS the standing [`Evaluation::usable`] answers,
/// so no door can name a different node, lose `through`, or word the
/// state its own way.
#[test]
fn every_standing_renders_one_way_through_every_door() {
    let s = Standings::new();
    let foreign = RecipeNodeId::new(0, 9999);
    let [failed, poisoned] = s.broken_standings();
    // A run of the sketch alone, which did not ask for the extrude.
    let sketch = editor_core::eval::evaluate_reads::<f64>(
        &s.doc,
        &[s.profile],
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing stops the run")
    .into_evaluation();
    let unasked = NodeStanding::NotAsked { node: s.failed };
    let cases = [
        (&sketch, unasked),
        (&s.broken, failed),
        (&s.broken, poisoned),
        (&s.broken, NodeStanding::NotInDocument { node: foreign }),
    ];

    for (eval, standing) in cases {
        let node = standing.node();
        assert_eq!(
            eval.usable(node).err(),
            Some(standing),
            "the one read answers {standing:?}"
        );

        let hit = body_name(eval, node, 0).expect_err("no table to invert");
        assert_eq!(hit, HitTestError::Standing(standing));
        speaks("the hit test", "hit test: ", &hit, standing);

        let pick =
            NodePick::build(eval, node, 0, DELTA, Tol::witness()).expect_err("no body to index");
        assert_eq!(pick, NodePickError::Standing(standing));
        speaks("the pick-index build", "pick: ", &pick, standing);

        let name = minted(EntityKind::Body, node, RoleSeg::OutputBody);
        let read = denotation(eval, node, &name).expect_err("no table to read");
        assert_eq!(read, InterrogateError::Standing(standing));
        speaks("the name read", "", &read, standing);
    }

    // The checks registry and the gather read the document's
    // placements: the world copy is a placement poisoned through the
    // failed extrude.
    let (placed, placement) = (s.doc.clone(), s.poisoned);
    {
        let eval = run(&placed, &CancelToken::new());
        let standing = NodeStanding::Poisoned {
            node: placement,
            through: s.failed,
        };
        let checks = run_checks(
            &placed,
            &eval,
            &ChecksConfig::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect_err("a placement with no value refuses the registry");
        assert_eq!(checks, ChecksError::Placement(standing));
        speaks(
            "the checks registry",
            "checks: a counted body: ",
            &checks,
            standing,
        );
        let gather = editor_core::product(&placed, &eval, Tol::witness())
            .expect_err("a placement with no value refuses the gather");
        speaks(
            "the product gather",
            "product: the body the slot reads: ",
            &gather,
            standing,
        );
    }

    // The gather over the run that did not ask for what the slot reads.
    let standing = NodeStanding::NotAsked { node: s.poisoned };
    let gather = editor_core::product(&s.doc, &sketch, Tol::witness())
        .expect_err("nothing asked for the copy");
    speaks(
        "the product gather",
        "product: the body the slot reads: ",
        &gather,
        standing,
    );

    // The clearance engine replays the document itself.
    let leaf = ParamBox::from_axes(std::collections::BTreeMap::new());
    for standing in [
        failed,
        poisoned,
        NodeStanding::NotInDocument { node: foreign },
    ] {
        let sel = Selection::body_of(standing.node());
        let report = crate::fixture::dials_clearance(
            &s.doc,
            &leaf,
            &sel,
            &sel,
            editor_core::clearance::ClearanceBound::at_least(0.1),
            Tol::witness(),
        );
        let ClearanceVerdict::Refused(ClearanceRefusal::Selection(refusal)) = report.verdict()
        else {
            panic!(
                "{standing:?}: a selection refusal, got {:?}",
                report.verdict()
            );
        };
        assert_eq!(refusal, &SelectionRefusal::NodeDidNotBuild(standing));
        speaks(
            "the clearance selection",
            "the selection has no faces to measure a clearance between in this leaf's replay: ",
            refusal,
            standing,
        );
    }

    // The resolution verdict, over a name each standing's node mints:
    // a foreign id's name is `NodeGone` rather than indeterminate.
    for (eval, standing) in [
        (&s.broken, s.broken_standings()[0]),
        (&s.broken, s.broken_standings()[1]),
    ] {
        let name = minted(EntityKind::Body, standing.node(), RoleSeg::OutputBody);
        let verdict = crate::fixture::resolve_at_mint(RunCtx { doc: &s.doc, eval }, &name);
        let Resolution::Indeterminate(cause) = verdict else {
            panic!("{standing:?}: the reference is indeterminate, got {verdict:?}");
        };
        assert_eq!(cause, ResolveIndeterminate { standing });
        speaks(
            "the resolution verdict",
            "the reference is indeterminate until its minting node evaluates: ",
            &cause,
            standing,
        );
    }

    // The name lookup, over picks built while both nodes had a value:
    // the later runs of the same document are admitted by the pairing
    // and refused by the standing.
    for (node, broken_standing) in [s.failed, s.poisoned].into_iter().zip(s.broken_standings()) {
        let pick = NodePick::build(&s.good, node, 0, DELTA, Tol::witness()).expect("it built");
        for refusal in [
            pick.patch_names(&s.broken).expect_err("no table"),
            pick.boundary_names(&s.broken).expect_err("no table"),
        ] {
            assert_eq!(refusal, NameLookupError::Standing(broken_standing));
            speaks(
                "the name lookup",
                "name lookup: ",
                &refusal,
                broken_standing,
            );
        }
    }
}

/// **The checks registry's placement refusal names the node the repair
/// is at.** A placement with no value refuses the registry; a poisoned
/// placement's repair is upstream, at the failure that poisoned it, and
/// a failed placement's is its own. The refusal carries the standing,
/// so it says which.
#[test]
fn the_checks_placement_refusal_names_the_node_the_repair_is_at() {
    let s = Standings::new();
    let (placed, placement) = (s.doc.clone(), s.poisoned);
    let ev = run(&placed, &CancelToken::new());
    let refusal = run_checks(
        &placed,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect_err("a poisoned placement refuses the registry");
    assert_eq!(
        refusal,
        ChecksError::Placement(NodeStanding::Poisoned {
            node: placement,
            through: s.failed
        })
    );
    assert!(
        refusal.to_string().contains(&format!(
            "the repair is upstream, at node {}",
            test_utils::refusal::tag(s.failed.0.digest())
        )),
        "{refusal}"
    );

    // A failed placement: an instance, its own placement, whose part
    // this evaluation has no resolver to fetch.
    let (doc, placement) = insert(
        ProfileDoc::empty_derived("node_standing_checks", Tol::witness()),
        crate::fixture::mated_instance(editor_core::DocRef {
            id: editor_core::DocumentId::derive("node_standing_checks_part"),
            pin: editor_core::ContentPin([7; 32]),
        }),
    );
    let ev = run(&doc, &CancelToken::new());
    let standing = NodeStanding::Failed { node: placement };
    let refusal = run_checks(
        &doc,
        &ev,
        &ChecksConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect_err("a failed placement refuses the registry");
    assert_eq!(refusal, ChecksError::Placement(standing));
    speaks(
        "the checks registry",
        "checks: a counted body: ",
        &refusal,
        standing,
    );
}

/// **No door that runs no hit test says it ran one.** The pick-index
/// build (`NodePick::build`, `build_all`) and the name doors
/// (`patch_names`, `boundary_names`) read a node's value and a table;
/// a standing refusal out of them names the standing under their own
/// subject. The viewer forwards these sentences whole into its pick
/// banner, where "hit test:" would report an event that did not
/// happen.
#[test]
fn no_standing_refusal_says_hit_test_outside_the_hit_test() {
    let s = Standings::new();
    let mut said: Vec<String> = Vec::new();
    for standing in s.broken_standings() {
        let node = standing.node();
        said.push(
            NodePick::build(&s.broken, node, 0, DELTA, Tol::witness())
                .expect_err("no body")
                .to_string(),
        );
        said.push(
            NodePick::build_all(&s.broken, node, DELTA, Tol::witness())
                .expect_err("no body")
                .to_string(),
        );
        let pick = NodePick::build(&s.good, node, 0, DELTA, Tol::witness()).expect("it built");
        said.push(
            pick.patch_names(&s.broken)
                .expect_err("no table")
                .to_string(),
        );
        said.push(
            pick.boundary_names(&s.broken)
                .expect_err("no table")
                .to_string(),
        );
    }
    assert_eq!(said.len(), 8, "four doors, two standings");
    for text in &said {
        assert!(
            !text.contains("hit test"),
            "a door that ran no hit test: {text}"
        );
    }
}

/// **`RunStatus` keeps its JSON words and its key bytes.** It is the
/// standing's persisted projection — `Ok`, or the standing's kind with
/// `NotInDocument` spelled `Absent` — carried by the ε audit's
/// cross-process summary and by every certified leaf's verdict-vector
/// key. Both are pinned as literals, and a run's own rows are read
/// through the one door, so a standing mapped to the wrong status, a
/// word that moved, or a key byte that moved reds here.
#[test]
fn run_status_round_trips_its_json_and_keeps_its_key_bytes() {
    for (status, word) in [
        (RunStatus::Ok, "\"Ok\""),
        (RunStatus::Failed, "\"Failed\""),
        (RunStatus::Poisoned, "\"Poisoned\""),
        (RunStatus::Absent, "\"Absent\""),
        (RunStatus::NotAsked, "\"NotAsked\""),
    ] {
        let json = serde_json::to_string(&status).expect("serializes");
        assert_eq!(json, word, "{status:?}'s word");
        let back: RunStatus = serde_json::from_str(&json).expect("deserializes");
        assert_eq!(back, status, "{status:?} round-trips");
    }

    let s = Standings::new();
    let outcomes: Vec<(RecipeNodeId, RunStatus)> = VerdictVector::of(&s.broken)
        .rows
        .iter()
        .map(|row| (row.node, row.outcome))
        .collect();
    assert!(
        outcomes.contains(&(s.profile, RunStatus::Ok)),
        "{outcomes:?}"
    );
    assert!(
        outcomes.contains(&(s.failed, RunStatus::Failed)),
        "{outcomes:?}"
    );
    assert!(
        outcomes.contains(&(s.poisoned, RunStatus::Poisoned)),
        "{outcomes:?}"
    );

    let key = VerdictVector {
        rows: [
            RunStatus::Ok,
            RunStatus::Failed,
            RunStatus::Poisoned,
            RunStatus::Absent,
        ]
        .into_iter()
        .zip(1..)
        .map(|(outcome, id)| VerdictRow {
            node: RecipeNodeId::new(0, id),
            outcome,
            verdicts: Vec::new(),
            named: Vec::new(),
        })
        .collect(),
    }
    .key();
    assert_eq!(
        key.0, 1_427_309_612_951_207_874_737_979_910_412_153_159,
        "the four outcomes' key bytes"
    );
}
