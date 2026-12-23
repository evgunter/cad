//! **A node's standing: one type, one read, every door.**
//!
//! "This node has no usable value" is one fact with four shapes — the
//! run stopped before it, not a node of this document, failed,
//! poisoned through its nearest failed ancestor — and it is
//! [`NodeStanding`], read by [`Evaluation::usable`]. Each door that
//! needs a node's value refuses with the standing as its payload, under
//! its own subject; none re-spells the arms or their sentences.
//!
//! The rows:
//!
//! - the census: every reader of a node's result in shipped `src` goes
//!   through the one read, or is listed with its reason;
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
use editor_core::{
    CancelToken, ChecksConfig, ChecksError, DocEdit, EntityKind, EvalOptions, Evaluation,
    HitTestError, InterrogateError, NameLookupError, Node, NodePick, NodePickError, NodeStanding,
    ProfileDoc, RecipeNodeId, Resolution, ResolveIndeterminate, RoleSeg, RunCtx, RunStatus, SlotId,
    VerdictRow, VerdictVector, body_name, denotation, evaluate, run_checks,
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
    /// A run of the same document canceled before any node ran.
    canceled: Evaluation<f64>,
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
            },
        );
        // A world copy of the extrude, poisoned through it once it fails.
        let (doc, poisoned) = fixture::in_world(
            doc,
            failed,
            &editor_core::Frame::translation([2.0, 0.0, 0.0]),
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
        let cancel = CancelToken::new();
        cancel.cancel();
        let canceled = run(&doc, &cancel);
        Self {
            doc,
            profile,
            failed,
            poisoned,
            good,
            broken,
            canceled,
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
    let cases = [
        (&s.broken, failed),
        (&s.broken, poisoned),
        (&s.broken, NodeStanding::NotInDocument { node: foreign }),
        (&s.canceled, NodeStanding::NotEvaluated { node: s.failed }),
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
    // failed extrude in the broken run, and one with no result in the
    // canceled run.
    let (placed, placement) = (s.doc.clone(), s.poisoned);
    let cancel = CancelToken::new();
    cancel.cancel();
    for (eval, standing) in [
        (
            run(&placed, &CancelToken::new()),
            NodeStanding::Poisoned {
                node: placement,
                through: s.failed,
            },
        ),
        (
            run(&placed, &cancel),
            NodeStanding::NotEvaluated { node: placement },
        ),
    ] {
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

    // The clearance engine replays the document itself, so its
    // standings are the uncanceled run's.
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
    // a foreign id's name is `NodeGone` rather than indeterminate, so
    // the unevaluated standing is the canceled run's.
    let unevaluated = NodeStanding::NotEvaluated { node: s.failed };
    for (eval, standing) in [
        (&s.broken, s.broken_standings()[0]),
        (&s.broken, s.broken_standings()[1]),
        (&s.canceled, unevaluated),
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
        for (eval, standing) in [
            (&s.broken, broken_standing),
            (&s.canceled, NodeStanding::NotEvaluated { node }),
        ] {
            for refusal in [
                pick.patch_names(eval).expect_err("no table"),
                pick.boundary_names(eval).expect_err("no table"),
            ] {
                assert_eq!(refusal, NameLookupError::Standing(standing));
                speaks("the name lookup", "name lookup: ", &refusal, standing);
            }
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
/// `NotEvaluated` spelled `Absent` — carried by the ε audit's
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
    assert!(
        VerdictVector::of(&s.canceled)
            .rows
            .iter()
            .all(|row| row.outcome == RunStatus::Absent),
        "a canceled run's rows are absent"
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
        })
        .collect(),
    }
    .key();
    assert_eq!(
        key.0, 178_193_576_661_365_722_920_786_752_962_532_883_911,
        "the four outcomes' key bytes"
    );
}

/// Hits of one reader of a node's result in `code`: the type's name as
/// a whole word — every path to it names it, an alias included, since
/// `use … NodeResult as R` spells it — plus the poisoned arm's own
/// accessor and [`Evaluation::result`] called with an id.
fn reads(code: &str) -> usize {
    let name = "NodeResult";
    let named = code
        .match_indices(name)
        .filter(|&(at, _)| test_utils::source::word_at(code, at, name))
        .count();
    let through = code.matches(".poisoned_through(").count();
    let result = code.matches(".result(").count() - code.matches(".result()").count();
    named + through + result
}

/// **Every reader of a node's result outside the one read, and why.**
///
/// A file here names `NodeResult` or reads [`Evaluation::result`]
/// because it needs what the standing does not carry — a failed node's
/// own error, a value's payload beside a failure's kind — or because it
/// is where results are written or re-exported. A file is a reader when
/// [`reads`] hits its shipped code ([`shipped`]: its `#[cfg(test)]`
/// items are not read); a new reader reds, and the answer is to read
/// through `Evaluation::usable` or to give the file its line here. A
/// listed file that stops reading is not a red.
const READERS: [(&str, &str); 30] = [
    (
        "crates/editor-core/src/eval/store.rs",
        "a drive's node store holds a node's result whole, value or refusal, as the run \
         that made it left it, and hands it back to the run that reaches its keys; it \
         counts its refusals for its size, and reads no value",
    ),
    // A node evaluated once per member whose members are no one value
    // (`NodeResult::Members`, D10 `[repetition]`) has no standing value,
    // so these read its result for what a family carries.
    (
        "crates/editor-core/src/checks/at_rest.rs",
        "a per-member gap assertion holds at each member: the rows read the result's \
         members (`NodeResult::members`), or the one value of an assertion evaluated once",
    ),
    (
        "crates/editor-core/src/checks/pieces.rs",
        "the connectedness walk counts every body of a finished evaluation, a family's member \
         by member (`NodeResult::members`), and passes over a node with no value: a counted \
         body's missing value is refused by its standing first (`Evaluation::built`)",
    ),
    (
        "crates/editor-core/src/checks.rs",
        "the coincidence rows and the carried rows of every evaluated node, a family's \
         among them: they read the result's coincidences and carry \
         (`NodeResult::coincidences`, `NodeResult::carry`), which a family holds as its \
         members' and a value as its own",
    ),
    (
        "crates/editor-core/src/coincide/replay.rs",
        "the replay reads the rows a node decided, a family's being its members' in member \
         order (`NodeResult::coincidences`); a node with none answers why through its \
         standing (`why_no_value`)",
    ),
    (
        "crates/editor-core/src/names/select.rs",
        "a selection is refused on a family read whole, of bodies or of anything else: it \
         asks the result whether it holds members (`NodeResult::members`)",
    ),
    (
        "crates/editor-core/src/resolve/vdiff.rs",
        "the verdict diff, summary and vector read every evaluated node's logs, a family's \
         being its members' (`NodeResult::verdicts`, `NodeResult::marks`), so a family's \
         verdicts persist as its `Family` value's did",
    ),
    (
        "crates/editor-core/src/eval/members.rs",
        "the per-member schedule (D10 `[repetition]`) is the evaluator's at one value of the \
         indices: it holds the result map as the evaluator writes it, stands each member's \
         results over it (a member's result where it has one, carrying the family it \
         stands for, a failure poisoning its readers), and reads each \
         member's own result to write the family's: its values, or the refusal the family \
         refuses with naming the member (`MemberRefused`)",
    ),
    (
        "crates/editor-core/src/eval/mod.rs",
        "the home: the evaluator writes every result, and `usable_in` is the one ladder, \
         `stand_in` over it answering a value or a family for a node's reads and a finished \
         evaluation's view (`Evaluation::stand`); \
         `eval_node` writes what a node left in the symbolic session onto the result it made; \
         `chains_of` reads each node's reach (`Reach::node`), no result; the \
         test-support hand-built evaluation takes its result map whole; the solve reads each \
         placement's answer off the evaluation (`SolvedPoses::of`): its value's motion, or the \
         mate fault a FAILED placement carries, a standing and not a value (a node's space is \
         the recipe's, `Doc::node_space`, and no value is read for it); it hands the result \
         map to the per-member schedule (`eval/members.rs`) and writes the family's refusal it \
         returns; a profile lane hands its result map whole as the nominal document's \
         (`ProfileLane::nominal_results`); an evaluation bound to its build of record \
         (`RecordBinding`) walks the record's stored result map, which has no evaluation to \
         ask `usable` of, for the nodes that themselves FAILED, not the ones poisoned through \
         them, and writes `RecordRefused` at each node the record built no value at",
    ),
    (
        "crates/editor-core/src/eval/wire.rs",
        "an op reads no result map: it reads a view of its node's reads (`wire::reads`), \
         built from what stands as `stand_in` reads it; the clearance's verifier reads the \
         `f64` rebuild's own map (`Witnessing`), a seat's content key off its result \
         (`Witnessing::read`) and its body through `stand_in`",
    ),
    (
        "crates/editor-core/src/eval/results.rs",
        "a reader's results, the evaluator's map or another reader's with a few entries \
         replaced, hand back each entry as it is held; a projected read's leave out a \
         FAILED entry and a family, which `value_as` answers as it answers an absent one",
    ),
    (
        "crates/editor-core/src/eval/measure.rs",
        "the observed binding holds the result map by type, as the op wiring does, and reads \
         a measure's row only through `usable_in`",
    ),
    ("crates/editor-core/src/lib.rs", "re-exports the type"),
    (
        "crates/pncad/src/document.rs",
        "re-exports the type on the public surface",
    ),
    (
        "crates/pncad/src/analysis.rs",
        "the nominal clearance door reads each assertion's report off its value and, for one \
         that has none, its own error's words",
    ),
    (
        "crates/editor-core/src/drive.rs",
        "reads a failed node's escalation log, which the standing does not carry",
    ),
    (
        "crates/editor-core/src/stackup.rs",
        "a measure's sensitivity reads the failed node's own error to tell the guided \
         replay's refusal from the measure's (`unread_measure`)",
    ),
    (
        "crates/editor-core/src/mate/corner.rs",
        "the corner frame evaluates the document itself and reads the body's own value \
         before placement; anything else is its `Unevaluated` refusal",
    ),
    (
        "crates/editor-core/src/mate/unobservable.rs",
        "the unobservable-value report reads a placement's own value, and says nothing of one \
         that has none",
    ),
    (
        "crates/editor-core/src/clearance.rs",
        "a clearance seat's body and its recorded contacts are a value's, or a family of \
         bodies' at its place: they read the family through the one door \
         (`node_output_body`, `NodeResult::carry`) where the standing is `Members`",
    ),
    (
        "crates/editor-core/src/names/interrogate.rs",
        "the interrogators read a family's member values and output bodies: a family is no \
         one value, so its result's members and its gathered bodies are read \
         (`member_value`, `node_output_body`)",
    ),
    (
        "crates/editor-core/src/product.rs",
        "the product and a node's body sources read a family of bodies through the one door \
         (`FamilyResult::bodies`, `node_sources`), and a door's census off a value's or a \
         family's carry (`NodeResult::carry`)",
    ),
    (
        "crates/editor-core/src/resolve/pick.rs",
        "the pick door keys its memo by a node's content and naming keys, a value's or a \
         family's (`NodeResult::content_key`, `NodeResult::naming_key`)",
    ),
    (
        "crates/editor-core/src/test_support.rs",
        "the test helper `gathered` reads a family's bodies through the one door",
    ),
    (
        "crates/pncad/src/export.rs",
        "an export of a family refuses as several bodies, naming the family's kind, which it \
         reads off the family the `Members` standing names",
    ),
    (
        "crates/pncad-py/src/py/value.rs",
        "`Evaluation.value` answers a family of bodies as its gathered bodies and members, \
         read off the family the `Members` standing names",
    ),
    (
        "crates/viewer/src/display.rs",
        "a free move's space admits a family of bodies, which stands as its members do: it \
         asks the family the `Members` standing names whether it is one of bodies",
    ),
    (
        "crates/viewer/src/nodes.rs",
        "the tree row renders a failed node's own error and links the node its error names \
         for repair, and a poisoned row renders its source's",
    ),
    (
        "demos/tour/src/chaintol.rs",
        "prints a failed node's typed kind, as a consumer of the public result enum",
    ),
    (
        "crates/editor-core/src/eval/parts.rs",
        "moves the failure behind a failed or poisoned piece of the part's product out of the part's \
         evaluation, which the standing does not carry; and walks the part build's whole result \
         map for the nodes that themselves FAILED, the refusals its record carries, where \
         `usable` answers only a node it is asked about",
    ),
];

/// **`code` with every `#[cfg(test)]` item blanked**: what the census
/// counts is shipped code, and a test module in a `src` file (a stub
/// building a result, a test destructuring one) ships nothing. The
/// item's extent is `test_utils::source::attributed_extent`'s.
fn shipped(code: &str) -> String {
    let mut out = code.to_owned();
    let mut from = 0;
    while let Some(at) = out[from..].find("#[cfg(test)]").map(|i| from + i) {
        let span = test_utils::source::attributed_extent(&out, at)
            .unwrap_or(at..at + "#[cfg(test)]".len());
        let blank: String = out[span.clone()]
            .chars()
            .map(|c| if c == '\n' { '\n' } else { ' ' })
            .collect();
        out.replace_range(span.clone(), &blank);
        from = span.end;
    }
    out
}

/// **The census.** Every file of shipped `src` — each crate's and each
/// demo's — whose code reads a node's result other than through
/// [`Evaluation::usable`] is in [`READERS`] with its reason.
///
/// Blind spot: a read that never names the type nor calls
/// `Evaluation::result` — `ev.nodes.get(&id)` followed by a method on
/// the unnamed result. `Evaluation::nodes` stays `pub` (its readers in
/// every crate's tests would all move for a rule `result()` would
/// still leave open), so that shape is swept by hand in the PR.
#[test]
fn every_node_result_reader_goes_through_usable_or_is_listed() {
    let root = test_utils::source::repo_root(env!("CARGO_MANIFEST_DIR"));
    let mut unlisted: Vec<String> = Vec::new();
    let mut home_read = false;
    for parent in ["crates", "demos"] {
        for entry in std::fs::read_dir(root.join(parent)).expect("listing") {
            let src = entry.expect("dir entry").path().join("src");
            if !src.is_dir() {
                continue;
            }
            for path in test_utils::source::rust_sources(&src) {
                let text = std::fs::read_to_string(&path).expect("readable source file");
                if reads(&shipped(&test_utils::source::code_only(&text))) == 0 {
                    continue;
                }
                let rel = path
                    .strip_prefix(&root)
                    .expect("a walked file lies under the root")
                    .to_string_lossy()
                    .replace('\\', "/");
                home_read |= rel == "crates/editor-core/src/eval/mod.rs";
                if !READERS.iter().any(|&(file, _)| file == rel) {
                    unlisted.push(rel);
                }
            }
        }
    }
    // The evaluator writes every result: a walk that does not find it
    // there has gone blind, not clean.
    assert!(
        home_read,
        "the census no longer finds the evaluator's own reads in eval/mod.rs"
    );
    assert!(
        unlisted.is_empty(),
        "a node's result is read somewhere other than `Evaluation::usable`; read it \
         through that door, or give the file its line in `READERS` with a reason: \
         {unlisted:#?}"
    );
}

/// The census's needle sees an aliased import, a module-qualified path
/// and the accessor, and not a longer identifier or the no-argument
/// `result()` of another type.
#[test]
fn the_census_needle_sees_every_path_to_the_result() {
    for (code, want) in [
        (
            "use crate::eval::NodeResult as R; match r { R::Ok(_) => 1 }",
            1,
        ),
        ("match x { Some(d::NodeResult::Failed(e)) => e }", 1),
        ("ev.result(id).and_then(|r| r.poisoned_through())", 2),
        ("r.poisoned_through()", 1),
        ("ev.result(id)", 1),
        ("probe.result()", 0),
        ("NodeResultish::Ok", 0),
        ("MyNodeResult", 0),
    ] {
        assert_eq!(reads(code), want, "{code}");
    }
}
