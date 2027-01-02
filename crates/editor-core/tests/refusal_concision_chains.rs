//! **Every refusal the feature tree draws fits where it is drawn.**
//!
//! The feature tree's fault line and the status line render a failed
//! node's `NodeError` `Display` verbatim, so each `NodeErrorKind` arm is
//! a sentence the person holding the mouse reads, and a forwarding arm
//! (`Extrude(e)`, `Split(e)`, `Mate(fault)`, …) reads the forwarded
//! refusal's own sentence inside its wrapper. These rows render every
//! `NodeErrorKind` arm, and the arms of what it forwards as far as the
//! next paragraph says, the way the viewer draws it — `node 5 failed:`
//! and the wrapper included — on a representative payload, and hold
//! each to the budget [`refusal_concision`](crate::refusal_concision) states.
//!
//! **What "every arm" covers.** Every `NodeErrorKind` arm has a row.
//! A forwarding arm's payload is welded level by level, as deep as
//! `forward` names a roster: `Split(e)` to `SplitError`'s arm and on to
//! the stage refusal it carries, `SelectResolve` to `ResolveError` and a
//! vanished name's `Diagnosis` (`every_forwarded_arm_has_a_row`). Below
//! a level's last roster — an `EulerOpError` inside `ExtrudeError::Op` —
//! a refusal is
//! rendered on one representative arm. The arms `forward` files as
//! unwelded (the D10-held mate, pose, part and placement refusals, and
//! the Boolean's) render here on samples, each citing its row.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::NodeStanding;
use editor_core::{NodeError, NodeErrorKind, RecipeNodeId, StoodBy};
use test_utils::refusal::Admission;
use test_utils::refusal::tagged;

/// A `NodeErrorKind` as the feature tree's fault line draws it.
pub(crate) fn as_the_viewer_shows_it(kind: NodeErrorKind) -> String {
    NodeError {
        node: RecipeNodeId::new(0, tagged(5)),
        kind,
        escalations: std::sync::Arc::new(Vec::new()),
        verdicts: std::sync::Arc::default(),
        marks: std::sync::Arc::default(),
        sym: std::sync::Arc::default(),
        keys: None,
    }
    .to_string()
}

/// The rows that may name an arena key: each reports a corrupt body, a
/// kernel invariant or a kernel finding, where the key is what the bug
/// report needs. Every other row names what it is about in words.
const KERNEL_KEYED: &[&str] = &[];

/// The rows admitted over the word budget, each at a ceiling and filed
/// with its owner: a row over its ceiling is red. A row that shortens
/// under its ceiling is not; the ceiling is a bound, not a pin.
const OVER_BUDGET: &[(&str, usize)] = &[
    // work/profile/profile-refusals-say-what-they-mean.md
    ("Profile/ArcBelowSceneResolution", 85),
    // work/profile/a-valued-anchor-fit-recourse-puts-two-corner-sentences-over-budget.md
    ("ProfileReplay/Path/NoCornerOfPair(two)", 80),
    ("ProfileReplay/Path/NoCornerOfPair(swallow and anchor)", 83),
    ("ProfileReplay/Path/NoCornerForFillet(turn, leg)", 77),
];

/// The clause labels a surface legitimately opens with that read, by
/// shape, like a stage prefix — a clause with no word only a sentence
/// has — each on the row namespace whose surface writes it. A label
/// here is English the person reads, not a pipeline stage.
pub(crate) const ALLOWED_LABELS: &[(&str, &str)] = &[
    // A check finding's labels as its own `Display` says them, with no
    // document at hand (`check connectedness: body 000000000004: …`):
    // the check the person ran, named as the menu names it, and the body
    // it found, by its variable's tag.
    ("Check/", "check at-rest"),
    ("Check/", "check connectedness"),
    ("Check/", "body 000000000004"),
    // The mate solve names the constraint it refused (`constraint #9 of
    // node 7: …`).
    ("Mate/", "constraint #9 of node 000000000007"),
    // A pair's corner list names each corner it could not fillet.
    ("ProfileReplay/Path/NoCornerOfPair(", "at corner"),
];

/// The rows whose stage prefix is filed with its owner, each with the
/// one prefix it may still carry. An exact row id and an exact label:
/// a new prefix on the same row, or the same prefix on another row, is
/// still red.
pub(crate) const FILED: &[(&str, &str)] = &[
    // A stage for a subject (`<gerund> … refused:`), each on its
    // owner's row:
    // work/hone/reach-refusals-short-of-the-shape-guard.md
    (
        "Split/Reduce/CrossingInsertion",
        "inserting the plane crossing on edge 4294967295v1   refused",
    ),
    // work/lathe/carve-refusals-short-of-the-shape-guard.md
    (
        "Revolve/VoidInsertion",
        "inserting the cavity of hole loop 1 refused",
    ),
    // work/profile/paths-refusals-short-of-the-shape-guard.md
    (
        "Profile/TangentialContact",
        "tangential contact between loop 0 segment 1 and loop 0 segment 3",
    ),
    (
        "Profile/RayCastingExhausted",
        "containment of loop 1 in loop 0",
    ),
    // work/hone/reach-refusals-short-of-the-shape-guard.md
    (
        "Split/Join/SectionInvariant",
        "curved-section invariant at face 4294967295v1",
    ),
    (
        "Boolean/Join/SectionInvariant",
        "curved-section invariant at face 4294967295v1",
    ),
    // work/lathe/carve-refusals-short-of-the-shape-guard.md
    ("Blend/SurgeryInvariant", "at face 4294967295v1"),
    // work/chrome/unowned-viewer-refusals-short-of-the-shape-guard.md
    (
        "Naming/SplitLineage",
        "split lineage of edge 4294967295v1 cycles",
    ),
];

/// Row namespaces admitted a prefix by namespace rather than row by
/// row, each with the one label its rows may carry, and — where the
/// flag says so — leave to name a key. Any other prefix, a `Debug`
/// struct, or a row outside the namespace is still red.
pub(crate) const FILED_NAMESPACES: &[(&str, &str, bool)] = &[];

/// The split rows that may still offer "declare", which a split has no
/// door for, each filed with its owner (the note above `FILED`'s
/// `EllipseInvalid` entries).
pub(crate) const FILED_DECLARE: &[&str] = &[];

/// The rows that render a key or a hex id, by exact row id and the
/// exact span, each filed with its owner.
pub(crate) const ADMISSIONS: &[Admission<'static>] = &[
    // A document named by its hex id: the reference loop.
    Admission {
        row: "Part/ReferenceCycle",
        span: "11c1eee0e02516b19e263d060a3c9f80@9515831d455a",
        filed: "work/doctail/part-refusals-name-documents-by-hex-id.md",
    },
];

/// The rows that state no recourse — no `Recourse:`, no "There is no way
/// through", and none of the shared unlabelled repairs — by exact row
/// id, grouped under the row that files them with their owner.
pub(crate) const FILED_NO_RECOURSE: &[&str] = &[
    // wire-refusals-short-of-the-shape-guard (closed with WIRE: docs/doc-ledger/wire-leaves-the-tracker.md)
    "AssertionDimension",
    "DegenerateDirection",
    "EmptyOperand",
    "MeasureRefUnreadable/Readback",
    // `NodeStanding`'s failed and poisoned repairs, which a mate
    // cluster's refusal makes false:
    // work/doctail/kernel-standing-names-a-cluster-refused-node-as-its-own-failure.md
    "MeasureRefUnreadable/NodeFailed",
    "MeasureRefUnreadable/NodePoisoned",
    "MissingInput",
    "ParamBox/AxisUnbound/Unrepresentable",
    "ParamBox/UnknownParam",
    // wire-refusals-short-of-the-shape-guard (closed with WIRE: docs/doc-ledger/wire-leaves-the-tracker.md)
    "ShellLaneUnsupported",
    "ToleranceConflict",
    "UnschedulableCycle",
    "WrongOperand",
    // work/profile/paths-refusals-short-of-the-shape-guard.md
    "Profile/DegenerateSegment",
    "Profile/EmptyLoop",
    "Profile/NearFullArc",
    "Profile/NonSimple",
    "Profile/RayCastingExhausted",
    "Profile/TangencyContradicted",
    // Its sample is `Profile/NonSimple`'s refusal, which is filed above.
    "RepeatedProfile",
    "ProfileReplay/Path/ArcCenterNotEquidistant",
    "ProfileReplay/Path/ArcLegOnOpenFillet",
    "ProfileReplay/Path/ArcViaCollinear",
    "ProfileReplay/Path/CircleSplitCount",
    "ProfileReplay/Path/DegenerateArcSpec",
    "ProfileReplay/Path/ArcSweepNotShortOfFullTurn",
    "ProfileReplay/Path/NoCornerForFillet",
    "ProfileReplay/Path/NoCornerForFillet(disjoint)",
    "ProfileReplay/Path/NoCornerOfPair",
    "ProfileReplay/Path/NonpositiveCircleRadius",
    "ProfileReplay/Path/NonpositiveFilletRadius",
    "ProfileReplay/Path/NonpositiveLeg",
    "ProfileReplay/Path/OverdeterminedJunction",
    "ProfileReplay/Path/PolygonTooFewVertices",
    "ProfileReplay/Path/ScheduleDisagrees",
    "ProfileReplay/Path/SeamRetrimsArcFirstSide",
    "ProfileReplay/Path/UnderdeterminedLeg",
    "ProfileReplay/Path/ZeroDirection",
    // work/profile/profile-refusals-say-what-they-mean.md
    "Profile/InconsistentArc",
    // work/lathe/carve-refusals-short-of-the-shape-guard.md
    "Revolve/PinnedRunStation",
    // work/hone/reach-refusals-short-of-the-shape-guard.md
    "Boolean/Join/Corrupt",
    "Boolean/Join/CutInvariant",
    "Boolean/Join/SectionInvariant",
    "Boolean/Join/SectionLoopMixed",
    "Boolean/Join/UnpairedLooseEnds",
    "Split/Join/Corrupt",
    "Split/Join/CutInvariant",
    "Split/Join/SectionInvariant",
    "Split/Join/SectionLoopMixed",
    "Split/Join/UnpairedLooseEnds",
    "Split/Reduce/ConsecutiveOnSectors",
    "Split/Reduce/StaleVertex",
    "Split/Reduce/LoneVertex",
    "Split/Reduce/NoCarrierAtVertex",
    "Split/Reduce/UnrecordedSide",
    "Split/Reduce/UncoveredFace",
    // work/germ/a-swept-arcs-radius-is-decided-at-the-profile-and-again-at-its-walls-witness.md
    "Extrude/WallInvariant",
    "Revolve/WallInvariant",
    // work/lathe/carve-refusals-short-of-the-shape-guard.md
    "Blend/SurgeryInvariant",
    "Revolve/FullRangeAngle",
    "Revolve/VoidInsertion",
    "Skin/BadDegree",
    "Skin/DomainNotUnit",
    "Skin/Profile/Invalid",
    "Skin/Section/Invalid",
    "Tube/DegenerateWindow",
    "Tube/FullRangeWindow",
];

/// The rows that render a door's generic fallback subject
/// (`geom_core::UNNAMED_DECISION`) on purpose, by exact row id, each
/// with its reason. Every other row's escalation says in words what was
/// decided.
pub(crate) const FILED_SUBJECTLESS: &[(&str, &str)] = &[];

/// Which admission, if any, lets `problem` — one line
/// [`test_utils::refusal::problems`] reported on row `name`, rendered
/// `text` — stand, as the entry's own id.
fn admission(name: &str, text: &str, problem: &str) -> Option<String> {
    use test_utils::refusal::stage_prefixes;
    let labels = stage_prefixes(text, &[]);
    let rest = problem.strip_prefix(name)?;
    if rest.starts_with(" carries the stage prefix ") {
        let label = labels.iter().map(|l| l.trim_end_matches(':')).find(|l| {
            rest.starts_with(&format!(" carries the stage prefix {:?}", format!("{l}:")))
        })?;
        if let Some((ns, _)) = ALLOWED_LABELS
            .iter()
            .find(|(ns, l)| name.starts_with(ns) && *l == label)
        {
            return Some(format!("ALLOWED_LABELS {ns} {label}"));
        }
        if FILED.contains(&(name, label)) {
            return Some(format!("FILED {name} {label}"));
        }
        return FILED_NAMESPACES
            .iter()
            .find(|(ns, l, _)| name.starts_with(ns) && *l == label)
            .map(|(ns, _, _)| format!("FILED_NAMESPACES {ns} {label}"));
    }
    if rest.starts_with(" dumps an arena key") {
        if KERNEL_KEYED.contains(&name) {
            return Some(format!("KERNEL_KEYED {name}"));
        }
        return FILED_NAMESPACES
            .iter()
            .find(|(ns, _, keyed)| *keyed && name.starts_with(ns))
            .map(|(ns, _, _)| format!("FILED_NAMESPACES {ns} key"));
    }
    if rest.starts_with(" escalates without saying what was decided")
        && FILED_SUBJECTLESS.iter().any(|(row, _)| *row == name)
    {
        return Some(format!("FILED_SUBJECTLESS {name}"));
    }
    if rest.starts_with(" states no recourse") && FILED_NO_RECOURSE.contains(&name) {
        return Some(format!("FILED_NO_RECOURSE {name}"));
    }
    None
}

/// Every way the rows among `rows` fall short of the standard that no
/// admission lets stand: [`test_utils::refusal::problems_admitting`] on
/// each, with the exact spans [`ADMISSIONS`] names read as admitted (an
/// admission its row no longer holds is itself a problem), less what
/// [`admission`] admits. Each admission used is added to `used`.
pub(crate) fn short_of_the_standard(
    rows: &[(String, String)],
    used: &mut std::collections::BTreeSet<String>,
) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, text) in rows {
        let words = text.split_whitespace().count();
        eprintln!("MEASURE {words} {name}: {text}");
        let ceiling = OVER_BUDGET
            .iter()
            .find_map(|(row, most)| (*row == name.as_str()).then_some(*most));
        if ceiling.is_some_and(|most| words <= most) {
            used.insert(format!("OVER_BUDGET {name}"));
        }
        let breach = format!(
            "{name} renders {words} words, over {}",
            test_utils::refusal::BUDGET
        );
        for problem in test_utils::refusal::problems_admitting(name, text, &[], false, ADMISSIONS) {
            if let Some(most) = ceiling.filter(|_| problem.starts_with(&breach)) {
                if words > most {
                    problems.push(format!(
                        "{name} renders {words} words, over its admitted {most}: {text}"
                    ));
                }
                continue;
            }
            match admission(name, text, &problem) {
                Some(entry) => {
                    used.insert(entry);
                }
                None => problems.push(problem),
            }
        }
    }
    problems
}

/// [`short_of_the_standard`], for a test that reads only the problems.
pub(crate) fn over_budget(rows: &[(String, String)]) -> Vec<String> {
    short_of_the_standard(rows, &mut std::collections::BTreeSet::new())
}

/// **No profile refusal names a step as one door's code spells it**: an
/// author who calls methods and one who picks from menus read the same
/// sentence.
#[test]
fn a_profile_refusal_spells_no_doors_call() {
    let wrong: Vec<String> = profile()
        .into_iter()
        .chain(profile_replay())
        .chain(trace())
        .flat_map(|(name, kind)| {
            let wrong = profile::test_support::step_misspellings(&kind.to_string());
            wrong
                .into_iter()
                .map(move |wrong| format!("{name}: {wrong}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// `test_utils::refusal::BARE_RECOURSES` restates `geom_core`'s shared
/// unlabelled repairs (`test-utils` is a dependency-free leaf); this
/// holds the copy equal to the constants, longest first.
#[test]
fn the_bare_recourses_are_geom_cores_constants() {
    assert_eq!(
        test_utils::refusal::BARE_RECOURSES,
        [
            geom_core::SPLIT_PLANE_RECOURSE,
            geom_core::COINCIDENCE_RECOURSE,
        ]
    );
}

/// A vanished name's sentence ends as its diagnosis says: a cascade
/// sends the reader to the name upstream, and a diagnosis that states
/// its own repair (the sketch's branch selection) is not followed by a
/// second one.
#[test]
fn a_vanished_names_ending_is_its_diagnosiss() {
    let rows: std::collections::BTreeMap<String, String> = editor_payloads()
        .into_iter()
        .map(|(name, kind)| (name, as_the_viewer_shows_it(kind)))
        .collect();
    let cascade = &rows["SelectResolve/Vanished(Cascade)"];
    assert!(
        cascade.ends_with(
            "a face it derives from vanished upstream first, and that is the root cause. \
             Recourse: repair the face it derives from first"
        ),
        "{cascade}"
    );
    let witness = &rows["SelectResolve/Vanished(WitnessBifurcation)"];
    assert!(
        witness.ends_with(
            "Recourse: move the sketch off the near-singular configuration, or re-solve to \
             record a fresh witness"
        ),
        "{witness}"
    );
    for text in [cascade, witness] {
        assert_eq!(text.matches("Recourse:").count(), 1, "{text}");
    }
}

/// `test_utils::refusal::GENERIC_SUBJECTS` restates the doors' shared
/// fallback subject; this holds the copy equal.
#[test]
fn the_generic_subject_is_geom_cores_constant() {
    assert_eq!(
        test_utils::refusal::GENERIC_SUBJECTS[0],
        geom_core::UNNAMED_DECISION
    );
}

/// **Every admission is used.** An entry above that no rendered row
/// needs is stale — its owner's fix landed, or the row it names was
/// renamed — and a stale entry would admit the same shortfall again the
/// day it came back. So each list's every entry must admit something on
/// the rows the feature tree and the checks window render.
#[test]
fn every_admission_admits_a_row_it_is_needed_for() {
    let mut rows: Vec<(String, String)> = node_refusals()
        .into_iter()
        .map(|(name, kind)| (name, as_the_viewer_shows_it(kind)))
        .collect();
    rows.extend(
        check_findings()
            .into_iter()
            .map(|(name, finding)| (format!("Check/{name}"), finding.to_string())),
    );
    let mut used = std::collections::BTreeSet::new();
    let _ = short_of_the_standard(&rows, &mut used);
    let mut stale: Vec<String> = Vec::new();
    stale.extend(
        KERNEL_KEYED
            .iter()
            .map(|n| format!("KERNEL_KEYED {n}"))
            .filter(|e| !used.contains(e)),
    );
    stale.extend(
        ALLOWED_LABELS
            .iter()
            .map(|(ns, l)| format!("ALLOWED_LABELS {ns} {l}"))
            .filter(|e| !used.contains(e)),
    );
    stale.extend(
        FILED
            .iter()
            .map(|(n, l)| format!("FILED {n} {l}"))
            .filter(|e| !used.contains(e)),
    );
    for (ns, label, keyed) in FILED_NAMESPACES {
        let mut entries = vec![format!("FILED_NAMESPACES {ns} {label}")];
        if *keyed {
            entries.push(format!("FILED_NAMESPACES {ns} key"));
        }
        stale.extend(entries.into_iter().filter(|e| !used.contains(e)));
    }
    stale.extend(
        FILED_NO_RECOURSE
            .iter()
            .map(|n| format!("FILED_NO_RECOURSE {n}"))
            .filter(|e| !used.contains(e)),
    );
    stale.extend(
        OVER_BUDGET
            .iter()
            .map(|(n, _)| format!("OVER_BUDGET {n}"))
            .filter(|e| !used.contains(e)),
    );
    stale.extend(
        FILED_SUBJECTLESS
            .iter()
            .map(|(n, _)| format!("FILED_SUBJECTLESS {n}"))
            .filter(|e| !used.contains(e)),
    );
    for row in FILED_DECLARE {
        let offers = rows.iter().any(|(n, t)| n == row && t.contains("declare"));
        if !offers {
            stale.push(format!("FILED_DECLARE {row}"));
        }
    }
    assert!(
        stale.is_empty(),
        "admissions no rendered row needs (remove each, and close its row if it was the \
         last):\n{}",
        stale.join("\n")
    );
}

mod payloads {
    use geom_core::{Band, Indeterminate, MarginDiag, Tol};

    pub(super) fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band")
    }

    /// A face cell no body holds, for a finding whose sentence says only
    /// what kind of cell it is.
    pub(super) fn null_face() -> topo::EntityId {
        topo::EntityId::Face(topo::FaceKey::default())
    }

    /// An in-band margin on a named predicate: the escalation a person
    /// meets most.
    pub(super) fn diag() -> Indeterminate {
        Indeterminate {
            margin: MarginDiag::value(3.0e-10),
            band: band(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        }
    }

    /// Whether two regions of one carrier meet, open where an edge of the one
    /// meets the other's boundary: the door's longest sentence in band.
    pub(super) fn undecided_overlap() -> topo::OverlapRefusal {
        use geom_brep::{curve_face::BoundaryRefusal, curve_pair::MeetKind};
        topo::OverlapRefusal::Meeting(BoundaryRefusal::Met(MeetKind::Escalated(diag())))
    }

    /// A loop whose turn is not read, its two edges [`diag`] apart.
    pub(super) fn loop_turn() -> topo::LoopTurnUnread {
        topo::LoopTurnUnread::fixture(diag())
    }

    /// [`diag`] under a predicate name a door raises it with.
    pub(super) fn named(predicate: geom_core::Predicate) -> Indeterminate {
        Indeterminate {
            predicate,
            ..diag()
        }
    }

    /// A shell whose volume bracket classified zero, with the zero
    /// end's reporting margin.
    pub(super) fn zero_volume(shell: topo::ShellKey) -> topo::ShellClassifyError {
        topo::ShellClassifyError::ZeroVolume {
            shell,
            verdict: geom_brep::recourse::Classified {
                margin: MarginDiag::value(5.0e-10),
                band: band(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
        }
    }

    pub(super) fn band_error() -> geom_core::BandError {
        geom_core::BandError::Empty {
            zero: 1.0e-6,
            escalate: 1.0e-9,
        }
    }

    /// A refusal an operator gives a kernel driver: a fact about the
    /// operation, never a bad argument, which a driver's own keys cannot
    /// be ([`topo::EulerOpError::from_driver`]).
    pub(super) fn euler() -> topo::EulerOpError {
        topo::EulerOpError::DescriptionNotAdjacent {
            edge: topo::EdgeSubject::Minted,
        }
    }
}

/// The chains that carry an operator's refusal out of a kernel
/// driver. None is filed short of a recourse: a driver's keys are ones
/// it read or minted, so an argument miss never reaches one typed
/// ([`topo::EulerOpError::from_driver`] panics on it), and what reaches
/// them is an operation refusal, which states its own recourse. That
/// recourse is addressed to the driver's call, not to the person at
/// the GUI — on [`payloads::euler`] it reads "describe it against the
/// surfaces its faces wear" — which is
/// `work/cleavetail/a-driver-carried-operation-refusal-shows-the-user-the-drivers-recourse.md`.
const DRIVER_CARRIED: &[&str] = &[
    "Blend/Op",
    "Boolean/Join/Euler",
    "Extrude/Op",
    "Loft/Euler",
    "Revolve/Op",
    "ScrewSweep/Op",
    "Shell/Face/Op",
    "Shell/Face/Op(rechart)",
    "Shell/Partition",
    "Shell/Rim",
    "Split/Finish/Euler",
    "Split/Join/Euler",
    "Split/Reduce/CrossingInsertion",
    "Split/Reduce/Euler",
];

#[test]
fn every_driver_carried_chain_ends_in_the_operators_own_recourse() {
    let carried = payloads::euler().render(geom_brep::recourse::Reading::Build);
    let (_, recourse) = carried
        .split_once("Recourse: ")
        .expect("the sample operation refusal states a recourse");
    let rows: Vec<(String, String)> = node_refusals()
        .into_iter()
        .filter(|(name, _)| DRIVER_CARRIED.contains(&name.as_str()))
        .map(|(name, kind)| (name, as_the_viewer_shows_it(kind)))
        .collect();
    assert_eq!(
        rows.len(),
        DRIVER_CARRIED.len(),
        "every driver-carried chain is rendered: {:?}",
        rows.iter().map(|(n, _)| n).collect::<Vec<_>>()
    );
    for (name, text) in &rows {
        assert!(
            text.ends_with(recourse) && !text.contains("kernel bug"),
            "{name} draws the carried operation refusal's recourse, and no kernel-bug \
             claim beside it: {text}"
        );
    }
}

/// **No refusal spells a mention into its words** (DESIGN.md Band 1,
/// "Node labels"): every node a node refusal names stays a mention of
/// its sentence, forwarded payloads included, so the viewer can link
/// it. A payload flattened into the words (`{payload}` in a `say` body)
/// reads as a quoted label or a kind and its tag inside a words run;
/// [`editor_core::test_support::spelled_mention`] finds that.
#[test]
fn no_node_refusal_spells_a_mention_into_its_words() {
    let problems: Vec<String> = node_refusals()
        .into_iter()
        .filter_map(|(name, kind)| {
            let said = editor_core::Said(&kind, editor_core::Speaker::TAG).sentence();
            editor_core::test_support::spelled_mention(&said)
                .map(|words| format!("{name}: a mention spelled as words: {words:?}"))
        })
        .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_node_refusal_renders_within_the_budget() {
    let rows: Vec<(String, String)> = node_refusals()
        .into_iter()
        .map(|(name, kind)| (name, as_the_viewer_shows_it(kind)))
        .collect();
    let mut problems = over_budget(&rows);
    problems.extend(test_utils::refusal::unclaimed_admissions(
        ADMISSIONS,
        rows.iter().map(|(name, _)| name.as_str()),
    ));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    // The join is shared; its recourse is its caller's. A split takes
    // no declaration and a Boolean does, so the same arm offers
    // "declare" under the one and not under the other.
    for (name, text) in &rows {
        if name.starts_with("Split/") && !FILED_DECLARE.contains(&name.as_str()) {
            assert!(!text.contains("declare"), "{name}: {text}");
        }
        // Every arm whose split rendering offers the join's SHARED
        // recourse offers the declaration under the Boolean instead.
        //
        // The shared one is the escalated arm's: `Indeterminate::ending`
        // composed over the levers the door has, so the split's text
        // carries the margin payload beside it. An arm with a lever of
        // its own — "move the geometry", for a definite verdict no
        // declaration would change — is NOT it, and the levers alone no
        // longer tell the two apart now that `COINCIDENCE_RECOURSE`
        // is the lever and not a sentence.
        if let Some(arm) = name.strip_prefix("Boolean/Join/") {
            let split = rows
                .iter()
                .find(|(n, _)| *n == format!("Split/Join/{arm}"))
                .map(|(_, t)| t)
                .expect("every Boolean join row has its split twin");
            let escalated = [
                "lies inside the ambiguity band",
                "lies within the zero band",
                "cannot be classified against",
                "margin is invalid",
            ]
            .iter()
            .any(|p| split.contains(p));
            if escalated && split.contains(geom_core::COINCIDENCE_RECOURSE) {
                assert!(
                    text.contains(geom_core::COINCIDENCE_RECOURSE),
                    "{name}: {text}"
                );
            }
        }
    }
}

use editor_core::{
    EvalError, FaceLoopFault, ParamBoxError, PathSweepRefusal, ResolveError, SeedError,
    resolve::Diagnosis, witness::BifurcationKind,
};

test_utils::f6_variants! {
    /// `EvalError`'s arms, for the `Expr/`, `PoseScalar/`,
    /// `MeasureNonFinite/` and `PayloadExpr/` rows.
    const EVAL_ERROR: EvalError = [
        UnresolvedVar,
        OutputRead,
        NoThread,
        ThreadLengthNotPositive,
        DefinitionRefused,
        IndexOutsideMember,
        ModByNonPositive,
        VarKindMismatch,
        CountExprInContinuousEval,
        ContinuousExprInCountEval,
        CountOverflow,
        CountToScalarOutOfRange,
        NonFiniteResult,
        Unlowered,
    ];
}

test_utils::f6_variants! {
    /// `ParamBoxError`'s arms, for the `ParamBox/` rows.
    const PARAM_BOX_ERROR: ParamBoxError = [
        UnknownParam,
        AxisUnbound,
        SymbolsOverABox,
    ];
}

test_utils::f6_variants! {
    /// `PathSweepRefusal`'s arms, for the `PathSweep/` rows.
    const PATH_SWEEP_REFUSAL: PathSweepRefusal = [Cusp, EllipseLeg, Corner, Bend, Build];
}

test_utils::f6_variants! {
    /// `FaceLoopFault`'s arms, for the `FaceLoop/` rows.
    const FACE_LOOP_FAULT: FaceLoopFault = [
        NotOnAFace, OtherBody, Unevaluated, OnTheOutline, NotOnTheFace, SeveralLoops, PartlyOff,
        Unfollowed, Curve, Unread, Joint, Winding, AllCusps, AnotherWalk,
    ];
}

test_utils::f6_variants! {
    /// `SeedError`'s arms, for the `Seed/` rows.
    const SEED_ERROR: SeedError = [
        UnknownVar,
        CountVar,
        SeedOnNonFreeVar,
        TangentUnrepresentable,
        SlotUnrepresentable,
    ];
}

test_utils::f6_variants! {
    /// `ResolveError`'s arms, for the `SelectResolve/` rows.
    const RESOLVE_ERROR: ResolveError = [Vanished, Ambiguous, ReadGone, NodeGone];
}

test_utils::f6_variants! {
    /// `NodeErrorKind`'s arms: the roster [`forward`] classifies and the
    /// census rows are checked against, so an arm with no row reds and
    /// an arm added to the enum stops this compiling until it is here.
    const NODE_ERROR_KIND: NodeErrorKind = [
        Expr, Profile, RepeatedProfile, ProfileReplay, ProfileLaneReplay, Trace, FaceLoop, Extrude, Revolve, Tube, Split, ContactCarry, Blend,
        Boolean, Transform, Mirror, Motion, Skin, Loft, PathSweep, ScrewSweep, MissingInput, UnresolvedRead, AxisPiece, LoftStrut, SelectResolve,
        ToleranceConflict, ParamBox, Seed, RecordRefused, RecordMispaired, WrongOperand, EmptyOperand,
        NotFinished, PastSessionBox, UnfinishedLeaf, MemberOutOfRange, MemberKeyUnfit, MemberLeftOut, MemberRefused, TwoBinders,
        YieldsNothing,
        IndexCount, IndexCountOutOfRange, NoSuchPiece, PieceShape,
        DegenerateDirection, NonFiniteDirection, UnderflowedDirection, Band, MissingSlot,
        Escalated, MeasureEscalated, PlacementAxisEscalated, PoseDirectionEscalated,
        PoseRead, PoseDegenerate, PoseScalar, CountOutOfRange, UnschedulableCycle,
        Naming, FoldStep, Shell, ShellLaneUnsupported, Draft, DraftLaneUnsupported, LeastDraft,
        WitnessBifurcation, Part, Mate,
        SpaceMismatch, CrossingUnverified, MeasureRefUnreadable, MeasureNonFinite,
        MeasureNotParallel, MeasureUnsupported, PayloadExpr,
        AssertionDimension,
    ];
}

/// The kernel refusals the census welds, each an `f6_variants!` roster
/// for the rows named in its doc. A generic one is read at `f64`, the
/// scalar every row is built at.
mod kernel {
    use profile::ProfileError;
    use sweep::ExtrudeError;
    use sweep::LoftError;
    use sweep::MatchError;
    use sweep::ProfileRefusal;
    use sweep::RevolveError;
    use sweep::ScrewSweepError;
    use sweep::SegmentError;
    use sweep::SkinError;
    use sweep::TubeError;
    use sweep::blend::BlendError;
    pub(super) type ReplayErrorKind = profile::ReplayErrorKind<f64>;
    pub(super) type PathError = profile::path::PathError<f64>;
    use editor_core::TraceStepFault;
    use profile::StructureRefusalKind;
    use topo::JoinError;
    use topo::SplitError;
    use topo::SplitFinishError;
    use topo::SplitReduceError;
    use topo::boolean::trace::TraceFault;
    pub(super) type ShellError = topo::ShellError<f64>;
    pub(super) type ReplaceFaceError = topo::ReplaceFaceError<f64>;
    pub(super) type DraftError = topo::DraftError<f64>;
    use geom_core::BandError;

    test_utils::f6_variants! {
        /// `ExtrudeError`'s arms, for the `Extrude/` rows.
        pub(super) const EXTRUDE_ERROR: ExtrudeError = [
            Band, EmptyProfile, EllipseUnbuilt, DegenerateExtrusion, NegativeDepth, WallFlattened,
            ExtrusionEscalated, CosurfaceEscalated, SliverJoin, SliverRim, WallInvariant,
            SmoothJoinRefuted, Op, NotFinished,
        ];
    }

    test_utils::f6_variants! {
        /// `RevolveError`'s arms, for the `Revolve/` rows.
        pub(super) const REVOLVE_ERROR: RevolveError = [
            Band, EmptyProfile, EllipseUnbuilt, NonFiniteAxis, UnderflowedAxis, DegenerateAxis, AxisEscalated, Turn,
            DegenerateAngle, FullRangeAngle, AngleEscalated, VertexCrossesAxis,
            SliverRadius, WallRadius, WallSlope, WallInvariant, ArcCrossesAxis, SliverAxisClearance, ApexEndOffSheet,
            NonManifoldAxisContact, AxisGapEscalated, HoleTouchesAxis, VoidInsertion,
            CosurfaceEscalated, SliverJoin, SliverRim, SmoothJoinRefuted,
            PinnedRunStation, MergeUndecided, Op, NotFinished,
        ];
    }

    test_utils::f6_variants! {
        /// `ScrewSweepError`'s arms, for the `ScrewSweep/` rows.
        pub(super) const SCREW_SWEEP_ERROR: ScrewSweepError = [
            Band, EmptyProfile, SeveralRegions, EllipseUnbuilt, NotCertifying, Axis, NoClimb, NoRise, NoLength, MeetsAxis,
            OutlineOpen, DegenerateArc, Undecided, TurnsMeet, TurnsUndecided, TurnsFault, Wall,
            Turn, SeamStructure, NotFinished, Op,
        ];
    }

    test_utils::f6_variants! {
        /// `TubeError`'s arms, for the `Tube/` rows.
        pub(super) const TUBE_ERROR: TubeError = [
            Band, DegenerateWindow, FullRangeWindow, NonpositiveWall, WallExceedsRadius,
            WallGapCollapsed, Escalated, Revolve,
        ];
    }

    test_utils::f6_variants! {
        /// `MatchError`'s arms, for the `Skin/Match/` rows.
        pub(super) const MATCH_ERROR: MatchError = [
            LoopCounts, VertexCounts, VertexWithoutStrut, EndCount, NoSuchLoop, NoSuchEnd,
            EndNotWithin, EndUndecided, StrutTwice, WallsUndecided, EndsUndecided, StrutsCross,
            NotParallel, ParallelUndecided, NotConvex, ConvexUndecided, FacingUndecided,
            StationUndecided, HolesCross, HolesUndecided, WallsFold,
        ];
    }

    test_utils::f6_variants! {
        /// `SkinError`'s arms, for the `Skin/` rows.
        pub(super) const SKIN_ERROR: SkinError = [
            TooFewSections, Match, StrutsShareASlab, CornerRimDegree, PlacementCount, NotCompatible, Section, Profile, DomainNotUnit,
            NoParameterStep, BadDegree, PathTangentVanishes,
            PathStationsCoincide, PathFoldsBack, PathRollAlongTangent, PathUndecided,
            StationNotFinite, Band,
            RowMotionUndecided, ParametersInvalid, Fit, KnotAlgebra,
            Structure,
        ];
    }

    test_utils::f6_variants! {
        /// `ProfileRefusal`'s arms, for the `Skin/Section/` and
        /// `Skin/Profile/` rows.
        pub(super) const PROFILE_REFUSAL: ProfileRefusal = [Invalid, Empty, SeveralRegions, Segment];
    }

    test_utils::f6_variants! {
        /// `SegmentError`'s arms, for the `Skin/…/Segment/` rows.
        pub(super) const SEGMENT_ERROR: SegmentError = [
            Degenerate, ArcSweepUndecided, Structure, EllipseUnbuilt,
        ];
    }

    test_utils::f6_variants! {
        /// `LoftError`'s arms, for the `Loft/` rows.
        pub(super) const LOFT_ERROR: LoftError = [
            Band, Skin, Euler,
            SectionRim, SectionNotFinite, ReversedStacking, DegenerateStacking,
            PinnedCorner, CornerEscalated, JointEscalated, SectionsTouch,
            ClearanceUndecided, ClearanceFault, FarSectionNotForward, FarStackingEscalated,
            StackingEscalated, NotFinished, CornerRimFlat, TurnUndecided,
        ];
    }

    test_utils::f6_variants! {
        /// `BlendError`'s arms, for the `Blend/` rows.
        pub(super) const BLEND_ERROR: BlendError = [
            Band, ChainNotConnected, RadiusHeadroom, FaceClearanceUncertified,
            FaceClearance, KnifeEdge, BallDoesNotFit, SetbackDoesNotFit, Ungrown, Unfitted,
            UnbuiltRun, SpineIrregular, ChainNotG1,
            ConvexitySignFlip, UnbuiltEnd, ObliqueMixedCorner, SpineUnsupported,
            ChamferArmUnsupported, WedgeUnsettled, Escalated, CapTurnUnread, Repeated,
            ContactUnbuilt, Size,
        ComputedSize, UnsupportedChain,
        UnsupportedGeometry,
        BodyNotIntact, NotFinished, Carry, SurgeryInvariant,
            RingClearance, WhollyInside, ReachSpent, Op, Join,
        ];
    }

    test_utils::f6_variants! {
        /// `ProfileError`'s arms, for the `Profile/` rows.
        pub(super) const PROFILE_ERROR: ProfileError = [
            Band, PlaneNotFinite, EmptyLoop, DegenerateSegment,
            NearFullArc, ArcPastRoundingReach, InconsistentArc, ArcBelowSceneResolution,
            InconsistentEllipse,
            EllipseBelowSceneResolution, MeetingUndecided,
            MeetingUnread, EllipseContainmentUnbuilt, NonSimple,
            TangentialContact, TangentJointOutOfRange, TangentJointOnFullTurn,
            TangencyContradicted, SliverLoop, NestingContradicted,
            RayCastingExhausted, Escalated, Structure,
        ];
    }

    test_utils::f6_variants! {
        /// `ReplayErrorKind`'s arms, for the `ProfileReplay/` rows.
        pub(super) const REPLAY_ERROR_KIND: ReplayErrorKind = [
            Transition, Path,
        ];
    }

    test_utils::f6_variants! {
        /// `PathError`'s arms, for the `ProfileReplay/Path/` rows.
        pub(super) const PATH_ERROR: PathError = [
            JunctionTurnWithinTolerance, JunctionCusp, CuspDoublesBackOverLeg,
            SeamTurnWithinTolerance, SeamArrivalOffDirection,
            SeamArrivalLeverTooShort, DepartureOffDirection, ContinuationTargetOffRay, NoCornerForFillet,
            NoCornerOfPair, FilletArcFlattenedInStorage,
            FilletCarrierBelowSceneResolution, ArcLegOnOpenFillet, ArcLegOnBoundArrival,
            SeamRetrimsArcFirstSide, NonpositiveLeg, CoordinateAtDeparture, CoordinateUnreached,
            NonpositiveFilletRadius,
            NonpositiveCircleRadius, NonpositiveEllipseSemiAxis, NonpositiveRectangleSide, DegenerateArcSpec, ArcSweepNotShortOfFullTurn,
            CircleSplitCount, PolygonTooFewVertices, ZeroDirection, NonFiniteDirection,
            UnderflowedDirection, ArcViaCollinear, DegenerateArcChord,
            ArcCenterNotEquidistant, DegenerateArcCenter,
            NonpositiveStretchFactor, DegenerateStretch, StretchEndOffEllipse,
            DegenerateEllipseChord, ClosesWithNothingDrawn, ArcMissesAuthoredPoint,
            ArcMissBelowSceneResolution,
            Escalated, Band, Structure, UnderdeterminedLeg, OverdeterminedJunction, ScheduleDisagrees, Deferred,
        ];
    }

    test_utils::f6_variants! {
        /// `StructureRefusalKind`'s arms, for the `ProfileLaneReplay/` rows.
        pub(super) const STRUCTURE_REFUSAL_KIND: StructureRefusalKind = [
            Indeterminate, Flipped,
        ];
    }

    test_utils::f6_variants! {
        /// `TraceStepFault`'s arms, for the `Trace/` rows.
        pub(super) const TRACE_STEP_FAULT: TraceStepFault = [
            Undrawn, Unevaluated, NoSuchFace, NoPen, NoHeading, NotARun, OffTrace, NoTrace, NoSuchCrossing,
            NoTangent, Carrier, Uncovered,
        ];
    }

    test_utils::f6_variants! {
        /// `TraceFault`'s arms, for the `Trace/Carrier/` rows.
        pub(super) const TRACE_FAULT: TraceFault = [
            Unsupported, Unbounded, Grazing, Apex, OnCarrier, Escalated, Unsettled, Frame,
        ];
    }

    test_utils::f6_variants! {
        /// `SplitError`'s arms, for the `Split/` rows.
        pub(super) const SPLIT_ERROR: SplitError = [
            Reduce, Join, Finish, Pieces,
        ];
    }

    test_utils::f6_variants! {
        /// `SplitReduceError`'s arms, for the `Split/Reduce/` rows.
        pub(super) const SPLIT_REDUCE_ERROR: SplitReduceError = [
            Band, CurvedBooleanUnsupported, WallSection, SideSpent, CrossingEscalated,
            TangencyUnsupported, KnifeEdge, SliverVertex, SliverSection, SliverSector,
            SectionGermsEscalated,
            SectionGermsUnordered, ApexSection, VertexNearConeAxis, ApexUndecided, NonFiniteSectorChord,
            UnderflowedSectorChord,
            ConsecutiveOnSectors, StaleVertex, LoneVertex, NoCarrierAtVertex,
            UnrecordedSide, FaceReachUnread, UncoveredFace, PendingFace, CrossingInsertion, Euler,
            LineageRow,
        ];
    }

    test_utils::f6_variants! {
        /// `JoinError`'s arms, for the rows of each engine that wraps it:
        /// `Split/Join/` and `Boolean/Join/`.
        pub(super) const JOIN_ERROR: JoinError = [
            Escalated, DegenerateSection, RingHoming,
            RingHomingAmbiguous, UnpairedLooseEnds, UnpairedCrossings, PartedCrossings,
            SingleSiteSectionLoop,
            SectionLoopMixed, SectionLoopUndecided, CutInvariant, Corrupt, LineageRow,
            Euler, SectionEndEscalated, SectionUnresolved, Section, OpenConicChord,
            SectionInvariant, LoopTurn, SectionUnwalked, SectionUnarmed, RunImageNotYet,
            SingularTurn, RunImageIncidence, RingIslandUnread, DegeneratePath,
            RunEdgeCarrierUnsupported,
            TangentChordEscalated, TangentChordBendEscalated, TangentChordUnspanned,
            TangentChordRefuted,
            SectionCrossings, SectionDepartureGrazes, SectionArcTangent,
            SectionArcEscalated, SectionArcWidthEscalated,
        ];
    }

    test_utils::f6_variants! {
        /// `SplitFinishError`'s arms, for the `Split/Finish/` rows.
        pub(super) const SPLIT_FINISH_ERROR: SplitFinishError = [
            EmptyOperand, DegenerateSide, TornComponent, UnclassifiableComponent, Desync, Carve,
            LineageRow, Euler,
            Band, ConeCornerEscalated, ConeCornerUnread, WedgeEscalated, Undescribed,
            WholeBodySideEscalated,
            EdgeOnFacesEscalated, SmoothJoinRefuted, SectionWindingUndecided, KnifeEdge,
            UnplacedHole, NestingContradiction, ArcNotReadInPlane, SlitUnplaced, SlitHoming,
            CellOffItsSide, ResultInvalid, OnVertexUnplaced,
            ResultNotAtRest, ResultEscalated, Carry, EdgeJoin, Merge,
        ];
    }

    test_utils::f6_variants! {
        /// `ShellError`'s arms, for the `Shell/` rows.
        pub(super) const SHELL_ERROR: ShellError = [
            ModeNotBuilt, Band, Thickness, NoSolid, Roles, Partition, WallClearance, OffsetsCross,
            CavityCrosses, CavityUncertified,
            ChartSenseMixed, Face, NoFlatEnd, OpenFaceStale, OpenFaceRepeated,
            OpenFacesExhaustShell, OpenFacesDisconnect, OpenFaceChartPartial,
            Insert, OpenFaceRimNotExpressible, OpeningTouched, OpeningFilled, Rim, Escalated, RimSeamMixed,
            Join, Carry, NotValid,
        ];
    }

    test_utils::f6_variants! {
        /// `DraftError`'s arms, for the `Draft/` rows.
        pub(super) const DRAFT_ERROR: DraftError = [
            Band, NoWalls, WallStale, WallRepeated, NotPlanar, BlendSupport,
            NeighbourNotPlanar, Angle,
            ParallelToNeutral, PivotMissesWall, FacesPull, TooSteep, MeetsNeutral, WallInPart,
            Corner, SweptPast, Interfere, Passes, PassEachOther, InterferenceUncertified,
            BoundaryUnread, PassUnread, RecordedTouch, SharedPoint, Undecided, Restate, Carry, NotValid,
        ];
    }

    test_utils::f6_variants! {
        /// `ReplaceFaceError`'s arms, for the `Shell/Face/` and
        /// `Draft/Restate/` rows.
        pub(super) const REPLACE_FACE_ERROR: ReplaceFaceError = [
            Band, StaleFace, BlendSupport, Offset, Fit, ApproxLaneUnsupported, SharedSurfaceKey,
            EmptyGroup, GroupChartsDiffer, PendingSurface, ApexWindow,
            NappeStraddles, ApexWindowUnknown, ApexInsideFace, NeighborPairUnroutable,
            NeighborPoseUnroutable, MovedEdgeOffRegion, MovedEdgesMeet, MovedEdgesUnread,
            MovedEdgeMeetsItself, MovedEdgeItselfUnread, MovedCornersPass, CutNotLaid, EdgeUncovered, FittedBoundaryUnsupported,
            CarrierLaneUnsupported, MovedCircleCollapses, MovedCircleBeyondRange,
            IsoRow, VertexDisagreement, VertexBeyondRange, EdgeSection, CornerSection,
            DeclaredEdgeTilted, MixedEdge, ReanchorPastCarrierEnd, ReanchorCollapse,
            DeclaredLineCollapses, DeclaredLineBeyondRange, ReanchorInconclusive, NurbsLaneUnsupported, TogetherNonPlanar,
            TogetherPartialSet, TogetherCorner, TogetherChartMixed,
            TogetherFaceRepeated, TogetherEdgeDisagreement, TogetherAxialUnsupported,
            TogetherNotAxial, TogetherAxialCorner, TogetherAxialEdge, TogetherConicArc,
            TogetherAxialMeetingLine, Escalated, Op, Join, ResultNotClosed,
        ];
    }

    test_utils::f6_variants! {
        /// `BandError`'s arms, for the `Band/` rows.
        pub(super) const BAND_ERROR: BandError = [
            InvalidValue, InvalidLeverArm, Empty,
        ];
    }
}

test_utils::f6_variants! {
    /// `Diagnosis`'s arms, for the `SelectResolve/Vanished(…)` rows.
    const DIAGNOSIS: Diagnosis = [
        PredicateFlip, BorderDelta, GroupResized, Parted, StructuralParam, IndexCount, RecipeEdit,
        Cascade,
        WitnessBifurcation, Upstream,
    ];
}

test_utils::f6_variants! {
    /// `BifurcationKind`'s arms, for the `WitnessBifurcation/` rows.
    const BIFURCATION_KIND: BifurcationKind = [FoldProximity, AmbiguousBasin, ResidualFailure];
}

/// Every roster the weld checks, by the refusal it is the census of.
/// [`forward`] names a level's roster here, and the weld reds on an
/// entry no row reached, so an arm reclassified away from its roster
/// drops nothing silently.
const ROSTERS: &[(&str, &[&str])] = {
    use kernel::*;
    &[
        ("EvalError", EVAL_ERROR.identifiers()),
        ("ParamBoxError", PARAM_BOX_ERROR.identifiers()),
        ("SeedError", SEED_ERROR.identifiers()),
        ("PathSweepRefusal", PATH_SWEEP_REFUSAL.identifiers()),
        ("FaceLoopFault", FACE_LOOP_FAULT.identifiers()),
        ("ResolveError", RESOLVE_ERROR.identifiers()),
        ("Diagnosis", DIAGNOSIS.identifiers()),
        ("BifurcationKind", BIFURCATION_KIND.identifiers()),
        (
            "NamingError",
            crate::display_contract::NAMING_ERROR.identifiers(),
        ),
        (
            "InterrogateError",
            crate::display_contract::INTERROGATE_ERROR.identifiers(),
        ),
        ("ExtrudeError", EXTRUDE_ERROR.identifiers()),
        ("RevolveError", REVOLVE_ERROR.identifiers()),
        ("ScrewSweepError", SCREW_SWEEP_ERROR.identifiers()),
        ("TubeError", TUBE_ERROR.identifiers()),
        ("SkinError", SKIN_ERROR.identifiers()),
        ("MatchError", MATCH_ERROR.identifiers()),
        ("ProfileRefusal", PROFILE_REFUSAL.identifiers()),
        ("SegmentError", SEGMENT_ERROR.identifiers()),
        ("LoftError", LOFT_ERROR.identifiers()),
        ("BlendError", BLEND_ERROR.identifiers()),
        ("ProfileError", PROFILE_ERROR.identifiers()),
        ("ReplayErrorKind", REPLAY_ERROR_KIND.identifiers()),
        ("PathError", PATH_ERROR.identifiers()),
        ("StructureRefusalKind", STRUCTURE_REFUSAL_KIND.identifiers()),
        ("TraceStepFault", TRACE_STEP_FAULT.identifiers()),
        ("TraceFault", TRACE_FAULT.identifiers()),
        ("SplitError", SPLIT_ERROR.identifiers()),
        ("SplitReduceError", SPLIT_REDUCE_ERROR.identifiers()),
        ("JoinError", JOIN_ERROR.identifiers()),
        ("SplitFinishError", SPLIT_FINISH_ERROR.identifiers()),
        ("ShellError", SHELL_ERROR.identifiers()),
        ("DraftError", DRAFT_ERROR.identifiers()),
        ("ReplaceFaceError", REPLACE_FACE_ERROR.identifiers()),
        ("BandError", BAND_ERROR.identifiers()),
    ]
};

/// One level of a forwarded payload: the [`ROSTERS`] entry of the
/// refusal it carries at that depth, and the arm this row's payload
/// takes there.
struct Level {
    roster: &'static str,
    arm: String,
}

fn level(roster: &'static str, payload: &impl core::fmt::Debug) -> Level {
    Level {
        roster,
        arm: test_utils::f6::variant_identifier(payload),
    }
}

/// What the census does with one `NodeErrorKind` arm's payload.
enum Forward {
    /// A refusal welded level by level, outermost first: every arm of
    /// each level's roster has a row. When `labelled`, a row is named
    /// `{family}/` and then its arm at each level ([`names_arms`]);
    /// what follows names a sample of a refusal no roster here holds.
    Welded { levels: Vec<Level>, labelled: bool },
    /// A refusal the weld does not cover, and the row that files it.
    Unwelded(&'static str),
    /// A kernel refusal sampled here and rendered arm by arm by
    /// another census: the file that holds it.
    RenderedIn(&'static str),
    /// No forwarded refusal: the arm writes its own sentence over plain
    /// values, or carries one struct whose shape has no arms.
    Own,
}

const UNWELDED_HELD: &str = "work/doctail/mate-and-pose-forwarders-the-census-does-not-weld.md";
const UNWELDED_PLACEMENT: &str =
    "work/doctail/mate-and-pose-forwarders-the-census-does-not-weld.md";
const UNWELDED_BOOLEAN: &str = "work/ciw/boolean-refusal-concision-list-is-kept-by-hand.md";

/// The one classification of every `NodeErrorKind` arm, and of each
/// level below it: `match`es with no wildcard, so a new arm at any
/// welded level is a decision here before it compiles.
fn forward(kind: &NodeErrorKind) -> Forward {
    let welded = |levels| Forward::Welded {
        levels,
        labelled: true,
    };
    let one = |roster, payload: &dyn core::fmt::Debug| welded(vec![level(roster, &payload)]);
    match kind {
        NodeErrorKind::Expr { source, .. }
        | NodeErrorKind::PoseScalar { source, .. }
        | NodeErrorKind::MeasureNonFinite { source }
        | NodeErrorKind::PayloadExpr { source, .. }
        | NodeErrorKind::IndexCount { source, .. } => one("EvalError", source),
        NodeErrorKind::ParamBox { source } => one("ParamBoxError", source),
        NodeErrorKind::Seed { source } => one("SeedError", source),
        NodeErrorKind::Naming(e) => one("NamingError", e),
        NodeErrorKind::SelectResolve { error, .. } => {
            let mut levels = vec![level("ResolveError", error)];
            match &**error {
                ResolveError::Vanished { diagnosis, .. } => {
                    levels.push(level("Diagnosis", diagnosis));
                }
                ResolveError::Ambiguous { .. }
                | ResolveError::ReadGone { .. }
                | ResolveError::NodeGone { .. } => {}
            }
            welded(levels)
        }
        NodeErrorKind::WitnessBifurcation(e) => one("BifurcationKind", &e.kind),
        // Labelled by the standing each carries, the names the filed
        // rows cite them by.
        NodeErrorKind::MeasureRefUnreadable { error, .. } => Forward::Welded {
            levels: vec![level("InterrogateError", error)],
            labelled: false,
        },
        NodeErrorKind::Profile(e) => one("ProfileError", e),
        // The same `ProfileError` the `Profile/` rows weld arm by arm,
        // in a program with a block: its own row adds where each kernel
        // loop was written.
        NodeErrorKind::RepeatedProfile { .. } => {
            Forward::RenderedIn("crates/editor-core/tests/refusal_concision_chains.rs")
        }
        NodeErrorKind::ProfileReplay { error, .. } => {
            let mut levels = vec![level("ReplayErrorKind", &error.kind)];
            match &error.kind {
                profile::ReplayErrorKind::Path(e) => levels.push(level("PathError", e)),
                profile::ReplayErrorKind::Transition { .. } => {}
            }
            welded(levels)
        }
        NodeErrorKind::ProfileLaneReplay { structure, .. } => match structure {
            Some(s) => one("StructureRefusalKind", &s.kind),
            None => welded(Vec::new()),
        },
        NodeErrorKind::Trace(refusal) => {
            let mut levels = vec![level("TraceStepFault", &refusal.fault)];
            if let editor_core::TraceStepFault::Carrier(fault) = &refusal.fault {
                levels.push(level("TraceFault", fault));
            }
            welded(levels)
        }
        NodeErrorKind::FaceLoop(refusal) => one("FaceLoopFault", &refusal.fault),
        NodeErrorKind::Extrude(e) => one("ExtrudeError", e),
        NodeErrorKind::Revolve(e) => one("RevolveError", e),
        NodeErrorKind::Tube(e) => one("TubeError", e),
        NodeErrorKind::Split(e) => {
            let mut levels = vec![level("SplitError", e)];
            match e {
                topo::SplitError::Reduce(e) => levels.push(level("SplitReduceError", e)),
                topo::SplitError::Join(e) => levels.push(level("JoinError", e)),
                topo::SplitError::Finish(e) => levels.push(level("SplitFinishError", e)),
                topo::SplitError::Pieces(_) => {}
            }
            welded(levels)
        }
        NodeErrorKind::Blend { error, .. } => one("BlendError", error),
        NodeErrorKind::Skin { error: e, .. } => {
            use sweep::{ProfileRefusal as S, SkinError as E};
            let mut levels = vec![level("SkinError", &**e)];
            match &**e {
                E::Section { source, .. } | E::Profile(source) => {
                    levels.push(level("ProfileRefusal", source));
                    match source {
                        S::Segment(segment) => levels.push(level("SegmentError", segment)),
                        S::Invalid(_) | S::Empty | S::SeveralRegions { .. } => {}
                    }
                }
                E::Match(source) => levels.push(level("MatchError", source)),
                E::TooFewSections { .. }
                | E::StrutsShareASlab { .. }
                | E::CornerRimDegree { .. }
                | E::PlacementCount { .. }
                | E::NotCompatible { .. }
                | E::DomainNotUnit { .. }
                | E::NoParameterStep { .. }
                | E::BadDegree { .. }
                | E::PathTangentVanishes { .. }
                | E::PathStationsCoincide { .. }
                | E::PathFoldsBack { .. }
                | E::PathRollAlongTangent { .. }
                | E::PathUndecided { .. }
                | E::StationNotFinite { .. }
                | E::Band(_)
                | E::RowMotionUndecided { .. }
                | E::ParametersInvalid { .. }
                | E::Fit(_)
                | E::KnotAlgebra(_)
                | E::Structure(_) => {}
            }
            welded(levels)
        }
        NodeErrorKind::Loft(e) => one("LoftError", e),
        NodeErrorKind::PathSweep(e) => one("PathSweepRefusal", e),
        NodeErrorKind::ScrewSweep(e) => one("ScrewSweepError", &e.source),
        NodeErrorKind::Band(e) => one("BandError", e),
        NodeErrorKind::Shell { error: e, .. } => {
            use topo::ShellError as S;
            let mut levels = vec![level("ShellError", e)];
            match &**e {
                S::Face { error, .. } => levels.push(level("ReplaceFaceError", error)),
                // It says where the wall has no end in its own words, and
                // the cavity's refusal is evidence it does not repeat.
                S::NoFlatEnd { .. }
                | S::ModeNotBuilt { .. }
                | S::Band { .. }
                | S::Thickness { .. }
                | S::NoSolid
                | S::Roles { .. }
                | S::Partition { .. }
                | S::WallClearance { .. }
                | S::OffsetsCross { .. }
                | S::CavityCrosses { .. }
                | S::CavityUncertified { .. }
                | S::ChartSenseMixed { .. }
                | S::OpenFaceStale { .. }
                | S::OpenFaceRepeated { .. }
                | S::OpenFacesExhaustShell { .. }
                | S::OpenFacesDisconnect { .. }
                | S::OpenFaceChartPartial { .. }
                | S::Insert { .. }
                | S::OpenFaceRimNotExpressible { .. }
                | S::OpeningTouched { .. }
                | S::OpeningFilled { .. }
                | S::Rim { .. }
                | S::Escalated { .. }
                | S::RimSeamMixed { .. }
                | S::Join { .. }
                | S::Carry { .. }
                | S::NotValid { .. } => {}
            }
            welded(levels)
        }
        NodeErrorKind::Draft { error, .. } => {
            use topo::DraftError as D;
            let mut levels = vec![level("DraftError", error)];
            match &**error {
                D::Restate { error, .. } => levels.push(level("ReplaceFaceError", error)),
                D::Band { .. }
                | D::NoWalls
                | D::WallStale { .. }
                | D::WallRepeated { .. }
                | D::NotPlanar { .. }
                | D::BlendSupport { .. }
                | D::NeighbourNotPlanar { .. }
                | D::Angle { .. }
                | D::ParallelToNeutral { .. }
                | D::PivotMissesWall { .. }
                | D::FacesPull { .. }
                | D::TooSteep { .. }
                | D::MeetsNeutral { .. }
                | D::WallInPart { .. }
                | D::Corner { .. }
                | D::SweptPast { .. }
                | D::Interfere { .. }
                | D::Passes { .. }
                | D::PassEachOther { .. }
                | D::InterferenceUncertified { .. }
                | D::BoundaryUnread { .. }
                | D::PassUnread { .. }
                | D::RecordedTouch { .. }
                | D::SharedPoint { .. }
                | D::Undecided { .. }
                | D::Carry { .. }
                | D::NotValid { .. } => {}
            }
            welded(levels)
        }
        NodeErrorKind::Boolean { .. } => Forward::Unwelded(UNWELDED_BOOLEAN),
        NodeErrorKind::NotFinished { .. } | NodeErrorKind::UnfinishedLeaf { .. } => {
            Forward::RenderedIn("crates/editor-core/tests/refusal_concision_at_rest.rs")
        }
        NodeErrorKind::PoseRead { .. }
        | NodeErrorKind::Mate(_)
        | NodeErrorKind::SpaceMismatch { .. } => Forward::Unwelded(UNWELDED_HELD),
        NodeErrorKind::Part { .. }
        | NodeErrorKind::MemberRefused { .. }
        | NodeErrorKind::Transform(_)
        | NodeErrorKind::Mirror(_)
        | NodeErrorKind::Motion(_) => Forward::Unwelded(UNWELDED_PLACEMENT),
        NodeErrorKind::MissingInput { .. }
        | NodeErrorKind::UnresolvedRead { .. }
        | NodeErrorKind::AxisPiece { .. }
        | NodeErrorKind::LoftStrut { .. }
        | NodeErrorKind::ToleranceConflict { .. }
        | NodeErrorKind::RecordRefused
        | NodeErrorKind::RecordMispaired(_)
        | NodeErrorKind::WrongOperand { .. }
        | NodeErrorKind::EmptyOperand { .. }
        | NodeErrorKind::ContactCarry { .. }
        | NodeErrorKind::MemberOutOfRange { .. }
        | NodeErrorKind::MemberKeyUnfit { .. }
        | NodeErrorKind::MemberLeftOut { .. }
        | NodeErrorKind::TwoBinders { .. }
        | NodeErrorKind::YieldsNothing { .. }
        | NodeErrorKind::NoSuchPiece { .. }
        | NodeErrorKind::PieceShape { .. }
        | NodeErrorKind::DegenerateDirection { .. }
        | NodeErrorKind::NonFiniteDirection { .. }
        | NodeErrorKind::UnderflowedDirection { .. }
        | NodeErrorKind::MissingSlot { .. }
        | NodeErrorKind::Escalated { .. }
        | NodeErrorKind::MeasureEscalated { .. }
        | NodeErrorKind::PlacementAxisEscalated { .. }
        | NodeErrorKind::PoseDirectionEscalated { .. }
        | NodeErrorKind::PoseDegenerate { .. }
        | NodeErrorKind::CountOutOfRange { .. }
        | NodeErrorKind::IndexCountOutOfRange { .. }
        | NodeErrorKind::UnschedulableCycle
        | NodeErrorKind::FoldStep { .. }
        | NodeErrorKind::ShellLaneUnsupported { .. }
        | NodeErrorKind::DraftLaneUnsupported { .. }
        | NodeErrorKind::LeastDraft { .. }
        | NodeErrorKind::CrossingUnverified { .. }
        | NodeErrorKind::MeasureNotParallel { .. }
        | NodeErrorKind::MeasureUnsupported(_)
        | NodeErrorKind::AssertionDimension { .. }
        | NodeErrorKind::PastSessionBox { .. } => Forward::Own,
    }
}

/// Whether `label` names `arms` in order, outermost first: each arm
/// ends at the label's end, at a `/`, at a `(` that opens the next
/// level, or at the `)` closing one opened before it, so a level reads
/// as `{arm}/{arm}` or `{arm}({arm})`. What follows the last is free.
fn names_arms(label: &str, arms: &[&str]) -> bool {
    let (mut rest, mut open) = (label, 0usize);
    for arm in arms {
        let Some(after) = rest.strip_prefix(arm) else {
            return false;
        };
        let mut chars = after.chars();
        match chars.next() {
            None | Some('/') => {}
            Some('(') => open += 1,
            Some(')') if open > 0 => open -= 1,
            Some(_) => return false,
        }
        rest = chars.as_str();
    }
    true
}

/// **Every `NodeErrorKind` arm has a row, and so does every arm of
/// each refusal [`forward`] welds, at every level it welds**, and every
/// [`ROSTERS`] entry is reached by some row.
///
/// Each roster is an `f6_variants!` census, whose `match` rustc holds
/// exhaustive (`NamingError`'s and `InterrogateError`'s are
/// `display_contract`'s). [`forward`] picks each level's roster by an
/// exhaustive `match`, and a roster no row reaches is reported, so an
/// arm moved off its roster (to `Own`, or a level dropped) reds rather
/// than leaving the roster's arms unchecked. The family a payload's
/// arms are checked under is its row's `NodeErrorKind` arm followed by
/// the arms of the levels above it (`Split/Reduce`), so a family cannot
/// drop out of the check while the arm above it has a row, and the
/// first census makes every arm have one.
///
/// What it does not weld: the arms [`forward`] files as `Unwelded` or
/// `RenderedIn`, and any refusal below a level's last roster (a
/// `PieceSortError` inside `Split/Pieces`, the `RevolveError` inside
/// `Tube/Revolve`), each rendered on one sample.
///
/// Each set difference guards one direction that can fire: an arm with
/// no row. The other — a row whose arm is not in the census — cannot,
/// since the census's `match` names every arm; it is left in place for
/// a `Debug` written by hand, which `variant_identifier` would misread.
#[test]
fn every_forwarded_arm_has_a_row() {
    use test_utils::f6::variant_identifier;
    let rows = node_refusals();
    let kinds: Vec<String> = rows.iter().map(|(_, k)| variant_identifier(k)).collect();
    let kinds: Vec<&str> = kinds.iter().map(String::as_str).collect();
    let mut reports: Vec<String> = test_utils::census::set_difference(
        NODE_ERROR_KIND.identifiers(),
        &kinds,
        "NodeErrorKind's arms and the census rows disagree",
        "rendered by a row and not an arm of the census",
        "an arm with no row: give it one in `node_refusals`",
    )
    .into_iter()
    .collect();
    let mut families: std::collections::BTreeMap<String, (&'static str, Vec<String>)> =
        std::collections::BTreeMap::new();
    let mut record = |name: &str, family: &str, levels: Vec<Level>, reports: &mut Vec<String>| {
        let mut path = family.to_owned();
        for Level { roster, arm } in levels {
            let entry = families.entry(path.clone()).or_insert((roster, Vec::new()));
            if entry.0 != roster {
                reports.push(format!(
                    "{name}: the {path}/ family is read as {} and as {roster}",
                    entry.0
                ));
            }
            entry.1.push(arm.clone());
            path = format!("{path}/{arm}");
        }
    };
    let gone = |name: &str, filed: &str| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(filed);
        (!path.is_file()).then(|| format!("{name}: its payload cites {filed}, which is gone"))
    };
    for ((name, kind), family) in rows.iter().zip(&kinds) {
        let (levels, labelled) = match forward(kind) {
            Forward::Welded { levels, labelled } => (levels, labelled),
            Forward::Unwelded(filed) | Forward::RenderedIn(filed) => {
                reports.extend(gone(name, filed));
                continue;
            }
            Forward::Own => continue,
        };
        let label = name.strip_prefix(&format!("{family}/"));
        let arms: Vec<&str> = levels.iter().map(|l| l.arm.as_str()).collect();
        if label.is_none() && !levels.is_empty() {
            reports.push(format!("{name}: a {family} row opens with {family}/"));
        } else if labelled && !names_arms(label.unwrap_or(""), &arms) {
            reports.push(format!(
                "{name}: a row is named by its payload's arm at each level, {}",
                arms.join("/")
            ));
        }
        record(name, family, levels, &mut reports);
    }
    for (family, (roster, arms)) in &families {
        let Some((_, census)) = ROSTERS.iter().find(|(r, _)| r == roster) else {
            reports.push(format!(
                "the {family}/ rows read {roster}, which ROSTERS lacks"
            ));
            continue;
        };
        let arms: Vec<&str> = arms.iter().map(String::as_str).collect();
        reports.extend(test_utils::census::set_difference(
            census,
            &arms,
            &format!("the {family}/ rows and their payload's arms disagree"),
            "rendered by a row and not an arm of the census",
            "an arm with no row: give it one",
        ));
    }
    for (roster, _) in ROSTERS {
        if !families.values().any(|(r, _)| r == roster) {
            reports.push(format!(
                "no row reaches the {roster} roster: `forward` no longer reads it"
            ));
        }
    }
    assert!(reports.is_empty(), "{}", reports.join("\n"));
}

/// A failure as the feature tree draws it: the failed node's own line,
/// then each refusal it carries as a line of its own, one per level
/// ([`NodeErrorKind::carried_chain`]).
fn drawn_lines(kind: NodeErrorKind) -> Vec<String> {
    let error = NodeError {
        node: RecipeNodeId::new(0, tagged(5)),
        kind,
        escalations: std::sync::Arc::new(Vec::new()),
        verdicts: std::sync::Arc::default(),
        marks: std::sync::Arc::default(),
        sym: std::sync::Arc::default(),
        keys: None,
    };
    core::iter::once(error.to_string())
        .chain(
            error
                .kind
                .carried_chain()
                .map(|level| level.line().to_string()),
        )
        .collect()
}

/// **Every line a carried refusal draws fits where it is drawn.** A
/// part whose piece failed and a mate whose pose did not evaluate each
/// name that node and point at it; the refusal they carry is drawn as
/// its own line, one per document level, and never inside theirs.
///
/// Held on the payloads that stress it: the longest refusal on this
/// roster, carried one document down, three documents down, and under
/// a mate's unevaluated pose. Each carrying line is held to the budget
/// and must not quote what it carries; the carried line is the roster
/// row's own text, so it keeps that row's name and its filed
/// allowances.
///
/// *Breaks if* a carrying line quotes what it carries, outgrows the
/// budget, or a mate's carried level is numbered outside its part.
#[test]
fn every_carried_refusal_draws_within_the_budget_at_every_line() {
    use editor_core::{MateFault, MateSide, PartFault};
    let unevaluated = |refusal: NodeErrorKind| {
        NodeErrorKind::Mate(Box::new(MateFault::SideUnevaluated {
            mate: editor_core::MateRef::new(
                RecipeNodeId::new(0, tagged(9)),
                editor_core::ConstraintId(editor_core::MintId::new(1, 0)),
            ),
            side: MateSide::To,
            refusal: Box::new(refusal.into()),
        }))
    };
    let longest = node_refusals()
        .into_iter()
        .map(|(name, kind)| {
            (
                as_the_viewer_shows_it(kind).split_whitespace().count(),
                name,
            )
        })
        .max()
        .map(|(_, name)| name)
        .expect("the roster is not empty");
    let inner = || {
        node_refusals()
            .into_iter()
            .find(|(name, _)| *name == longest)
            .map(|(_, kind)| kind)
            .expect("the longest row is on the roster")
    };
    let inner_text = drawn_lines(inner()).remove(0);
    let inner_sentence = inner_text
        .strip_prefix("node 000000000005 failed: ")
        .expect("a node line opens with its node")
        .to_owned();
    let part = |node: u64, refusal: NodeErrorKind| NodeErrorKind::Part {
        doc_ref: doc_ref(),
        fault: PartFault::PartProductFailed {
            held: Default::default(),
            node: RecipeNodeId::new(0, tagged(node)),
            refusal: refusal.into(),
        },
    };
    let cases = [
        ("Carried/Part", 1, part(7, inner())),
        (
            "Carried/Part/depth-3",
            3,
            part(7, part(4, part(3, inner()))),
        ),
        ("Carried/SideUnevaluated", 1, unevaluated(inner())),
    ];
    let mut rows = Vec::new();
    for (case, depth, kind) in cases {
        let lines = drawn_lines(kind);
        assert_eq!(
            lines.len(),
            depth + 1,
            "{case}: one line per carrying level, then the carried refusal: {lines:#?}"
        );
        let (last, carrying) = lines.split_last().expect("at least one line");
        assert!(
            last.ends_with(&inner_sentence),
            "{case}: the last line is the carried refusal as its own tree draws it: {last}"
        );
        for (level, line) in carrying.iter().enumerate() {
            assert!(
                !line.contains(&inner_sentence),
                "{case}: level {level} quotes the refusal it carries: {line}"
            );
            rows.push((format!("{case}/level-{level}"), line.clone()));
        }
        rows.push((longest.clone(), last.clone()));
    }
    let problems = over_budget(&rows);
    assert!(problems.is_empty(), "{}", problems.join("\n"));

    // A mate's carried level inside a part is numbered in that part, as
    // the part's own level is.
    let in_part = part(7, unevaluated(inner()));
    let documents: Vec<_> = in_part
        .carried_chain()
        .map(|level| (level.document.doc_ref(), level.node))
        .collect();
    let part_ref = doc_ref();
    assert_eq!(
        documents,
        vec![
            (Some(&part_ref), RecipeNodeId::new(0, tagged(7))),
            (Some(&part_ref), RecipeNodeId::new(0, tagged(9))),
        ],
        "the mate's carried level is in the part the mate is in"
    );
}

/// Every offset-fit refusal the feature tree shows ends exactly once,
/// on every route: a labelled repair, or the shared dead end. The
/// carrier the fit forwards whole (`PatchBoundError`) labels its own
/// repair, so a wrapper that added one of its own would read here as
/// two. The interpolation's carriers (`Fit/`, `Structure/`) are NOT
/// forwarded: the kernel chose their samples and knots, so a builder's
/// repair would name nothing the user supplied. A seed that ran short
/// (`Fit/TooFewPoints`) ends in the narrow knot span's lever; the
/// structure's arm and the mint's limb end in the last resort.
///
/// Every meter refusal ends in its decision's one recourse for its
/// verdict ([`meter_escalations`], [`meter_verdicts`]), never the
/// coincidence menu (a face's meter has nothing to declare), and never
/// advises lowering the tolerance.
#[test]
fn every_offset_fit_refusal_ends_exactly_once() {
    let rows = offset_fit_routes();
    assert!(!rows.is_empty(), "the offset-fit roster is empty");
    let (mut pinned, mut mint_limbs, mut at_rest_limbs) = (0, 0, 0);
    for (name, kind) in rows {
        let text = as_the_viewer_shows_it(kind);
        assert_eq!(
            test_utils::refusal::recourse_markers(&text),
            1,
            "{name}: {text}"
        );
        assert!(
            !text.contains(geom_core::COINCIDENCE_RECOURSE),
            "{name}: {text}"
        );
        // The shell user sets the curvature meter's size as a wall
        // thickness. The at-rest route raises no `Meter` row, so its
        // size, an offset distance, reads no curvature ending.
        let (arm, curvature) = match name.strip_prefix("Shell/Face/Fit/") {
            Some(arm) => (arm, WALL),
            None => (
                name.strip_prefix("NotFinished/ApproxCertification/")
                    .expect("every offset-fit row is on one of the two routes"),
                DISTANCE,
            ),
        };
        let (routed, verdicts) = (meter_escalations(curvature), meter_verdicts(curvature));
        let wall = (curvature == WALL).then(wall_endings);
        let ending = routed
            .iter()
            .find(|(route, _, _)| arm == format!("Meter/Escalated/{route}"))
            .map(|(_, _, ending)| ending)
            .or_else(|| {
                verdicts
                    .iter()
                    .chain(wall.iter().flatten())
                    .find(|(row, _)| arm == *row)
                    .map(|(_, ending)| ending)
            });
        if let Some(ending) = ending {
            assert!(text.ends_with(&format!(". {ending}")), "{name}: {text}");
            pinned += 1;
        }
        if arm.starts_with("Meter/") {
            assert!(!text.contains("lower"), "{name}: {text}");
        }
        if curvature == WALL {
            assert!(
                !text.contains("offset distance") && !text.contains("other side"),
                "{name}: a shell user sets a wall, not a distance or a side: {text}"
            );
        }
        if arm.starts_with("Fit/TooFewPoints") {
            assert!(
                text.ends_with(geom_brep::recourse::NARROW_SPAN_RECOURSE),
                "{name}: {text}"
            );
        } else if arm.starts_with("Structure/") || arm.starts_with("MintLimb") {
            assert!(
                text.ends_with(geom_core::KERNEL_LIMIT_RECOURSE),
                "{name}: {text}"
            );
        }
        // At rest a limb's repair is the re-fit; at the mint the re-fit
        // is the call that refused, and nothing is stored.
        if arm.starts_with("MintLimb") {
            mint_limbs += 1;
            assert!(!text.contains("stored"), "{name}: {text}");
        } else if arm.starts_with("Limb") {
            at_rest_limbs += 1;
            assert!(
                text.ends_with(geom_brep::offset_fit::LIMB_REFIT_RECOURSE),
                "{name}: {text}"
            );
        }
    }
    // `MintLimb` at the shell's mint alone, `Limb` at rest alone. A
    // count over the rows `offset_fit_routes` builds: it holds the
    // roster's route split, not which arms the ops raise.
    assert_eq!(
        (mint_limbs, at_rest_limbs),
        (2, 2),
        "a limb row went missing"
    );
    // The shell's route raises `Meter`, so every pinned ending has one
    // row.
    assert_eq!(
        pinned,
        meter_escalations(WALL).len() + meter_verdicts(WALL).len() + wall_endings().len(),
        "a pinned meter row went missing"
    );
}

/// Every `NodeErrorKind` arm, and every arm of each refusal it forwards.
fn node_refusals() -> Vec<(String, NodeErrorKind)> {
    let mut rows = own_arms();
    rows.extend(extrude());
    rows.extend(revolve());
    rows.extend(screw_sweep());
    rows.extend(tube());
    rows.extend(split());
    rows.extend(transform());
    rows.extend(motion());
    rows.extend(skin());
    rows.extend(loft());
    rows.extend(blend());
    rows.extend(profile());
    rows.extend(profile_replay());
    rows.extend(trace());
    rows.extend(face_loop());
    rows.extend(editor_payloads());
    rows.extend(document_arms());
    rows.extend(mate());
    rows.extend(shell());
    rows.extend(draft());
    rows
}

fn row(name: &str, kind: NodeErrorKind) -> (String, NodeErrorKind) {
    (name.to_owned(), kind)
}

/// A body past the box's `+x` face by 40 m and its `-y` face by 3 m.
fn past_walls() -> topo::PastWalls {
    topo::PastWalls::new(
        [(0, -40.0), (3, -3.0)]
            .into_iter()
            .map(|(i, m)| topo::PastWall {
                wall: topo::BoxWall::ALL[i],
                margin: geom_core::MarginDiag::value(m),
            })
            .collect(),
    )
    .expect("two faces")
}

/// The box's refusal of a body [`past_walls`], stood by `stood`.
fn past(stood: StoodBy) -> NodeErrorKind {
    NodeErrorKind::PastSessionBox {
        stood,
        found: topo::BoxFinding::Outside(past_walls()),
    }
}

/// The arms whose sentence `NodeErrorKind` writes itself, each on a
/// representative payload where it forwards.
fn own_arms() -> Vec<(String, NodeErrorKind)> {
    use editor_core::{Dimension, SlotId};
    use payloads::*;
    vec![
        row(
            "RepeatedProfile",
            NodeErrorKind::RepeatedProfile {
                error: Box::new(profile::ProfileError::NonSimple {
                    first: profile::SegmentRef {
                        loop_index: 0,
                        segment_index: 1,
                    },
                    second: profile::SegmentRef {
                        loop_index: 3,
                        segment_index: 0,
                    },
                    kind: profile::ContactKind::Crossing,
                }),
                at: vec![
                    (0, 0, Vec::new()),
                    (3, 1, vec![(editor_core::VarId::new(4, tagged(4)), 2)]),
                ],
            },
        ),
        row(
            "ProfileLaneReplay(NoStructure)",
            NodeErrorKind::ProfileLaneReplay {
                loop_: 0,
                member: Box::default(),
                step: 2,
                structure: None,
            },
        ),
        row(
            "PathSweep/Cusp",
            NodeErrorKind::PathSweep(PathSweepRefusal::Cusp { leg: 2 }),
        ),
        row(
            "PathSweep/EllipseLeg",
            NodeErrorKind::PathSweep(PathSweepRefusal::EllipseLeg { leg: 1 }),
        ),
        row(
            "PathSweep/Corner",
            NodeErrorKind::PathSweep(PathSweepRefusal::Corner {
                after: 0,
                source: std::sync::Arc::new(sweep::PathSweepError::TurnsBack { leg: 1 }),
            }),
        ),
        row(
            "PathSweep/Bend",
            NodeErrorKind::PathSweep(PathSweepRefusal::Bend {
                leg: 1,
                radius: geom_core::Told::about(&0.0025, geom_core::Dimension::Length, 3),
                turned: None,
                reach: geom_core::Told::about(&0.005, geom_core::Dimension::Length, 3),
                source: std::sync::Arc::new(sweep::PathSweepError::TurnsBack { leg: 1 }),
            }),
        ),
        row(
            "PathSweep/Bend/Turned",
            NodeErrorKind::PathSweep(PathSweepRefusal::Bend {
                leg: 1,
                radius: geom_core::Told::about(&1.0, geom_core::Dimension::Length, 3),
                turned: Some(geom_core::Told::about(
                    &0.917,
                    geom_core::Dimension::Length,
                    3,
                )),
                reach: geom_core::Told::about(&0.95, geom_core::Dimension::Length, 3),
                source: std::sync::Arc::new(sweep::PathSweepError::TurnsBack { leg: 1 }),
            }),
        ),
        row(
            "PathSweep/Build/TurnsBack",
            NodeErrorKind::PathSweep(PathSweepRefusal::Build {
                place: Some(editor_core::PathPlace::Leg { leg: 1 }),
                source: std::sync::Arc::new(sweep::PathSweepError::TurnsBack { leg: 1 }),
            }),
        ),
        row(
            "MissingInput",
            NodeErrorKind::MissingInput {
                input: RecipeNodeId::new(0, tagged(3)),
            },
        ),
        row(
            "ToleranceConflict",
            NodeErrorKind::ToleranceConflict {
                document_eps: 1.0e-7,
                process_eps: 1.0e-9,
            },
        ),
        row("RecordRefused", NodeErrorKind::RecordRefused),
        row(
            "RecordMispaired",
            NodeErrorKind::RecordMispaired(editor_core::RecordMispairing::Document {
                expected: editor_core::ident::DocumentId(1),
                found: editor_core::ident::DocumentId(2),
            }),
        ),
        row(
            "WrongOperand",
            NodeErrorKind::WrongOperand {
                input: RecipeNodeId::new(0, tagged(3)),
                expected: "body",
                found: "profile",
            },
        ),
        row(
            "EmptyOperand",
            NodeErrorKind::EmptyOperand {
                input: RecipeNodeId::new(0, tagged(3)),
            },
        ),
        row(
            "NotFinished/NegativeVolume",
            NodeErrorKind::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::NegativeVolume {
                        solid: topo::SolidKey::default(),
                    },
                ]),
            },
        ),
        row(
            "NotFinished/ScaffoldAtRest",
            NodeErrorKind::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::ScaffoldAtRest {
                        edge: topo::EdgeKey::default(),
                    },
                ]),
            },
        ),
        row(
            "NotFinished/ScaffoldingEmptyLoop",
            NodeErrorKind::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::ScaffoldingEmptyLoop {
                        loop_: topo::LoopKey::default(),
                    },
                ]),
            },
        ),
        row(
            "NotFinished/ScaffoldingStrutVertex",
            NodeErrorKind::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::ScaffoldingStrutVertex {
                        vertex: topo::VertexKey::default(),
                    },
                ]),
            },
        ),
        row(
            "NotFinished/DescriptionNotAdjacent",
            NodeErrorKind::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::DescriptionNotAdjacent {
                        edge: topo::EdgeKey::default(),
                    },
                ]),
            },
        ),
        row(
            "PastSessionBox/Placement",
            past(StoodBy::Placement {
                placement: RecipeNodeId::new(0, tagged(2)),
            }),
        ),
        row(
            "PastSessionBox/ProfileFrame(Datum)",
            past(StoodBy::ProfileFrame {
                datum: Some(RecipeNodeId::new(0, tagged(2))),
            }),
        ),
        row(
            "PastSessionBox/ProfileFrame(Face)",
            past(StoodBy::ProfileFrame { datum: None }),
        ),
        row("PastSessionBox/Lift", past(StoodBy::Lift)),
        row("PastSessionBox/Reflection", past(StoodBy::Reflection)),
        row(
            "PastSessionBox/ComputingFrame(Operands)",
            past(StoodBy::ComputingFrame {
                operands: Some([
                    RecipeNodeId::new(0, tagged(2)),
                    RecipeNodeId::new(0, tagged(6)),
                ]),
            }),
        ),
        row(
            "PastSessionBox/ComputingFrame(Gathered)",
            past(StoodBy::ComputingFrame { operands: None }),
        ),
        row(
            "PastSessionBox/Placement(Unshown)",
            NodeErrorKind::PastSessionBox {
                stood: StoodBy::Placement {
                    placement: RecipeNodeId::new(0, tagged(2)),
                },
                found: topo::BoxFinding::Unshown(past_walls()),
            },
        ),
        row(
            "UnfinishedLeaf/read into another's frame",
            NodeErrorKind::UnfinishedLeaf {
                input: RecipeNodeId::new(0, tagged(3)),
                into: Some(RecipeNodeId::new(0, tagged(4))),
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::NegativeVolume {
                        solid: topo::SolidKey::default(),
                    },
                ]),
            },
        ),
        row(
            "UnfinishedLeaf/NegativeVolume",
            NodeErrorKind::UnfinishedLeaf {
                input: RecipeNodeId::new(0, tagged(3)),
                into: None,
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::NegativeVolume {
                        solid: topo::SolidKey::default(),
                    },
                ]),
            },
        ),
        row(
            "ContactCarry",
            NodeErrorKind::ContactCarry {
                refusal: topo::CarryRefusal::Stale { record: 0 },
            },
        ),
        row(
            "MemberOutOfRange",
            NodeErrorKind::MemberOutOfRange {
                input: RecipeNodeId::new(0, tagged(3)),
                at: vec![7, 2],
            },
        ),
        row(
            "MemberKeyUnfit",
            NodeErrorKind::MemberKeyUnfit {
                input: RecipeNodeId::new(0, tagged(3)),
                at: editor_core::KeySeat {
                    seat: editor_core::OperandSlot::Member(1),
                    left_out: Some(0),
                },
                held: None,
                key: vec![(editor_core::VarId::new(0, tagged(2)), 1)],
                over: vec![
                    editor_core::VarId::new(0, tagged(4)),
                    editor_core::VarId::new(0, tagged(2)),
                ],
            },
        ),
        row(
            "MemberKeyUnfit/Held",
            NodeErrorKind::MemberKeyUnfit {
                input: RecipeNodeId::new(0, tagged(3)),
                at: editor_core::KeySeat {
                    seat: editor_core::OperandSlot::Body,
                    left_out: None,
                },
                held: Some(editor_core::VarId::new(0, tagged(5))),
                key: vec![(editor_core::VarId::new(0, tagged(2)), 1)],
                over: vec![editor_core::VarId::new(0, tagged(4))],
            },
        ),
        row(
            "MemberKeyUnfit/OneBody",
            NodeErrorKind::MemberKeyUnfit {
                input: RecipeNodeId::new(0, tagged(3)),
                at: editor_core::KeySeat {
                    seat: editor_core::OperandSlot::Body,
                    left_out: None,
                },
                held: None,
                key: vec![(editor_core::VarId::new(0, tagged(2)), 1)],
                over: Vec::new(),
            },
        ),
        row(
            "MemberLeftOut",
            NodeErrorKind::MemberLeftOut {
                input: RecipeNodeId::new(0, tagged(3)),
                at: vec![7, 2],
                fault: editor_core::LeftOutFault::NoSuchMember,
            },
        ),
        row(
            "TwoBinders",
            NodeErrorKind::TwoBinders {
                a: editor_core::VarId::new(0, tagged(2)),
                b: editor_core::VarId::new(0, tagged(4)),
            },
        ),
        row(
            "YieldsNothing",
            NodeErrorKind::YieldsNothing {
                binder: editor_core::VarId::new(0, tagged(2)),
            },
        ),
        row(
            "MemberRefused",
            NodeErrorKind::MemberRefused {
                at: vec![(editor_core::VarId::new(0, tagged(2)), 0)],
                source: Box::new(NodeErrorKind::MemberOutOfRange {
                    input: RecipeNodeId::new(0, tagged(3)),
                    at: vec![7],
                }),
            },
        ),
        row(
            "NoSuchPiece",
            NodeErrorKind::NoSuchPiece {
                pick: editor_core::VarId::new(0, tagged(2)),
                at: 0,
            },
        ),
        row(
            "PieceShape/Family",
            NodeErrorKind::PieceShape {
                pick: editor_core::VarId::new(0, tagged(2)),
                family: true,
            },
        ),
        row(
            "PieceShape/OneBody",
            NodeErrorKind::PieceShape {
                pick: editor_core::VarId::new(0, tagged(2)),
                family: false,
            },
        ),
        row(
            "DegenerateDirection",
            NodeErrorKind::DegenerateDirection {
                role: "extrude direction",
            },
        ),
        row(
            "NonFiniteDirection",
            NodeErrorKind::NonFiniteDirection {
                role: "extrude direction",
            },
        ),
        row(
            "UnderflowedDirection",
            NodeErrorKind::UnderflowedDirection {
                role: "extrude direction",
            },
        ),
        row(
            "Band/InvalidValue",
            NodeErrorKind::Band(geom_core::BandError::InvalidValue {
                field: geom_core::BandField::Zero,
                value: f64::NAN,
            }),
        ),
        row(
            "Band/InvalidLeverArm",
            NodeErrorKind::Band(geom_core::BandError::InvalidLeverArm { value: -1.0 }),
        ),
        row("Band/Empty", NodeErrorKind::Band(band_error())),
        row(
            "MissingSlot",
            NodeErrorKind::MissingSlot {
                slot: SlotId::Distance,
            },
        ),
        row(
            "Escalated",
            NodeErrorKind::Escalated {
                source: named(editor_core::eval::EvalRead::RevolveFullTurn.erased()),
            },
        ),
        row(
            "MeasureEscalated",
            NodeErrorKind::MeasureEscalated {
                source: named(geom_brep::PlaneEqRead::Parallel.erased()),
            },
        ),
        row(
            "PlacementAxisEscalated",
            NodeErrorKind::PlacementAxisEscalated {
                source: named(editor_core::eval::EvalRead::DirectionNorm.erased()),
            },
        ),
        row(
            "PoseDirectionEscalated",
            NodeErrorKind::PoseDirectionEscalated {
                source: named(topo::PoseQueryRead::UnitNorm.erased()),
            },
        ),
        row(
            "UnresolvedRead",
            NodeErrorKind::UnresolvedRead {
                slot: editor_core::OperandSlot::Selection,
                var: editor_core::VarId::new(0, tagged(4)),
            },
        ),
        row(
            "LoftStrut",
            NodeErrorKind::LoftStrut {
                strut: 1,
                fault: editor_core::StrutFault::NotDrawn {
                    section: 1,
                    profile: RecipeNodeId::new(0, tagged(2)),
                    piece: editor_core::DrawnPiece {
                        step: editor_core::StepId::new(0, 8),
                        role: profile::PieceRole::Leg,
                        member: Vec::new(),
                    },
                },
            },
        ),
        row(
            "LoftStrut(loops)",
            NodeErrorKind::LoftStrut {
                strut: 1,
                fault: editor_core::StrutFault::LoopsApart {
                    profiles: [1, 2].map(|n| RecipeNodeId::new(0, tagged(n))),
                },
            },
        ),
        row(
            "AxisPiece",
            NodeErrorKind::AxisPiece {
                piece: editor_core::DrawnPiece {
                    step: editor_core::StepId::new(0, 8),
                    role: profile::PieceRole::Leg,
                    member: Vec::new(),
                },
            },
        ),
        row(
            "PoseRead",
            NodeErrorKind::PoseRead {
                pose: editor_core::VarKind::Axis,
                fault: editor_core::pose::PoseReadFault::NoAxis {
                    carrier: editor_core::pose::Carrier::Surface(geom::SurfaceKind::Plane),
                },
            },
        ),
        row(
            "PoseDegenerate",
            NodeErrorKind::PoseDegenerate {
                construction: editor_core::pose::PoseConstruction::Cut {
                    cut: editor_core::pose::CutOf::PlaneByPlane,
                },
            },
        ),
        row(
            "IndexCountOutOfRange",
            NodeErrorKind::IndexCountOutOfRange {
                index: editor_core::VarId::new(0, tagged(2)),
                count: -3,
            },
        ),
        row(
            "CountOutOfRange",
            NodeErrorKind::CountOutOfRange {
                slot: SlotId::VDegree,
                count: -1,
                admits: 0..=i64::MAX,
            },
        ),
        row("UnschedulableCycle", NodeErrorKind::UnschedulableCycle),
        row(
            "ShellLaneUnsupported",
            NodeErrorKind::ShellLaneUnsupported { scalar: "interval" },
        ),
        row(
            "DraftLaneUnsupported",
            NodeErrorKind::DraftLaneUnsupported { scalar: "dual" },
        ),
        row(
            "LeastDraft/NoFaces",
            NodeErrorKind::LeastDraft {
                error: Box::new(editor_core::mould::LeastDraftRefusal::NoFaces),
            },
        ),
        row(
            "LeastDraft/Angle",
            NodeErrorKind::LeastDraft {
                error: Box::new(editor_core::mould::LeastDraftRefusal::Angle(
                    topo::AskedDraft { angle: 2.0 },
                )),
            },
        ),
        row(
            "MeasureNotParallel",
            NodeErrorKind::MeasureNotParallel {
                verb: "distance",
                a: "plane",
                b: "plane",
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
        ),
        row(
            "AssertionDimension",
            NodeErrorKind::AssertionDimension {
                measured: Dimension::Length,
                bound: Dimension::Angle,
            },
        ),
    ]
}

fn extrude() -> Vec<(String, NodeErrorKind)> {
    use payloads::*;
    use sweep::ExtrudeError as E;
    [
        ("Band", E::Band(band_error())),
        ("EmptyProfile", E::EmptyProfile),
        (
            "EllipseUnbuilt",
            E::EllipseUnbuilt {
                loop_index: 0,
                segment_index: 3,
            },
        ),
        ("DegenerateExtrusion", E::DegenerateExtrusion),
        (
            "NegativeDepth",
            E::NegativeDepth {
                side: sweep::ExtrudeSide::Along,
                depth: geom_core::MarginDiag::value(-0.25),
            },
        ),
        (
            "WallFlattened",
            E::WallFlattened {
                loop_index: 0,
                segment_index: 3,
                leans: sweep::Leaning::Slide,
                refusal: geom::RadiusRefusal::Band(diag()),
            },
        ),
        (
            "ExtrusionEscalated",
            E::ExtrusionEscalated { source: diag() },
        ),
        (
            "CosurfaceEscalated",
            E::CosurfaceEscalated {
                loop_index: 0,
                vertex_index: 3,
                source: diag(),
            },
        ),
        (
            "SliverJoin(leaning)",
            E::SliverJoin {
                loop_index: 0,
                vertex_index: 3,
                leans: Some(sweep::Leaning::Vector),
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Span,
                    named(geom_brep::WedgeRead::Wedge.erased()),
                ),
            },
        ),
        (
            "SliverJoin(slid)",
            E::SliverJoin {
                loop_index: 0,
                vertex_index: 3,
                leans: Some(sweep::Leaning::Slide),
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Span,
                    named(geom_brep::WedgeRead::Wedge.erased()),
                ),
            },
        ),
        (
            "SliverJoin",
            E::SliverJoin {
                loop_index: 0,
                vertex_index: 3,
                leans: None,
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Wedge,
                    named(geom_brep::WedgeRead::Wedge.erased()),
                ),
            },
        ),
        (
            "SliverJoin(bend)",
            E::SliverJoin {
                loop_index: 0,
                vertex_index: 3,
                leans: None,
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Bend,
                    named(geom_brep::WedgeRead::SecondOrder.erased()),
                ),
            },
        ),
        (
            "SliverRim(leaning)",
            E::SliverRim {
                loop_index: 0,
                segment_index: 3,
                leans: Some(sweep::Leaning::Vector),
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Span,
                    named(geom_brep::WedgeRead::Wedge.erased()),
                ),
            },
        ),
        (
            "SliverRim(slid)",
            E::SliverRim {
                loop_index: 0,
                segment_index: 3,
                leans: Some(sweep::Leaning::Slide),
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Span,
                    named(geom_brep::WedgeRead::Wedge.erased()),
                ),
            },
        ),
        (
            "SliverRim",
            E::SliverRim {
                loop_index: 0,
                segment_index: 3,
                leans: None,
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Wedge,
                    named(geom_brep::WedgeRead::Wedge.erased()),
                ),
            },
        ),
        (
            "WallInvariant",
            E::WallInvariant {
                loop_index: 0,
                segment_index: 3,
                detail: "a wall's premise did not hold",
            },
        ),
        (
            "SliverRim(bend)",
            E::SliverRim {
                loop_index: 0,
                segment_index: 3,
                leans: None,
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Bend,
                    named(geom_brep::WedgeRead::SecondOrder.erased()),
                ),
            },
        ),
        (
            "SmoothJoinRefuted",
            E::SmoothJoinRefuted {
                edge: topo::EdgeKey::default(),
                mixed: geom_brep::MixedStations::Class {
                    transverse: 3,
                    smooth: 4,
                },
            },
        ),
        ("Op", E::Op { source: euler() }),
        (
            "NotFinished",
            E::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::NegativeVolume {
                        solid: topo::SolidKey::default(),
                    },
                ]),
            },
        ),
    ]
    .into_iter()
    .map(|(n, e)| row(&format!("Extrude/{n}"), NodeErrorKind::Extrude(e)))
    .collect()
}

fn revolve_arms() -> Vec<(&'static str, sweep::RevolveError)> {
    use payloads::*;
    use sweep::RevolveError as E;
    vec![
        ("Band", E::Band(band_error())),
        ("EmptyProfile", E::EmptyProfile),
        (
            "EllipseUnbuilt",
            E::EllipseUnbuilt {
                loop_index: 0,
                segment_index: 3,
                off: sweep::EllipseOffAxis::Principal,
            },
        ),
        ("NonFiniteAxis", E::NonFiniteAxis),
        ("UnderflowedAxis", E::UnderflowedAxis),
        ("DegenerateAxis", E::DegenerateAxis),
        ("AxisEscalated", E::AxisEscalated { source: diag() }),
        ("DegenerateAngle", E::DegenerateAngle),
        ("FullRangeAngle", E::FullRangeAngle),
        ("AngleEscalated", E::AngleEscalated { source: diag() }),
        (
            "VertexCrossesAxis",
            E::VertexCrossesAxis {
                loop_index: 0,
                vertex_index: 3,
            },
        ),
        (
            "SliverRadius",
            E::SliverRadius {
                loop_index: 0,
                vertex_index: 3,
                source: diag(),
            },
        ),
        (
            "WallRadius",
            E::WallRadius {
                loop_index: 0,
                segment_index: 3,
                refusal: geom::RadiusRefusal::Band(diag()),
            },
        ),
        (
            "WallSlope",
            E::WallSlope {
                loop_index: 0,
                segment_index: 3,
                refusal: geom::ConeSlope::new(f64::INFINITY)
                    .expect_err("a plane has no finite slope"),
            },
        ),
        (
            "WallInvariant",
            E::WallInvariant {
                loop_index: 0,
                segment_index: 3,
                detail: "a wall's premise did not hold",
            },
        ),
        (
            "ArcCrossesAxis",
            E::ArcCrossesAxis {
                loop_index: 0,
                segment_index: 3,
            },
        ),
        (
            "SliverAxisClearance",
            E::SliverAxisClearance {
                loop_index: 0,
                segment_index: 3,
                decision: sweep::ClearanceDecision::ArcReach,
                source: diag(),
            },
        ),
        (
            "ApexEndOffSheet",
            E::ApexEndOffSheet {
                loop_index: 0,
                segment_index: 3,
            },
        ),
        (
            "NonManifoldAxisContact",
            E::NonManifoldAxisContact {
                loop_index: 0,
                vertex_index: 3,
            },
        ),
        (
            "AxisGapEscalated",
            E::AxisGapEscalated {
                loop_index: 0,
                vertex_index: 3,
                source: diag(),
            },
        ),
        ("HoleTouchesAxis", E::HoleTouchesAxis { loop_index: 1 }),
        (
            "VoidInsertion",
            E::VoidInsertion {
                cavity: sweep::CavityOrigin::Hole { loop_index: 1 },
                source: topo::VoidInsertError::NotStrictlyContained {
                    shell: topo::ShellKey::default(),
                },
            },
        ),
        (
            "CosurfaceEscalated",
            E::CosurfaceEscalated {
                loop_index: 0,
                vertex_index: 3,
                source: diag(),
            },
        ),
        (
            "SliverJoin",
            E::SliverJoin {
                loop_index: 0,
                vertex_index: 3,
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Wedge,
                    named(geom_brep::WedgeRead::Wedge.erased()),
                ),
            },
        ),
        (
            "SliverJoin(bend)",
            E::SliverJoin {
                loop_index: 0,
                vertex_index: 3,
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Bend,
                    named(geom_brep::WedgeRead::SecondOrder.erased()),
                ),
            },
        ),
        (
            "SliverRim",
            E::SliverRim {
                loop_index: 0,
                segment_index: 3,
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Wedge,
                    named(geom_brep::WedgeRead::Wedge.erased()),
                ),
            },
        ),
        (
            "SliverRim(bend)",
            E::SliverRim {
                loop_index: 0,
                segment_index: 3,
                escalation: geom_brep::WedgeEscalation::at(
                    geom_brep::WedgeRung::Bend,
                    named(geom_brep::WedgeRead::SecondOrder.erased()),
                ),
            },
        ),
        (
            "Turn",
            E::Turn(geom_core::RigidMotionError::NonFinite(
                geom_core::MotionPart::Angle,
            )),
        ),
        (
            "SmoothJoinRefuted",
            E::SmoothJoinRefuted {
                edge: topo::EdgeKey::default(),
                mixed: geom_brep::MixedStations::Class {
                    transverse: 3,
                    smooth: 4,
                },
            },
        ),
        (
            "PinnedRunStation",
            E::PinnedRunStation {
                loop_index: 0,
                vertex_index: 2,
            },
        ),
        (
            "MergeUndecided",
            E::MergeUndecided {
                refusal: Box::new(topo::MergeCoplanarError::Escalated {
                    decision: topo::MergeDecision::NeighbourCoincidence,
                    diag: diag(),
                }),
            },
        ),
        ("Op", E::Op { source: euler() }),
        (
            "NotFinished",
            E::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::NegativeVolume {
                        solid: topo::SolidKey::default(),
                    },
                ]),
            },
        ),
    ]
}

fn revolve() -> Vec<(String, NodeErrorKind)> {
    revolve_arms()
        .into_iter()
        .map(|(n, e)| row(&format!("Revolve/{n}"), NodeErrorKind::Revolve(e)))
        .collect()
}

/// Every arm of a screw's refusal, its segments said as the steps that
/// draw them.
fn screw_sweep() -> Vec<(String, NodeErrorKind)> {
    use payloads::*;
    use sweep::ScrewSweepError as E;
    let at = |segment| sweep::LoopSegment {
        loop_index: 0,
        segment,
    };
    let leg = |k: usize| editor_core::ProfileEdgeRef::Piece {
        step: editor_core::StepId::new(0, k as u64),
        role: editor_core::PieceRole::Leg,
        member: Vec::new(),
    };
    let segments = [at(0), at(2)];
    [
        ("Band", E::Band(band_error())),
        ("EmptyProfile", E::EmptyProfile),
        ("SeveralRegions", E::SeveralRegions { regions: 3 }),
        ("EllipseUnbuilt", E::EllipseUnbuilt { segment: at(3) }),
        ("NotCertifying", E::NotCertifying),
        (
            "Axis",
            E::Axis {
                source: Box::new(sweep::RevolveError::NonFiniteAxis),
            },
        ),
        ("NoClimb", E::NoClimb),
        ("NoRise", E::NoRise),
        ("NoLength", E::NoLength),
        ("MeetsAxis", E::MeetsAxis),
        ("OutlineOpen", E::OutlineOpen),
        ("DegenerateArc", E::DegenerateArc { segment: 1 }),
        (
            "Undecided",
            E::Undecided {
                read: sweep::ScrewRead::AxisClearance,
                source: named(sweep::ScrewRead::AxisClearance.erased()),
            },
        ),
        (
            "TurnsMeet",
            E::TurnsMeet {
                outline: false,
                turns: 1,
                segments,
            },
        ),
        (
            "TurnsMeet(an outline)",
            E::TurnsMeet {
                outline: true,
                turns: 1,
                segments,
            },
        ),
        (
            "TurnsMeet(an outline and itself)",
            E::TurnsMeet {
                outline: true,
                turns: 0,
                segments,
            },
        ),
        (
            "TurnsMeet(one leg)",
            E::TurnsMeet {
                outline: true,
                turns: 0,
                segments: [at(1); 2],
            },
        ),
        (
            "TurnsUndecided",
            E::TurnsUndecided {
                outline: true,
                turns: 1,
                segments,
                source: Some(diag()),
            },
        ),
        (
            "TurnsUndecided(no margin)",
            E::TurnsUndecided {
                outline: true,
                turns: 1,
                segments,
                source: None,
            },
        ),
        (
            "TurnsFault",
            E::TurnsFault {
                segments,
                readings: "one reading has them cross and the other clear",
            },
        ),
        (
            "Wall",
            E::Wall {
                segment: at(1),
                source: geom_brep::ScrewFitError::Strays {
                    bound: 2.0e-6,
                    tolerance: 1.0e-9,
                    cause: geom_brep::StrayCause::Fit,
                },
            },
        ),
        (
            "Turn",
            E::Turn(geom_brep::ScrewFitError::TooManySpans {
                way: geom_brep::ScrewWay::Turn,
                target: 1.0e-12,
            }),
        ),
        (
            "SeamStructure",
            E::SeamStructure {
                source: geom_core::spline::Built::new(
                    geom_core::spline::SplineError::NonPositiveWeight {
                        index: 0,
                        weight: -1.0,
                    },
                ),
            },
        ),
        (
            "NotFinished",
            E::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::NegativeVolume {
                        solid: topo::SolidKey::default(),
                    },
                ]),
            },
        ),
        ("Op", E::Op { source: euler() }),
    ]
    .into_iter()
    .map(|(n, source)| {
        let refusal = editor_core::ScrewSweepRefusal {
            source,
            section: RecipeNodeId::new(0, tagged(3)),
            segments: (0..4).map(|k| (at(k), leg(k))).collect(),
        };
        row(
            &format!("ScrewSweep/{n}"),
            NodeErrorKind::ScrewSweep(Box::new(refusal)),
        )
    })
    .collect()
}

fn tube() -> Vec<(String, NodeErrorKind)> {
    use payloads::*;
    use sweep::TubeError as E;
    let hollow = |p: geom_core::Predicate| geom_core::Indeterminate {
        predicate: p,
        ..diag()
    };
    [
        ("Band", E::Band(band_error())),
        ("DegenerateWindow", E::DegenerateWindow),
        ("FullRangeWindow", E::FullRangeWindow),
        ("NonpositiveWall", E::NonpositiveWall { eps: 1.0e-7 }),
        ("WallExceedsRadius", E::WallExceedsRadius { eps: 1.0e-7 }),
        ("WallGapCollapsed", E::WallGapCollapsed { eps: 1.0e-7 }),
        (
            "Escalated",
            E::Escalated {
                decision: sweep::TubeDecision::WindowSpan,
                source: named(sweep::TubeDecision::WindowSpan.erased()),
            },
        ),
        (
            "Escalated(hollow)",
            E::Escalated {
                decision: sweep::TubeDecision::WallGap,
                source: hollow(sweep::TubeDecision::WallGap.erased()),
            },
        ),
        ("Revolve", E::Revolve(sweep::RevolveError::DegenerateAxis)),
    ]
    .into_iter()
    .map(|(n, e)| row(&format!("Tube/{n}"), NodeErrorKind::Tube(Box::new(e))))
    .collect()
}

fn split() -> Vec<(String, NodeErrorKind)> {
    use payloads::*;
    use topo::{
        EdgeKey, EntityId, FaceKey, FinishDesync as D, JoinError as J, LoopKey, ShellKey,
        SplitError, SplitFinishError as F, SplitReduceError as R, VertexKey,
        splitting::WallSectionFault as W,
    };
    let (face, edge, vertex) = (FaceKey::default(), EdgeKey::default(), VertexKey::default());
    let reduce = [
        ("Band", R::Band(band_error())),
        (
            "CurvedBooleanUnsupported",
            R::CurvedBooleanUnsupported {
                face,
                kind: geom::SurfaceKind::Nurbs,
            },
        ),
        (
            "WallSection(Section)",
            R::WallSection {
                face,
                why: W::Section(geom_brep::SectionError::Escalated(
                    geom_brep::SectionMargin::fixture(diag(), geom_brep::SectionQuestion::Pose),
                )),
            },
        ),
        (
            "WallSection(Carry)",
            R::WallSection {
                face,
                why: W::Carry(geom_brep::CarryError::Escalated(
                    geom_brep::CarryMargin::fixture(diag()),
                )),
            },
        ),
        (
            "WallSection(Undecided)",
            R::WallSection {
                face,
                why: W::Undecided(diag()),
            },
        ),
        ("WallSection(Node)", R::WallSection { face, why: W::Node }),
        (
            "WallSection(NoNormal)",
            R::WallSection {
                face,
                why: W::NoNormal,
            },
        ),
        (
            "WallSection(InnerLoop)",
            R::WallSection {
                face,
                why: W::InnerLoop,
            },
        ),
        (
            "WallSection(LoopUnplaced)",
            R::WallSection {
                face,
                why: W::LoopUnplaced,
            },
        ),
        (
            "WallSection(Unpaired)",
            R::WallSection {
                face,
                why: W::Unpaired,
            },
        ),
        (
            "CrossingEscalated",
            R::CrossingEscalated {
                edge,
                fault: topo::CrossWhy::Method {
                    door: geom_brep::curve_face::Door::PlaneCrossing,
                    fault: geom_brep::curve_pair::MeetFault::Escalated(diag()),
                },
            },
        ),
        (
            "TangencyUnsupported",
            R::TangencyUnsupported { face, vertex },
        ),
        (
            "KnifeEdge",
            R::KnifeEdge(topo::KnifeEdge {
                wall: face,
                at: topo::KnifeEdgeSite::Vertex(vertex),
            }),
        ),
        (
            "SideSpent",
            R::SideSpent {
                at: topo::EntityId::Face(face),
                out: geom_core::work::Allowed::fixed(geom_core::work::Cap::new(
                    &geom_core::work::Counted {
                        name: "one_side_cells",
                        unit: "cells of a spline",
                    },
                    4096,
                ))
                .ran_out(4096),
            },
        ),
        (
            "SliverVertex",
            R::SliverVertex {
                vertex,
                diag: diag(),
            },
        ),
        (
            "SliverSection",
            R::SliverSection {
                vertex,
                diag: diag(),
            },
        ),
        (
            "SliverSector",
            R::SliverSector {
                vertex,
                face,
                reading: topo::SectorReading::Escalated(diag()),
            },
        ),
        (
            "SliverSector/GrazeAgainstNeighbours",
            R::SliverSector {
                vertex,
                face,
                reading: topo::SectorReading::GrazeAgainstNeighbours {
                    margin: geom_core::MarginDiag::value(-3.0e-8),
                },
            },
        ),
        (
            "SliverSector/SmoothEdgeDisagrees",
            R::SliverSector {
                vertex,
                face,
                reading: topo::SectorReading::SmoothEdgeDisagrees(topo::TangencyReadings {
                    tangent: geom_core::MarginDiag::value(3.0e-10),
                    clear: geom_core::MarginDiag::value(3.0e-8),
                    band: band(),
                }),
            },
        ),
        (
            "NonFiniteSectorChord",
            R::NonFiniteSectorChord { vertex, face },
        ),
        (
            "UnderflowedSectorChord",
            R::UnderflowedSectorChord { vertex, face },
        ),
        (
            "SectionGermsEscalated(Line)",
            R::SectionGermsEscalated {
                vertex,
                reading: topo::SectionGermReading::Line,
                diag: diag(),
            },
        ),
        (
            "SectionGermsEscalated(Order)",
            R::SectionGermsEscalated {
                vertex,
                reading: topo::SectionGermReading::Order,
                diag: diag(),
            },
        ),
        (
            "SectionGermsUnordered(NoLine)",
            R::SectionGermsUnordered {
                vertex,
                fault: topo::SectionGermFault::NoLine,
            },
        ),
        (
            "SectionGermsUnordered(Coincident)",
            R::SectionGermsUnordered {
                vertex,
                fault: topo::SectionGermFault::Coincident,
            },
        ),
        (
            "SectionGermsUnordered(Singular)",
            R::SectionGermsUnordered {
                vertex,
                fault: topo::SectionGermFault::Singular,
            },
        ),
        (
            "SectionGermsUnordered(Alternation)",
            R::SectionGermsUnordered {
                vertex,
                fault: topo::SectionGermFault::Alternation,
            },
        ),
        (
            "SectionGermsUnordered(Crossing)",
            R::SectionGermsUnordered {
                vertex,
                fault: topo::SectionGermFault::Crossing,
            },
        ),
        (
            "ApexSection",
            R::ApexSection {
                vertex,
                face,
                reading: topo::ApexSectionReading::NoRulingInside,
            },
        ),
        (
            "VertexNearConeAxis",
            R::VertexNearConeAxis {
                vertex,
                face,
                band: band(),
            },
        ),
        (
            "ApexUndecided",
            R::ApexUndecided {
                vertex,
                face,
                diag: diag(),
            },
        ),
        ("ConsecutiveOnSectors", R::ConsecutiveOnSectors { vertex }),
        ("StaleVertex", R::StaleVertex { vertex }),
        ("LoneVertex", R::LoneVertex { vertex }),
        (
            "NoCarrierAtVertex",
            R::NoCarrierAtVertex {
                vertex,
                edge: topo::EdgeKey::default(),
            },
        ),
        ("UnrecordedSide", R::UnrecordedSide { vertex }),
        (
            "FaceReachUnread",
            R::FaceReachUnread {
                face,
                why: topo::cover::BoundaryReachUnread::LoneVertex,
            },
        ),
        (
            "UncoveredFace",
            R::UncoveredFace {
                face,
                why: topo::FaceUncovered::of_carrier(geom::cover::Uncovered::new(
                    geom::cover::Entity::Surface(geom::SurfaceKind::Plane),
                    geom::cover::Unknown::Unbounded,
                )),
            },
        ),
        ("PendingFace", R::PendingFace { face }),
        (
            "CrossingInsertion",
            R::CrossingInsertion {
                edge,
                endpoints: (vertex, vertex),
                source: Box::new(euler()),
            },
        ),
        ("Euler", R::Euler(euler())),
        (
            "LineageRow",
            R::LineageRow(topo::RowRefusal {
                rows: topo::LineageRows::Fusions,
                defect: topo::RowDefect::SelfRow,
                key: topo::Cell::Vertex(vertex),
            }),
        ),
    ]
    .map(|(n, e)| (format!("Reduce/{n}"), SplitError::Reduce(e)));
    // The join is shared by the split and the Boolean, and each wraps it
    // in its own words and recourse, so both chains are rendered.
    let join_arms = || {
        [
            ("Escalated", J::Escalated { face, diag: diag() }),
            ("DegenerateSection", J::DegenerateSection { face }),
            (
                "RingHoming",
                J::RingHoming(topo::PointInLoopError::RayExhausted {
                    r#loop: LoopKey::default(),
                }),
            ),
            (
                "RingHomingAmbiguous",
                J::RingHomingAmbiguous {
                    ring: LoopKey::default(),
                },
            ),
            (
                "RingHoming(Uncrossable)",
                J::RingHoming(topo::PointInLoopError::Uncrossable(topo::Uncrossable {
                    r#loop: LoopKey::default(),
                    edge: Default::default(),
                    carrier: topo::UncrossableCarrier::Spiric,
                })),
            ),
            (
                "RingHoming(OffPlane)",
                J::RingHoming(topo::PointInLoopError::OffPlane(topo::OffPlane {
                    r#loop: LoopKey::default(),
                    cause: topo::OffPlaneCause::Query,
                })),
            ),
            ("UnpairedLooseEnds", J::UnpairedLooseEnds { count: 3 }),
            (
                "UnpairedCrossings",
                J::UnpairedCrossings {
                    face,
                    crossings: 3,
                    unpaired: 1,
                },
            ),
            ("PartedCrossings", J::PartedCrossings { faces: [face; 2] }),
            (
                "SingleSiteSectionLoop",
                J::SingleSiteSectionLoop { count: 2 },
            ),
            ("SectionLoopMixed", J::SectionLoopMixed { face }),
            ("SectionLoopUndecided", J::SectionLoopUndecided { face }),
            ("CutInvariant", J::CutInvariant { edge }),
            (
                "Corrupt",
                J::Corrupt(topo::Unresolved::Walk(EntityId::Edge(edge))),
            ),
            ("Euler", J::Euler(euler())),
            (
                "LineageRow",
                J::LineageRow(topo::RowRefusal {
                    rows: topo::LineageRows::FaceDivisions,
                    defect: topo::RowDefect::NotFresh,
                    key: topo::Cell::Face(face),
                }),
            ),
            (
                "SectionEndEscalated(OnPlane)",
                J::SectionEndEscalated {
                    face,
                    reading: topo::SectionEndReading::OnPlane,
                    diag: diag(),
                },
            ),
            (
                "SectionEndEscalated(SquareToAxis)",
                J::SectionEndEscalated {
                    face,
                    reading: topo::SectionEndReading::SquareToAxis,
                    diag: diag(),
                },
            ),
            (
                "SectionUnresolved",
                J::SectionUnresolved {
                    face,
                    miss: topo::SectionPinMiss::Undecided {
                        check: geom_brep::CertCheck::EndpointStart,
                        diag: diag(),
                        resolution: geom_core::MarginDiag::value(4.6e-9),
                    },
                },
            ),
            (
                "SectionUnresolved(Past)",
                J::SectionUnresolved {
                    face,
                    miss: topo::SectionPinMiss::Past {
                        check: geom_brep::CertCheck::EndpointEnd,
                        sample: 8,
                        margin: geom_core::MarginDiag::value(3.5e-10),
                    },
                },
            ),
            // The two section refusals a plane-inclusive pair can reach
            // (the join reads no other): a lane bug, and the conic
            // carrier's own escalation on its minor semi-axis.
            (
                "Section",
                J::Section {
                    face,
                    source: geom_brep::SectionError::WrongLane {
                        expected: "plane×cylinder",
                    },
                },
            ),
            (
                "Section(Carrier)",
                J::Section {
                    face,
                    source: geom_brep::SectionError::Carrier(geom::EllipseInvalid::Frame(
                        geom_core::OrthonormalizeError {
                            axis: geom_core::OrthoAxis::V,
                            error: geom_core::UnitVec3Error::Escalated(payloads::named(
                                geom::EllipseFrame::Basis.erased(),
                            )),
                        },
                    )),
                },
            ),
            (
                "OpenConicChord",
                J::OpenConicChord {
                    face,
                    conic: geom_brep::OpenConic::Hyperbola,
                    source: geom_brep::ConicArcError::SpansUnsettled,
                },
            ),
            (
                "SectionInvariant",
                J::SectionInvariant {
                    face,
                    what: "a section arc with no endpoint on the face's boundary",
                },
            ),
            (
                "SectionUnwalked",
                J::SectionUnwalked(geom::PieceWalkRefusal::Exhausted),
            ),
            (
                "SectionUnarmed",
                J::SectionUnarmed {
                    face,
                    divided: geom::SurfaceKind::Plane,
                    wall: geom::SurfaceKind::Nurbs,
                },
            ),
            (
                "RunImageNotYet",
                J::RunImageNotYet {
                    face,
                    kind: geom::SurfaceKind::Sphere,
                },
            ),
            (
                "SingularTurn",
                J::SingularTurn {
                    face,
                    miss: topo::pcurves::SingularMiss::EdgesCoincide,
                },
            ),
            (
                "RunImageIncidence",
                J::RunImageIncidence {
                    face,
                    kind: geom::SurfaceKind::Cone,
                    refusal: geom_brep::PcurveCertifyError::Incidence(
                        geom_brep::IncidenceRefusal::off_chart(
                            geom::SurfaceKind::Cone,
                            geom::CurveKind::Circle,
                            "the rim's height is not shown away from the apex's",
                            Some(geom_brep::OffMargin::InBand(geom_core::MarginDiag::value(
                                4e-10,
                            ))),
                        ),
                    ),
                },
            ),
            (
                "LoopTurn",
                J::LoopTurn {
                    face,
                    unread: loop_turn(),
                },
            ),
            (
                "RingIslandUnread",
                J::RingIslandUnread {
                    face,
                    kind: geom::SurfaceKind::Cone,
                },
            ),
            (
                "DegeneratePath",
                J::DegeneratePath {
                    face,
                    site: topo::RingPathRead::ParallelSeam.erased(),
                    cause: geom_core::UnitVec3Error::Degenerate,
                },
            ),
            (
                "DegeneratePath(NonFiniteLength)",
                J::DegeneratePath {
                    face,
                    site: topo::RingPathRead::ParallelSeam.erased(),
                    cause: geom_core::UnitVec3Error::NonFiniteLength,
                },
            ),
            (
                "RunEdgeCarrierUnsupported",
                J::RunEdgeCarrierUnsupported {
                    face,
                    edge: topo::EdgeKey::default(),
                },
            ),
            (
                "SectionArcTangent",
                J::SectionArcTangent {
                    face,
                    ends: (topo::VertexKey::default(), topo::VertexKey::default()),
                },
            ),
            (
                "SectionArcEscalated",
                J::SectionArcEscalated {
                    face,
                    ends: (topo::VertexKey::default(), topo::VertexKey::default()),
                    diag: diag(),
                },
            ),
            (
                "SectionArcWidthEscalated",
                J::SectionArcWidthEscalated {
                    face,
                    ends: (topo::VertexKey::default(), topo::VertexKey::default()),
                    diag: diag(),
                },
            ),
            (
                "TangentChordEscalated",
                J::TangentChordEscalated { face, diag: diag() },
            ),
            (
                "TangentChordBendEscalated",
                J::TangentChordBendEscalated { face, diag: diag() },
            ),
            (
                "TangentChordUnspanned",
                J::TangentChordUnspanned {
                    face,
                    diag: diag(),
                    spent: None,
                },
            ),
            (
                "TangentChordRefuted",
                J::TangentChordRefuted {
                    face,
                    mixed: Some(geom_brep::MixedStations::Class {
                        transverse: 3,
                        smooth: 4,
                    }),
                },
            ),
            (
                "SectionCrossings",
                J::SectionCrossings {
                    face,
                    case: topo::ConicCrossingsCase::NotAlternating,
                    band: band(),
                },
            ),
            (
                "SectionDepartureGrazes",
                J::SectionDepartureGrazes { face, band: band() },
            ),
        ]
    };
    let join = join_arms().map(|(n, e)| (format!("Join/{n}"), SplitError::Join(e)));
    let boolean_join = join_arms().map(|(n, e)| {
        row(
            &format!("Boolean/Join/{n}"),
            NodeErrorKind::Boolean {
                error: Box::new(topo::BooleanError::from(e)),
                site: Box::default(),
            },
        )
    });
    let shell = ShellKey::default();
    let finish = [
        (
            "DegenerateSide",
            F::DegenerateSide {
                shell,
                side: topo::PlaneSide::Above,
            },
        ),
        ("TornComponent", F::TornComponent { shell }),
        (
            "UnclassifiableComponent",
            F::UnclassifiableComponent { shell },
        ),
        ("EmptyOperand", F::EmptyOperand),
        (
            "Desync(Unresolved)",
            F::Desync(D::Unresolved(topo::Unresolved::Geometry(EntityId::Vertex(
                vertex,
            )))),
        ),
        (
            "Desync(MergePending)",
            F::Desync(D::MergePending {
                side: topo::PlaneSide::Above,
            }),
        ),
        (
            "Desync(NullEdgeUncopied)",
            F::Desync(D::NullEdgeUncopied { vertex }),
        ),
        ("Desync(SectionLoops)", F::Desync(D::SectionLoops { face })),
        (
            "Desync(LoopNotACycle)",
            F::Desync(D::LoopNotACycle { face }),
        ),
        (
            "Desync(SideEmpty)",
            F::Desync(D::SideEmpty {
                side: topo::PlaneSide::Below,
            }),
        ),
        (
            "Desync(NoShell)",
            F::Desync(D::NoShell {
                solid: topo::SolidKey::default(),
            }),
        ),
        (
            "Desync(SolidsUnmerged)",
            F::Desync(D::SolidsUnmerged { solids: 2 }),
        ),
        (
            "Desync(CoincidentMerged)",
            F::Desync(D::CoincidentMerged {
                edge: topo::EdgeKey::default(),
            }),
        ),
        (
            "Desync(CoincidentOneCell)",
            F::Desync(D::CoincidentOneCell {
                edges: [topo::EdgeKey::default(); 2],
            }),
        ),
        (
            "Desync(CellUnstated)",
            F::Desync(D::CellUnstated {
                side: topo::PlaneSide::Above,
                cell: topo::Cell::Edge(topo::EdgeKey::default()),
            }),
        ),
        (
            "Carve",
            F::Carve(topo::CarveError::KeptSharesEdge {
                half_edge: topo::HalfEdgeKey::default(),
                edge,
            }),
        ),
        (
            "LineageRow",
            F::LineageRow(topo::RowRefusal {
                rows: topo::LineageRows::Fusions,
                defect: topo::RowDefect::SelfRow,
                key: topo::Cell::Vertex(vertex),
            }),
        ),
        ("Euler", F::Euler(euler())),
        ("Band", F::Band(band_error())),
        (
            "WedgeEscalated",
            F::WedgeEscalated {
                edge,
                escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Wedge, diag()),
            },
        ),
        (
            "Undescribed",
            F::Undescribed {
                edge,
                failure: topo::EdgeDescribeFailure::Crease,
            },
        ),
        (
            "ConeCornerEscalated",
            F::ConeCornerEscalated {
                vertex,
                source: diag(),
            },
        ),
        ("ConeCornerUnread", F::ConeCornerUnread { vertex }),
        (
            "WedgeEscalated(pairing)",
            F::WedgeEscalated {
                edge,
                escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Pairing, diag()),
            },
        ),
        (
            "WedgeEscalated(bend)",
            F::WedgeEscalated {
                edge,
                escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Bend, diag()),
            },
        ),
        (
            "WedgeEscalated(sign)",
            F::WedgeEscalated {
                edge,
                escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Sign, diag())
                    .at_station(3),
            },
        ),
        (
            "WedgeEscalated(arm)",
            F::WedgeEscalated {
                edge,
                escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Arm, diag()),
            },
        ),
        (
            "WedgeEscalated(end)",
            F::WedgeEscalated {
                edge,
                escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::End, diag())
                    .at_station(5),
            },
        ),
        (
            "WedgeEscalated(normal)",
            F::WedgeEscalated {
                edge,
                escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Normal, diag())
                    .at_station(1),
            },
        ),
        (
            "WedgeEscalated(image)",
            F::WedgeEscalated {
                edge,
                escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Image, diag())
                    .at_station(1),
            },
        ),
        (
            "WedgeEscalated(span)",
            F::WedgeEscalated {
                edge,
                escalation: geom_brep::WedgeEscalation::at(geom_brep::WedgeRung::Span, diag()),
            },
        ),
        (
            "WholeBodySideEscalated",
            F::WholeBodySideEscalated { edge, diag: diag() },
        ),
        (
            "EdgeOnFacesEscalated",
            F::EdgeOnFacesEscalated { edge, diag: diag() },
        ),
        (
            "SmoothJoinRefuted",
            F::SmoothJoinRefuted {
                edge,
                mixed: Some(geom_brep::MixedStations::Class {
                    transverse: 3,
                    smooth: 4,
                }),
            },
        ),
        (
            "KnifeEdge",
            F::KnifeEdge(topo::KnifeEdge {
                wall: face,
                at: topo::KnifeEdgeSite::Edge(edge),
            }),
        ),
        (
            "SectionWindingUndecided",
            F::SectionWindingUndecided {
                face,
                unread: Some(loop_turn()),
            },
        ),
        (
            "UnplacedHole(outline)",
            F::UnplacedHole(topo::splitting::UnplacedHole {
                hole: face,
                beside: None,
            }),
        ),
        (
            "UnplacedHole(beside)",
            F::UnplacedHole(topo::splitting::UnplacedHole {
                hole: face,
                beside: Some(face),
            }),
        ),
        (
            "NestingContradiction",
            F::NestingContradiction { hole: face },
        ),
        (
            "ArcNotReadInPlane",
            F::ArcNotReadInPlane {
                edge: EdgeKey::default(),
            },
        ),
        (
            "SlitUnplaced",
            F::SlitUnplaced {
                slit: face,
                in_hole: true,
            },
        ),
        (
            "SlitHoming",
            F::SlitHoming {
                slit: face,
                error: topo::PointInLoopError::RayExhausted {
                    r#loop: LoopKey::default(),
                },
            },
        ),
        (
            "OnVertexUnplaced",
            F::OnVertexUnplaced {
                vertex,
                face,
                error: topo::ContainError::RayExhausted(LoopKey::default()),
            },
        ),
        (
            "EdgeJoin",
            F::EdgeJoin {
                side: topo::PlaneSide::Above,
                refusal: join_refusal(),
            },
        ),
        (
            "ResultNotAtRest",
            F::ResultNotAtRest {
                side: topo::PlaneSide::Above,
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::JoinableVertexAtRest { vertex },
                ]),
            },
        ),
        (
            "ResultEscalated",
            F::ResultEscalated {
                side: topo::PlaneSide::Above,
                escalation: topo::CensusEscalation {
                    decision: topo::CensusDecision::Touch {
                        a: null_face(),
                        b: null_face(),
                    },
                    cause: diag(),
                },
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::CensusEscalated {
                        a: null_face(),
                        b: null_face(),
                        cause: diag(),
                    },
                ]),
            },
        ),
        (
            "Carry",
            F::Carry {
                refusal: topo::CarryRefusal::Stale { record: 0 },
            },
        ),
        (
            "Merge",
            F::Merge {
                side: topo::PlaneSide::Above,
                error: topo::MergeCoplanarError::PeriodClosure { edge },
            },
        ),
        (
            "CellOffItsSide(Verdict)",
            F::CellOffItsSide {
                side: topo::PlaneSide::Above,
                cell: EntityId::Vertex(vertex),
                reading: topo::HalfSpaceReading::Verdict(topo::PlaneSide::Below),
            },
        ),
        (
            "CellOffItsSide(Point)",
            F::CellOffItsSide {
                side: topo::PlaneSide::Below,
                cell: EntityId::Edge(edge),
                reading: topo::HalfSpaceReading::Point(diag().margin),
            },
        ),
        (
            "ResultInvalid",
            F::ResultInvalid {
                side: topo::PlaneSide::Below,
                errors: vec![topo::ValidationError::ScaffoldingEmptyLoop {
                    loop_: topo::LoopKey::default(),
                }],
            },
        ),
    ]
    .map(|(n, e)| (format!("Finish/{n}"), SplitError::Finish(e)));
    reduce
        .into_iter()
        .chain(join)
        .chain(finish)
        .chain([(
            "Pieces".to_owned(),
            SplitError::Pieces(topo::PieceSortError::NoOwner { shell }),
        )])
        .map(|(n, e)| row(&format!("Split/{n}"), NodeErrorKind::Split(e)))
        .chain(boolean_join)
        .collect()
}

fn transform() -> Vec<(String, NodeErrorKind)> {
    use topo::TransformError as E;
    [
        (
            "NoCarrier",
            E::NoCarrier {
                edge: topo::EdgeKey::default(),
            },
        ),
        (
            "Corrupt",
            E::Corrupt {
                found: "a vertex references a missing point",
            },
        ),
    ]
    .into_iter()
    .map(|(n, e)| row(&format!("Transform/{n}"), NodeErrorKind::Transform(e)))
    .chain([row(
        "Mirror/NoCarrier",
        NodeErrorKind::Mirror(E::NoCarrier {
            edge: topo::EdgeKey::default(),
        }),
    )])
    .chain(offset_fit_routes())
    .collect()
}

/// A placement's motion: each mint's non-finite part.
fn motion() -> Vec<(String, NodeErrorKind)> {
    use geom_core::{MotionPart, RigidMotionError as E};
    [
        ("NonFinite/Angle", E::NonFinite(MotionPart::Angle)),
        (
            "NonFinite/Translation",
            E::NonFinite(MotionPart::Translation),
        ),
        ("NonFinite/Anchor", E::NonFinite(MotionPart::Anchor)),
        ("NonFinite/Product", E::NonFinite(MotionPart::Product)),
        ("NonFinite/Inverse", E::NonFinite(MotionPart::Inverse)),
    ]
    .into_iter()
    .map(|(n, e)| row(&format!("Motion/{n}"), NodeErrorKind::Motion(e)))
    .collect()
}

/// One certification refusal per ending the certifier's typed routing
/// gives (D4 ¶1), with that whole ending:
/// - a sized decision's lever and the tolerance below `m/K`, on its
///   in-band arm, and the same lever and conditional on its definite
///   zero arm, which has no margin to quote;
/// - the span's own lever;
/// - a collapse gate's own decision (a lever arm, a spline's metered
///   length), undecided and decided: its lever, with what a floor at or
///   below zero means on a spline meter, and on a poisoned margin what
///   that may mean;
/// - a poisoned margin on a sized decision: the lever, and what it may
///   mean;
/// - an exact residual's kernel-defect ending;
/// - an approximation's last resort.
///
/// The band is fixed rather than the run's witness band, so the rendered
/// band numbers and the quoted `m/K` are the same at every eps row.
fn certify_refusals() -> Vec<(&'static str, geom_brep::CertifyError, &'static str)> {
    use geom_brep::{CertCheck, CertifyError};
    use geom_core::{Band, Indeterminate, MarginDiag};
    let band = Band::new(1.0e-9, 1.0e-8).expect("a fixed, ordered band");
    let escalated = |check, margin| CertifyError::Escalated {
        check,
        sample: 4,
        cause: Indeterminate {
            margin,
            band,
            predicate: geom_brep::WedgeRead::Wedge.erased(),
            terminal_sliver: false,
        },
    };
    let in_band = MarginDiag::value(5.0e-9);
    vec![
        (
            "transversality",
            escalated(CertCheck::Transversality, in_band),
            "Recourse: move the geometry so the surfaces cross at a clearer angle, or, if this \
             angle is intended, tighten the tolerance below 5e-10 m",
        ),
        (
            "not-transverse",
            CertifyError::NotTransverse {
                lever: None,
                sample: 4,
                verdict: geom_brep::recourse::Refused::Zero(geom_brep::recourse::Classified {
                    margin: MarginDiag::value(5.0e-10),
                    band,
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                }),
            },
            "Recourse: move the geometry so the surfaces cross at a clearer angle, or, if this \
             angle is intended, tighten the tolerance below 5e-11 m",
        ),
        (
            "not-transverse, tangent",
            CertifyError::NotTransverse {
                lever: None,
                sample: 4,
                verdict: geom_brep::recourse::Refused::Zero(geom_brep::recourse::Classified {
                    margin: MarginDiag::value(0.0),
                    band,
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                }),
            },
            "Recourse: move the geometry so the surfaces cross at a clearer angle",
        ),
        (
            "span",
            escalated(CertCheck::ParamSpan, in_band),
            "Recourse: move the geometry so this edge runs forward over a clear length, or, if \
             this length is intended, tighten the tolerance below 5e-10 m",
        ),
        (
            "invalid",
            escalated(CertCheck::Transversality, MarginDiag::INVALID),
            "Recourse: move the geometry so the surfaces cross at a clearer angle; an unreadable margin may indicate a kernel bug worth reporting",
        ),
        (
            "lever arm",
            escalated(CertCheck::TransversalityArm, in_band),
            "Recourse: move the geometry so that edge's faces clearly run farther and none curves \
             tightly there, or, if this width or the gap its faces open is intended, \
             tighten the tolerance below 5e-10 m",
        ),
        (
            "lever arm, enclosure",
            escalated(
                CertCheck::TransversalityArm,
                MarginDiag::enclosure(2.0e-9, 5.0e-9),
            ),
            "Recourse: move the geometry so that edge's faces clearly run farther and none curves \
             tightly there, or, if this width or the gap its faces open is intended, \
             tighten the tolerance below 2e-10 m",
        ),
        (
            "no lever arm",
            CertifyError::ArmCollapsed {
                sample: 4,
                verdict: geom_brep::recourse::Refused::Zero(geom_brep::recourse::Classified {
                    margin: MarginDiag::value(0.0),
                    band,
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                }),
            },
            "Recourse: move the geometry so that edge's faces clearly run farther and none curves \
             tightly there; faces of no extent or a cone's point leave no angle to measure",
        ),
        (
            "negative lever arm",
            CertifyError::ArmCollapsed {
                sample: 4,
                verdict: geom_brep::recourse::Refused::Negative {
                    margin: MarginDiag::value(-1e-3),
                },
            },
            "Recourse: move the geometry so that edge's faces clearly run farther and none curves \
             tightly there; faces of no extent or a cone's point leave no angle to measure",
        ),
        (
            "spline meter turns back",
            CertifyError::SpanMeterCollapsed {
                verdict: geom_brep::recourse::Refused::Negative {
                    margin: MarginDiag::value(-1.0),
                },
            },
            "Recourse: move the geometry so this spline edge runs steadily forward, never stalling \
             or turning back; if it does neither, the speed floor has reached its limit, which is \
             worth reporting",
        ),
        (
            "spline meter, invalid",
            escalated(CertCheck::ParamSpanMeter, MarginDiag::INVALID),
            "Recourse: move the geometry so this spline edge runs steadily forward, never stalling \
             or turning back; an unreadable margin may indicate a kernel bug worth \
             reporting",
        ),
        (
            "endpoint",
            escalated(CertCheck::EndpointStart, in_band),
            geom_core::KERNEL_DEFECT_ENDING,
        ),
        (
            "surface-residual",
            escalated(
                CertCheck::SurfaceResidual {
                    surface: topo::SurfaceKey::default(),
                },
                in_band,
            ),
            geom_core::KERNEL_LIMIT_RECOURSE,
        ),
    ]
}

/// [`certify_refusals`] as the feature tree meets them at a build: a
/// sweep's attachment of an edge it minted.
fn certify_refusal_routes() -> Vec<(String, NodeErrorKind)> {
    certify_refusals()
        .into_iter()
        .map(|(route, source, _)| {
            row(
                &format!("Extrude/Op/DescriptionUncertified/Routed/{route}"),
                NodeErrorKind::Extrude(sweep::ExtrudeError::Op {
                    source: topo::EulerOpError::DescriptionUncertified {
                        edge: topo::EdgeSubject::Minted,
                        error: source,
                    },
                }),
            )
        })
        .collect()
}

/// A certification refusal ends in the one ending its decision and
/// verdict route it to, whole, with one recourse marker and no
/// declaration: certification takes none.
#[test]
fn every_certify_refusal_ends_in_its_routed_sentence() {
    let rows = certify_refusal_routes();
    let routed = certify_refusals();
    assert_eq!(rows.len(), routed.len());
    for ((name, kind), (route, _, ending)) in rows.into_iter().zip(routed) {
        let text = as_the_viewer_shows_it(kind);
        assert!(text.ends_with(ending), "{name}: {text}");
        if route == "transversality" {
            assert_eq!(
                text,
                "node 000000000005 failed: the extrude op refused: an Euler operation refused: \
                 the minted edge's description does not certify: the crossing angle at sample 4 \
                 escalated: margin 5e-9 lies inside the ambiguity band (1e-9, 1e-8). Recourse: move the geometry so the \
                 surfaces cross at a clearer angle, or, if this angle is intended, tighten the \
                 tolerance below 5e-10 m"
            );
        }
        assert_eq!(
            test_utils::refusal::recourse_markers(&text),
            1,
            "{name}: {text}"
        );
        assert!(!text.contains("declare"), "{name}: {text}");
    }
}

const SPLIT: &str = "Recourse: split the face clear of any pole, cusp or pinch";
const DISTANCE: &str =
    "Recourse: use an offset distance of smaller magnitude, or offset to the other side";
const WALL: &str = "Recourse: use a thinner wall";

/// One `Meter/Escalated` sample per ending its meter's decision gives an
/// undecided margin (D4 ¶1), with that whole ending: each meter's lever
/// and the tolerance below `m/K` on a positive margin in band; the lever
/// alone on an enclosure straddling zero, which no smaller tolerance
/// passes; and on a poisoned margin the lever and what it may mean.
///
/// The band is fixed rather than the run's witness band, so the quoted
/// `m/K` is the same at every eps row. `curvature` is the curvature
/// meter's lever on the route read ([`DISTANCE`] or [`WALL`]).
fn meter_escalations(curvature: &str) -> Vec<(&'static str, geom_brep::OffsetFitError, String)> {
    use geom_brep::offset_meters::{Meter, MeterError};
    use geom_core::{Band, Indeterminate, MarginDiag};
    let band = Band::new(1.0e-9, 1.0e-8).expect("a fixed, ordered band");
    let escalated = |meter: Meter, margin| {
        geom_brep::OffsetFitError::Meter(MeterError::Escalated {
            meter,
            source: Indeterminate {
                margin,
                band,
                predicate: meter.erased(),
                terminal_sliver: false,
            },
        })
    };
    let in_band = MarginDiag::value(5.0e-9);
    let wide = MarginDiag::enclosure(-2.0e-9, 4.0e-9);
    let tighten = |lever: &str, size: &str| {
        format!("{lever}, or, if this {size} is intended, tighten the tolerance below 5e-10 m")
    };
    vec![
        (
            "curvature",
            escalated(Meter::CurvatureHeadroom, in_band),
            tighten(curvature, "clearance"),
        ),
        (
            "curvature-enclosure",
            escalated(Meter::CurvatureHeadroom, wide),
            curvature.to_owned(),
        ),
        (
            "floor",
            escalated(Meter::NormalFloor, in_band),
            tighten(SPLIT, "thinness"),
        ),
        (
            "floor-enclosure",
            escalated(Meter::NormalFloor, wide),
            SPLIT.to_owned(),
        ),
        (
            "invalid",
            escalated(Meter::CurvatureHeadroom, MarginDiag::INVALID),
            format!(
                "{curvature}; an unreadable margin may indicate a kernel bug worth \
                 reporting"
            ),
        ),
    ]
}

/// The ending of each definite meter sample `topo`'s roster carries, by
/// its row's arm: a zero verdict with a positive margin inside the zero
/// band is band-decided and names the tolerance below `m/K`; a floor of
/// exactly zero, which no tolerance resolves, names the lever and says a
/// face with no degeneracy is worth reporting; a sign-certain fold names
/// the lever alone. `curvature` is as [`meter_escalations`] takes it.
fn meter_verdicts(curvature: &str) -> [(&'static str, String); 4] {
    [
        (
            "Meter/NormalFloor",
            format!(
                "{SPLIT}, or, if this thinness is intended, tighten the tolerance below 5e-11 m"
            ),
        ),
        (
            "Meter/NormalFloor#2",
            format!("{SPLIT}; if it has none, this may indicate a kernel bug worth reporting"),
        ),
        ("Meter/CurvatureHeadroom", curvature.to_owned()),
        (
            "Meter/CurvatureHeadroom#2",
            format!(
                "{curvature}, or, if this clearance is intended, tighten the tolerance below \
                 5e-11 m"
            ),
        ),
    ]
}

/// The endings the shell route alone gives the fit's other arms about
/// the move's length, by row: the unbounded fit's `best: None` sample
/// names a thicker wall, the one stopped while its bounded part grew
/// names more work before it, and an invalid request is the op's own defect
/// (its thickness gate and its tolerance witness never make one).
fn wall_endings() -> [(&'static str, String); 3] {
    [
        (
            "OpenAtWall",
            "Recourse: allow more work, with a work factor above 1, or use a thicker wall"
                .to_owned(),
        ),
        (
            "BoundNotFinite#2",
            "Recourse: use a thicker wall".to_owned(),
        ),
        ("InvalidRequest", geom_core::KERNEL_DEFECT_ENDING.to_owned()),
    ]
}

/// Every `geom_brep::OffsetFitError` arm, through each feature-tree
/// route that can raise it.
///
/// **Which route renders which arms.** The offset fit's refusals reach
/// the feature tree two ways:
///
/// - **The shell op's face replacement** (`Shell/Face/Fit/…`): the
///   fit lane's mint runs the whole fit loop and then certifies, so it
///   raises every arm but `WindowUnsupported` (the mint certifies over
///   the chart rectangle it fitted), `Limb` (a limb refusing at the
///   mint is `MintLimb`) and `Band` (below). The loop's own
///   terminations — `SeedOverCap`, `WallReached`, `OpenAtWall`, `IdleAtWall`,
///   `BoundNotFinite`, `RefinementStalled` — and the interpolation's `Fit`, `Structure`
///   and `NonFiniteSample` reach the user by this route, and so does
///   `MintLimb`, whose re-fit is the call that refused, so it ends in
///   the kernel-defect ending.
/// - **An offset face's finish** (`NotFinished/ApproxCertification/…`):
///   tier 3 re-derives a stored face's certificate, so it raises the
///   certifier's arms on a fit it did not make; the rows here are the
///   ones no build route raises — `PatchBound`, `WindowUnsupported` and
///   `Limb` — and `Meter` is the shell's route's.
///
/// `Band` reaches neither route. Both derive the run's band before they
/// reach the door and refuse on it themselves (`ShellError::Band`,
/// `ValidationError::Band`), so it has no row here.
///
/// The roster is `topo`'s: every `OffsetFitError` sample
/// `validation_error_samples` carries, which `topo`'s coverage row holds
/// complete over the enum's variants, over `MeterError`'s and (by
/// `strum`) over `PatchBoundError`'s. `Meter/Escalated` ends by its
/// meter and margin, so the rows add one per ending
/// ([`meter_escalations`]).
fn offset_fit_routes() -> Vec<(String, NodeErrorKind)> {
    use geom_brep::OffsetFitError as O;
    use topo::{FaceKey, ReplaceFaceError, ShellError};
    let mut roster: Vec<(String, O)> = topo::test_support::validation_error_samples()
        .into_iter()
        .filter_map(|(_, e)| match e {
            topo::ValidationError::ApproxCertification { error, .. } => Some(error),
            _ => None,
        })
        .map(|source| {
            // The variant and the variant it carries, read off `Debug`:
            // `Meter(NormalFloor`, `BoundNotFinite`.
            let debug = format!("{source:?}");
            let arm: String = debug
                .chars()
                .take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '('))
                .collect();
            (arm.trim_end_matches('(').replace('(', "/"), source)
        })
        .collect();
    // The roster is borrowed, so its reach is checked on the roster
    // itself: a sample list that stopped carrying an arm would
    // otherwise shrink these rows silently. `WallReached`,
    // `BoundNotFinite`, `Limb` and `MintLimb` each carry two samples
    // (both walls, both `best` cases, both limbs).
    for (arm, samples) in [
        ("Meter/NormalFloor", 2),
        ("Meter/CurvatureHeadroom", 2),
        ("Meter/Escalated", 1),
        ("PatchBound/", 6),
        ("Fit/", 1),
        ("Structure/", 1),
        ("InvalidRequest", 1),
        ("NonFiniteSample", 1),
        ("SeedOverCap", 1),
        ("WallReached", 2),
        ("OpenAtWall", 1),
        ("IdleAtWall", 1),
        ("BoundNotFinite", 2),
        ("RefinementStalled", 1),
        ("WindowUnsupported", 1),
        ("Limb", 2),
        ("MintLimb", 2),
    ] {
        let have = roster.iter().filter(|(n, _)| n.starts_with(arm)).count();
        assert!(
            have >= samples,
            "the roster carries {have} OffsetFitError::{arm} sample(s), under {samples}"
        );
    }
    roster.extend(
        // The sources alone: a source does not depend on the lever,
        // which only the endings read, per route, in the test.
        meter_escalations(DISTANCE)
            .into_iter()
            .map(|(route, source, _ending)| (format!("Meter/Escalated/{route}"), source)),
    );
    let face = FaceKey::default();
    let mut rows = Vec::new();
    for (arm, source) in roster {
        if matches!(
            source,
            O::PatchBound(_) | O::WindowUnsupported { .. } | O::Limb { .. }
        ) {
            rows.push(row(
                &format!("NotFinished/ApproxCertification/{arm}"),
                NodeErrorKind::NotFinished {
                    findings: topo::NotFinished::for_tests(vec![
                        topo::ValidationError::ApproxCertification {
                            face,
                            error: source.clone(),
                        },
                    ]),
                },
            ));
        }
        if !matches!(
            source,
            O::WindowUnsupported { .. } | O::Limb { .. } | O::Band(_)
        ) {
            rows.push(row(
                &format!("Shell/Face/Fit/{arm}"),
                shell_refused(ShellError::Face {
                    face,
                    error: Box::new(ReplaceFaceError::<f64>::Fit {
                        face,
                        error: source.clone(),
                    }),
                }),
            ));
        }
    }
    // Two samples of one arm are two different sentences; the row id
    // says which by position.
    let mut seen = std::collections::BTreeMap::<String, usize>::new();
    for (name, _) in &mut rows {
        let n = seen.entry(name.clone()).or_default();
        *n += 1;
        if *n > 1 {
            name.push_str(&format!("#{n}"));
        }
    }
    rows
}

/// Three profiles' worth of drawn sides: an outer loop of four and a
/// hole of two, profile `n`'s side `k` the leg of a step of its own.
fn drawn(n: u64) -> editor_core::ProfilePieces {
    use editor_core::{ProfileEdgeRef, StepId};
    let edges: Vec<Vec<ProfileEdgeRef>> = [4, 2]
        .iter()
        .zip(1u64..)
        .map(|(&sides, l)| {
            (0..sides)
                .map(|k| ProfileEdgeRef::Piece {
                    step: StepId::new(0, tagged(100 * n + 10 * l + k)),
                    role: profile::PieceRole::Leg,
                    member: Vec::new(),
                })
                .collect()
        })
        .collect();
    editor_core::ProfilePieces {
        vertices: edges
            .iter()
            .map(|loop_| loop_.iter().filter_map(ProfileEdgeRef::start).collect())
            .collect(),
        reversed: vec![false; edges.len()],
        joined: std::collections::BTreeMap::new(),
        regions: vec![editor_core::RegionRef::Section; edges.len()],
        written: (0..edges.len()).collect(),
        edges,
    }
}

/// A loft's skin refusal over three profiles.
fn skinned(error: sweep::SkinError) -> NodeErrorKind {
    NodeErrorKind::Skin {
        error: Box::new(error),
        sections: (1..=3)
            .map(|n| editor_core::SkinSection {
                profile: RecipeNodeId::new(0, tagged(n)),
                pieces: drawn(n),
            })
            .collect(),
    }
}

fn skin_arms() -> Vec<(&'static str, sweep::SkinError)> {
    use payloads::diag;
    use sweep::{MatchError as M, SkinError as E};
    let tried = |name, refusal| (name, E::Match(refusal));
    let vertex = sweep::MatchSite::Vertex {
        section: 1,
        loop_index: 0,
        vertex: 1,
    };
    let side = |section| sweep::MatchSite::Side {
        section,
        loop_index: 0,
        side: 1,
    };
    vec![
        ("TooFewSections", E::TooFewSections { have: 1, need: 2 }),
        tried(
            "Match/LoopCounts",
            M::LoopCounts {
                section: 2,
                first: 2,
                this: 1,
            },
        ),
        tried(
            "Match/VertexCounts",
            M::VertexCounts {
                loop_index: 1,
                counts: [(0, 2), (2, 9)],
                wraps: true,
            },
        ),
        tried(
            "Match/VertexWithoutStrut",
            M::VertexWithoutStrut {
                section: 2,
                loop_index: 0,
                vertex: 3,
            },
        ),
        tried(
            "Match/EndCount",
            M::EndCount {
                strut: 1,
                ends: 1,
                sections: 3,
            },
        ),
        tried(
            "Match/NoSuchLoop",
            M::NoSuchLoop {
                strut: 1,
                loop_index: 2,
                loops: 1,
            },
        ),
        tried(
            "Match/NoSuchEnd",
            M::NoSuchEnd {
                strut: 1,
                section: 2,
                loop_index: 0,
                named: 7,
                sides: 4,
            },
        ),
        tried(
            "Match/EndUndecided",
            M::EndUndecided {
                strut: 1,
                section: 2,
                loop_index: 0,
                side: 3,
                source: diag(),
            },
        ),
        tried(
            "Match/EndsUndecided",
            M::EndsUndecided {
                struts: [1, 2],
                section: 2,
                loop_index: 0,
                source: diag(),
            },
        ),
        tried(
            "Match/EndNotWithin",
            M::EndNotWithin {
                strut: 1,
                section: 2,
                loop_index: 0,
                side: 3,
            },
        ),
        tried("Match/StrutTwice", M::StrutTwice { struts: [1, 2] }),
        tried(
            "Match/WallsUndecided",
            M::WallsUndecided {
                loop_index: 0,
                one_point: None,
            },
        ),
        tried(
            "Match/WallsUndecided(one vertex)",
            M::WallsUndecided {
                loop_index: 0,
                one_point: Some(1),
            },
        ),
        tried(
            "Match/StrutsCross",
            M::StrutsCross {
                struts: [1, 2],
                section: 2,
                loop_index: 0,
            },
        ),
        tried(
            "Match/WallsFold",
            M::WallsFold {
                sections: [1, 2],
                loop_index: 0,
                at: sweep::WallsMeet::Strut { strut: 1 },
                pinched: false,
                opposed: Some([1, 2]),
                join: Some(2),
            },
        ),
        tried(
            "Match/WallsFold(a pinch, no match known)",
            M::WallsFold {
                sections: [1, 2],
                loop_index: 0,
                at: sweep::WallsMeet::Strut { strut: 1 },
                pinched: true,
                opposed: Some([1, 2]),
                join: None,
            },
        ),
        tried(
            "Match/WallsFold(a cap)",
            M::WallsFold {
                sections: [1, 2],
                loop_index: 0,
                at: sweep::WallsMeet::Cap {
                    section: 2,
                    wall: 1,
                },
                pinched: false,
                opposed: None,
                join: None,
            },
        ),
        tried(
            "Match/NotParallel",
            M::NotParallel {
                section: 1,
                in_order: true,
            },
        ),
        tried(
            "Match/ParallelUndecided",
            M::ParallelUndecided {
                section: 1,
                source: diag(),
            },
        ),
        tried(
            "Match/NotConvex",
            M::NotConvex {
                at: vertex,
                in_order: true,
            },
        ),
        tried(
            "Match/ConvexUndecided",
            M::ConvexUndecided {
                at: vertex,
                source: diag(),
            },
        ),
        tried(
            "Match/FacingUndecided",
            M::FacingUndecided {
                sides: [side(0), side(1)],
                source: Some(diag()),
            },
        ),
        tried(
            "Match/FacingUndecided(three)",
            M::FacingUndecided {
                sides: [side(0), side(1)],
                source: None,
            },
        ),
        tried(
            "Match/StationUndecided",
            M::StationUndecided {
                at: vertex,
                source: Some(diag()),
            },
        ),
        tried(
            "Match/StationUndecided(three)",
            M::StationUndecided {
                at: vertex,
                source: None,
            },
        ),
        tried(
            "Match/HolesCross",
            M::HolesCross {
                holes: [0, 1],
                slab: 0,
            },
        ),
        tried(
            "Match/HolesUndecided",
            M::HolesUndecided {
                holes: [0, 1],
                slab: 0,
                source: diag(),
            },
        ),
        (
            "StrutsShareASlab",
            E::StrutsShareASlab {
                loop_index: 1,
                wall: 12,
                slab: 10,
            },
        ),
        (
            "CornerRimDegree",
            E::CornerRimDegree {
                loop_index: 1,
                wall: 12,
                section: 10,
            },
        ),
        (
            "PlacementCount",
            E::PlacementCount {
                sections: 3,
                placements: 1,
            },
        ),
        (
            "NotCompatible",
            E::NotCompatible {
                section: 2,
                expected: 4,
                found: 5,
            },
        ),
        (
            "DomainNotUnit",
            E::DomainNotUnit {
                section: 2,
                domain: (0.0, 2.0),
            },
        ),
        (
            "BadDegree",
            E::BadDegree {
                degree: 3,
                sections: 2,
            },
        ),
        ("PathFoldsBack", E::PathFoldsBack { station: 4 }),
        (
            "PathRollAlongTangent",
            E::PathRollAlongTangent { station: 4 },
        ),
        (
            "PathStationsCoincide",
            E::PathStationsCoincide { station: 4 },
        ),
        ("PathTangentVanishes", E::PathTangentVanishes { station: 4 }),
        ("RowMotionUndecided", E::RowMotionUndecided { row: 1 }),
        ("NoParameterStep", E::NoParameterStep { section: 2 }),
        (
            "ParametersInvalid",
            E::ParametersInvalid {
                params: 2,
                sections: 3,
            },
        ),
        (
            "Fit",
            E::Fit(geom_core::spline::Built::new(
                geom::FitError::TooFewPoints { have: 1, need: 2 },
            )),
        ),
        (
            "KnotAlgebra",
            E::KnotAlgebra(geom_core::spline::Built::new(
                geom_core::spline::KnotAlgebraError::KnotNotPresent { u: 0.5 },
            )),
        ),
        (
            "PathUndecided",
            E::PathUndecided {
                station: 2,
                which: sweep::PathDecision::FoldBack,
                source: payloads::diag(),
            },
        ),
        ("StationNotFinite", E::StationNotFinite { station: 2 }),
        ("Band", E::Band(payloads::band_error())),
        (
            "Structure",
            E::Structure(geom_core::spline::Built::new(
                geom_core::SplineError::DomainInvalid { lo: 1.0, hi: 0.0 },
            )),
        ),
    ]
}

/// One profile's refusals, each named by its arms, for each wrapper
/// that names the profile.
fn section_arms() -> Vec<(String, sweep::SkinError)> {
    use sweep::{ProfileRefusal as S, SegmentError as G, SkinError as E};
    let sources = [
        (
            "Invalid",
            S::Invalid(profile::ProfileError::EmptyLoop { loop_index: 0 }),
        ),
        ("Empty", S::Empty),
        ("SeveralRegions", S::SeveralRegions { regions: 3 }),
        (
            "Segment/Degenerate",
            S::Segment(G::Degenerate {
                what: "zero-length chord",
            }),
        ),
        (
            "Segment/ArcSweepUndecided",
            S::Segment(G::ArcSweepUndecided {
                which: sweep::ArcSweepDecision::SubArcCount,
                margin: geom_core::MarginDiag::enclosure(-0.25, 0.5),
            }),
        ),
        ("Segment/EllipseUnbuilt", S::Segment(G::EllipseUnbuilt)),
        (
            "Segment/Structure",
            S::Segment(G::Structure(geom_core::spline::Built::new(
                geom_core::SplineError::WeightSignUndecided {
                    index: 1,
                    margin: geom_core::MarginDiag::enclosure(-0.25, 0.5),
                },
            ))),
        ),
        (
            "Segment/Structure(KernelLimit)",
            S::Segment(G::Structure(geom_core::spline::Built::new(
                geom_core::SplineError::DomainInvalid { lo: 1.0, hi: 0.0 },
            ))),
        ),
    ];
    sources
        .into_iter()
        .flat_map(|(n, source)| {
            [
                (
                    format!("Section/{n}"),
                    E::Section {
                        section: 2,
                        source: source.clone(),
                    },
                ),
                (format!("Profile/{n}"), E::Profile(source)),
            ]
        })
        .collect()
}

fn skin() -> Vec<(String, NodeErrorKind)> {
    skin_arms()
        .into_iter()
        .map(|(n, e)| (n.to_owned(), e))
        .chain(section_arms())
        .map(|(n, e)| row(&format!("Skin/{n}"), skinned(e)))
        .collect()
}

fn loft() -> Vec<(String, NodeErrorKind)> {
    use payloads::*;
    use sweep::LoftError as E;
    let segment = |loop_index, segment| sweep::LoopSegment {
        loop_index,
        segment,
    };
    [
        ("Band", E::Band(band_error())),
        (
            "Skin",
            E::Skin(sweep::SkinError::TooFewSections { have: 1, need: 2 }),
        ),
        ("Euler", E::Euler(euler())),
        ("SectionRim", E::SectionRim { section: 1 }),
        ("SectionNotFinite", E::SectionNotFinite { section: 1 }),
        ("ReversedStacking", E::ReversedStacking { slab: 1 }),
        ("DegenerateStacking", E::DegenerateStacking { slab: 1 }),
        (
            "PinnedCorner",
            E::PinnedCorner {
                loop_index: 1,
                at: sweep::PinnedSite::Segment(12),
                slab: 10,
                moving: 11,
            },
        ),
        (
            "TurnUndecided",
            E::TurnUndecided {
                slab: 1,
                loop_index: 0,
                at: sweep::WallsMeet::Strut { strut: 1 },
                source: diag(),
            },
        ),
        (
            "CornerRimFlat",
            E::CornerRimFlat {
                loop_index: 1,
                wall: 12,
                slab: 10,
            },
        ),
        (
            "CornerEscalated",
            E::CornerEscalated {
                loop_index: 1,
                corner: 12,
                slab: 10,
                source: diag(),
            },
        ),
        (
            "JointEscalated",
            E::JointEscalated {
                loop_index: 1,
                segment: 12,
                joint: 2,
                slab: 10,
                source: diag(),
            },
        ),
        (
            "SectionsTouch",
            E::SectionsTouch {
                slab: 10,
                segments: [segment(1, 12), segment(2, 13)],
                shared: 1,
            },
        ),
        (
            "ClearanceUndecided",
            E::ClearanceUndecided {
                slab: 10,
                segments: [segment(1, 12), segment(2, 13)],
                source: diag(),
            },
        ),
        (
            "ClearanceFault",
            E::ClearanceFault {
                slab: 10,
                segments: [segment(1, 12), segment(2, 13)],
                readings: "the pose's discriminant and its root count",
            },
        ),
        ("FarSectionNotForward", E::FarSectionNotForward { slab: 1 }),
        (
            "FarStackingEscalated",
            E::FarStackingEscalated {
                slab: 1,
                source: diag(),
            },
        ),
        (
            "StackingEscalated",
            E::StackingEscalated {
                slab: 1,
                source: diag(),
            },
        ),
        (
            "NotFinished",
            E::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::NegativeVolume {
                        solid: topo::SolidKey::default(),
                    },
                ]),
            },
        ),
    ]
    .into_iter()
    .map(|(n, e)| row(&format!("Loft/{n}"), NodeErrorKind::Loft(e)))
    .collect()
}

fn blend() -> Vec<(String, NodeErrorKind)> {
    use geom_core::{Indeterminate, MarginDiag, Sign};
    use payloads::*;
    use sweep::blend::{
        BlendDecision, BlendError as E, BlendKind, BlendSite, Breach, ClassifiedMargin,
        KnifeRefusal, OddEdge, PairMiss, UnbuiltEnd,
    };
    use topo::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};
    let (face, edge, vertex) = (FaceKey::default(), EdgeKey::default(), VertexKey::default());
    let decided = |predicate, m: f64, sign| ClassifiedMargin {
        predicate,
        reading: MarginDiag::value(m),
        band: band(),
        sign,
    };
    let escalated = |predicate| Indeterminate {
        predicate,
        ..diag()
    };
    [
        ("Band", E::Band(band_error())),
        ("ChainNotConnected", E::ChainNotConnected { edge }),
        (
            "RadiusHeadroom",
            E::RadiusHeadroom {
                face,
                margin: decided(
                    sweep::blend::BlendDecision::RadiusHeadroom.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
                radius: 0.5,
            },
        ),
        (
            "FaceClearanceUncertified",
            E::FaceClearanceUncertified {
                face,
                margin: decided(
                    sweep::blend::BlendDecision::FaceClearance.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
                gap: MarginDiag::value(0.2),
                fit: None,
                cross_chain: false,
            },
        ),
        (
            "FaceClearanceUncertified(cross-chain)",
            E::FaceClearanceUncertified {
                face,
                margin: decided(
                    sweep::blend::BlendDecision::FaceClearance.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
                gap: MarginDiag::value(0.2),
                fit: None,
                cross_chain: true,
            },
        ),
        (
            "FaceClearance",
            E::FaceClearance {
                at: topo::EntityId::Face(face),
                chain: sweep::blend::Convexity::Concave,
                margin: decided(
                    sweep::blend::BlendDecision::FaceClearance.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
                bounded: false,
            },
        ),
        (
            "FaceClearance(bounded, another band)",
            E::FaceClearance {
                at: topo::EntityId::Edge(edge),
                chain: sweep::blend::Convexity::Convex,
                margin: decided(
                    sweep::blend::BlendDecision::FaceClearance.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
                bounded: true,
            },
        ),
        (
            "ReachSpent",
            E::ReachSpent {
                at: topo::EntityId::Face(face),
                chain: sweep::blend::Convexity::Convex,
                reached: MarginDiag::value(-1e-3),
                out: geom_core::work::Allowed::fixed(geom_core::work::Cap::new(
                    &geom_core::work::Counted {
                        name: "a_rows_cells",
                        unit: "cells of a face beside a band",
                    },
                    8,
                ))
                .ran_out(8),
            },
        ),
        (
            "WedgeUnsettled(lamina)",
            E::WedgeUnsettled {
                edge,
                wedge: sweep::blend::UnsettledWedge::Lamina,
            },
        ),
        (
            "KnifeEdge(no room)",
            E::KnifeEdge {
                meet: sweep::blend::Meet::Edge(edge),
                margin: decided(
                    sweep::blend::BlendDecision::KnifeRoom.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
                refusal: KnifeRefusal::NoRoom { radius: 1.2 },
            },
        ),
        (
            "BallDoesNotFit",
            E::BallDoesNotFit {
                meet: sweep::blend::Meet::Edge(edge),
                margin: decided(
                    sweep::blend::BlendDecision::BallRoom.erased(),
                    -0.2,
                    Sign::Negative,
                ),
                radius: 0.6,
            },
        ),
        (
            "SetbackDoesNotFit",
            E::SetbackDoesNotFit {
                meet: sweep::blend::Meet::Edge(edge),
                margin: decided(
                    sweep::blend::BlendDecision::ChamferRoom.erased(),
                    -0.2,
                    Sign::Negative,
                ),
                setback: 0.6,
            },
        ),
        (
            "Ungrown/Stops",
            E::Ungrown(Box::new(sweep::blend::Ungrown {
                meet: sweep::blend::Meet::Edge(edge),
                kind: sweep::blend::BlendKind::Fillet,
                size: 0.004,
                at: geom_core::Point3::new(0.0, 0.0065, 0.0),
                why: sweep::blend::UngrownWhy::Stops {
                    stop: sweep::blend::GrowthEnd::BallDoesNotFit,
                    by: geom_core::Told::computed(&0.0035, geom_core::Dimension::Length),
                    grown: geom_core::Told::at_most(&0.00349, geom_core::Dimension::Length),
                    first: true,
                    margin: decided(
                        sweep::blend::BlendDecision::BallRoom.erased(),
                        -5e-4,
                        Sign::Negative,
                    ),
                },
            })),
        ),
        (
            "Ungrown/StopsShortOfACeiling",
            E::Ungrown(Box::new(sweep::blend::Ungrown {
                meet: sweep::blend::Meet::Edge(edge),
                kind: sweep::blend::BlendKind::Fillet,
                size: 0.0031,
                at: geom_core::Point3::new(0.0, 0.01, 0.001),
                why: sweep::blend::UngrownWhy::Stops {
                    stop: sweep::blend::GrowthEnd::Headroom {
                        support: topo::FaceKey::default(),
                    },
                    by: geom_core::Told::at_least(&0.003, geom_core::Dimension::Length),
                    grown: geom_core::Told::at_most(&0.00199, geom_core::Dimension::Length),
                    first: false,
                    margin: decided(
                        sweep::blend::BlendDecision::RadiusHeadroom.erased(),
                        -1e-4,
                        Sign::Negative,
                    ),
                },
            })),
        ),
        (
            "Ungrown/Undecided",
            E::Ungrown(Box::new(sweep::blend::Ungrown {
                meet: sweep::blend::Meet::Edge(edge),
                kind: sweep::blend::BlendKind::Fillet,
                size: 0.0021,
                at: geom_core::Point3::new(0.0, 0.01, 0.001),
                why: sweep::blend::UngrownWhy::Undecided {
                    proved: geom_core::Told::computed(&0.00199, geom_core::Dimension::Length),
                },
            })),
        ),
        (
            "Unfitted",
            E::Unfitted {
                edge,
                refusal: Box::new(geom_brep::BlendFitError::SpineLost {
                    at: [0.0, 0.01, 0.0],
                }),
            },
        ),
        (
            "UnbuiltRun",
            E::UnbuiltRun {
                edge,
                at: topo::EntityId::Edge(edge),
                why: sweep::blend::UnbuiltRun::SeamsPart,
            },
        ),
        (
            "SpineIrregular",
            E::SpineIrregular {
                margin: decided(
                    sweep::blend::BlendDecision::SpineRegularity.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
                radius: 0.5,
            },
        ),
        (
            "ChainNotG1",
            E::ChainNotG1 {
                vertex,
                margin: decided(
                    sweep::blend::BlendDecision::ChainG1.erased(),
                    1e-3,
                    Sign::Positive,
                ),
                arm: MarginDiag::value(0.5),
            },
        ),
        (
            "ConvexitySignFlip",
            E::ConvexitySignFlip {
                edge,
                margin: decided(geom_brep::WedgeRead::Sign.erased(), -1e-3, Sign::Negative),
                chain: sweep::blend::Convexity::Convex,
            },
        ),
        (
            "UnbuiltEnd(Valence)",
            E::UnbuiltEnd(UnbuiltEnd::Valence { vertex, valence: 4 }),
        ),
        (
            "UnbuiltEnd(DependentNormals)",
            E::UnbuiltEnd(UnbuiltEnd::DependentNormals {
                vertex,
                margin: None,
            }),
        ),
        (
            "UnbuiltEnd(DependentNormals, decided)",
            E::UnbuiltEnd(UnbuiltEnd::DependentNormals {
                vertex,
                margin: Some(decided(
                    sweep::blend::BlendDecision::CornerIndependence.erased(),
                    1e-12,
                    Sign::Zero,
                )),
            }),
        ),
        (
            "UnbuiltEnd(Seam)",
            E::UnbuiltEnd(UnbuiltEnd::Seam { vertex }),
        ),
        (
            "UnbuiltEnd(Indeterminate)",
            E::UnbuiltEnd(UnbuiltEnd::Indeterminate { vertex }),
        ),
        (
            "UnbuiltEnd(CurvedEndFace)",
            E::UnbuiltEnd(UnbuiltEnd::CurvedEndFace { vertex }),
        ),
        (
            "UnbuiltEnd(ObliqueEndFace)",
            E::UnbuiltEnd(UnbuiltEnd::ObliqueEndFace {
                vertex,
                margin: decided(
                    sweep::blend::BlendDecision::CapTransverse.erased(),
                    1e-3,
                    Sign::Positive,
                ),
            }),
        ),
        (
            "UnbuiltEnd(FootInsideAFace)",
            E::UnbuiltEnd(UnbuiltEnd::FootInsideAFace { vertex }),
        ),
        (
            "UnbuiltEnd(BandsApart)",
            E::UnbuiltEnd(UnbuiltEnd::BandsApart {
                vertex,
                below: 0.5,
                margin: decided(
                    sweep::blend::BlendDecision::TurnTrims.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
            }),
        ),
        (
            "UnbuiltEnd(NearlyTangent)",
            E::UnbuiltEnd(UnbuiltEnd::NearlyTangent { vertex }),
        ),
        (
            "UnbuiltEnd(SeamUnread, fillet)",
            E::UnbuiltEnd(UnbuiltEnd::SeamUnread {
                vertex,
                kind: sweep::blend::BlendKind::Fillet,
            }),
        ),
        (
            "UnbuiltEnd(SeamUnread, chamfer)",
            E::UnbuiltEnd(UnbuiltEnd::SeamUnread {
                vertex,
                kind: sweep::blend::BlendKind::Chamfer,
            }),
        ),
        (
            "UnbuiltEnd(WallsLeanApart)",
            E::UnbuiltEnd(UnbuiltEnd::WallsLeanApart {
                vertex,
                margin: decided(
                    sweep::blend::BlendDecision::TurnWallsLean.erased(),
                    1e-3,
                    Sign::Positive,
                ),
            }),
        ),
        (
            "UnbuiltEnd(FaceCloses)",
            E::UnbuiltEnd(UnbuiltEnd::FaceCloses {
                edge,
                below: 0.5,
                margin: decided(
                    sweep::blend::BlendDecision::FaceTrims.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
            }),
        ),
        (
            "UnbuiltEnd(RoundMixedCorner)",
            E::UnbuiltEnd(UnbuiltEnd::RoundMixedCorner {
                vertex,
                odd: OddEdge {
                    edge,
                    convexity: sweep::blend::Convexity::Concave,
                },
            }),
        ),
        (
            "UnbuiltEnd(FeetCross)",
            E::UnbuiltEnd(UnbuiltEnd::FeetCross {
                edge,
                margin: decided(
                    sweep::blend::BlendDecision::CutOffFeet.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
            }),
        ),
        (
            "UnbuiltEnd(RunOut)",
            E::UnbuiltEnd(UnbuiltEnd::RunOut {
                vertex,
                unrequested: edge,
                odd: None,
            }),
        ),
        (
            "UnbuiltEnd(RunOut(mixed))",
            E::UnbuiltEnd(UnbuiltEnd::RunOut {
                vertex,
                unrequested: edge,
                odd: Some(OddEdge {
                    edge,
                    convexity: sweep::blend::Convexity::Concave,
                }),
            }),
        ),
        (
            "ObliqueMixedCorner",
            E::ObliqueMixedCorner {
                vertex,
                odd: edge,
                margin: decided(
                    sweep::blend::BlendDecision::CapTransverse.erased(),
                    1e-3,
                    Sign::Positive,
                ),
            },
        ),
        (
            "SpineUnsupported",
            E::SpineUnsupported {
                meet: sweep::blend::Meet::Edge(edge),
                supports: "cone–torus",
                miss: PairMiss::Kinds,
            },
        ),
        (
            "SpineUnsupported(NotCoaxial)",
            E::SpineUnsupported {
                meet: sweep::blend::Meet::Edge(edge),
                supports: "a curved support pair off one axis",
                miss: PairMiss::NotCoaxial(decided(
                    sweep::blend::BlendDecision::SupportCoaxiality.erased(),
                    1e-3,
                    Sign::Positive,
                )),
            },
        ),
        (
            "ChamferArmUnsupported",
            E::ChamferArmUnsupported {
                meet: sweep::blend::Meet::Edge(edge),
                supports: "cylinder–sphere",
                miss: PairMiss::Kinds,
            },
        ),
        (
            "ChamferArmUnsupported(NotCoaxial)",
            E::ChamferArmUnsupported {
                meet: sweep::blend::Meet::Edge(edge),
                supports: "non-(plane–plane / coaxial surfaces of revolution)",
                miss: PairMiss::NotCoaxial(decided(
                    sweep::blend::BlendDecision::SupportCoaxiality.erased(),
                    1e-3,
                    Sign::Positive,
                )),
            },
        ),
        (
            "Escalated(radius)",
            E::Escalated {
                site: BlendSite::Link {
                    meet: sweep::blend::Meet::Edge(edge),
                    crescent: sweep::blend::Crescent::First,
                },
                decision: BlendDecision::RadiusHeadroom,
                source: escalated(sweep::blend::BlendDecision::RadiusHeadroom.erased()),
            },
        ),
        (
            "Escalated(clearance)",
            E::Escalated {
                site: BlendSite::Link {
                    meet: sweep::blend::Meet::Edge(edge),
                    crescent: sweep::blend::Crescent::First,
                },
                decision: BlendDecision::FaceClearance,
                source: escalated(sweep::blend::BlendDecision::FaceClearance.erased()),
            },
        ),
        (
            "Escalated(chain)",
            E::Escalated {
                site: BlendSite::Joint { vertex },
                decision: BlendDecision::ChainG1,
                source: escalated(sweep::blend::BlendDecision::ChainG1.erased()),
            },
        ),
        (
            "Escalated(contact-arm)",
            E::Escalated {
                site: BlendSite::Link {
                    meet: sweep::blend::Meet::Edge(edge),
                    crescent: sweep::blend::Crescent::First,
                },
                decision: BlendDecision::ContactArm,
                source: escalated(geom_brep::WedgeRead::Arm.erased()),
            },
        ),
        (
            "Escalated(contact-wedge)",
            E::Escalated {
                site: BlendSite::Link {
                    meet: sweep::blend::Meet::Edge(edge),
                    crescent: sweep::blend::Crescent::First,
                },
                decision: BlendDecision::ContactWedge,
                source: escalated(geom_brep::WedgeRead::Wedge.erased()),
            },
        ),
        (
            "Escalated(contact)",
            E::Escalated {
                site: BlendSite::Link {
                    meet: sweep::blend::Meet::Edge(edge),
                    crescent: sweep::blend::Crescent::First,
                },
                decision: BlendDecision::ContactSecondOrder,
                source: escalated(geom_brep::WedgeRead::SecondOrder.erased()),
            },
        ),
        (
            "Escalated(corner)",
            E::Escalated {
                site: BlendSite::Joint { vertex },
                decision: BlendDecision::CornerIndependence,
                source: escalated(sweep::blend::BlendDecision::CornerIndependence.erased()),
            },
        ),
        (
            "Escalated(ring)",
            E::Escalated {
                site: BlendSite::Chain,
                decision: BlendDecision::RingClearance,
                source: escalated(sweep::blend::BlendDecision::RingClearance.erased()),
            },
        ),
        (
            "Repeated",
            E::Repeated {
                meet: sweep::blend::Meet::Edge(edge),
            },
        ),
        (
            "CapTurnUnread",
            E::CapTurnUnread {
                contact: topo::Contact::new(
                    &topo::Body::<f64>::new(),
                    topo::Cell::Edge(edge),
                    topo::Cell::Face(topo::FaceKey::default()),
                )
                .expect("two cells of an empty body bound nothing"),
                unread: loop_turn(),
            },
        ),
        (
            "ContactUnbuilt",
            E::ContactUnbuilt {
                contact: topo::Contact::new(
                    &topo::Body::<f64>::new(),
                    topo::Cell::Edge(edge),
                    topo::Cell::Face(topo::FaceKey::default()),
                )
                .expect("two cells of an empty body bound nothing"),
                why: sweep::blend::ContactUnbuilt::Transverse,
            },
        ),
        (
            "Size",
            E::Size {
                refusal: sweep::blend::BlendSizeRefusal::Size(
                    geom_core::Size::given(0.0).expect_err("zero is no size"),
                ),
            },
        ),
        (
            "Size(band)",
            E::Size {
                refusal: sweep::blend::BlendSizeRefusal::Band(decided(
                    sweep::blend::BlendDecision::Size.erased(),
                    1e-12,
                    Sign::Zero,
                )),
            },
        ),
        (
            "ComputedSize",
            E::ComputedSize {
                at: EntityId::Edge(edge),
                size: sweep::blend::arms::ArmSize::Spine,
                refusal: geom_core::Size::new(f64::INFINITY).unwrap_err(),
            },
        ),
        (
            "UnsupportedChain",
            E::UnsupportedChain {
                edge,
                // One detail, as the feature tree draws it; every detail
                // the blend module raises is rendered by
                // `every_blend_detail_renders_within_the_budget`.
                detail: "a curved support does not carry exactly its own rim arc, as the band \
                         replacement needs",
            },
        ),
        (
            "UnsupportedGeometry",
            E::UnsupportedGeometry {
                at: EntityId::Face(face),
                detail: "a split edge's stored window is not under one period, so the split \
                         parameter would alias by a turn",
            },
        ),
        (
            "BodyNotIntact/Unresolved",
            E::BodyNotIntact {
                at: EntityId::HalfEdge(HalfEdgeKey::default()),
                breach: Breach::Unresolved,
                detail: "a twin half-edge the plan followed",
            },
        ),
        (
            "BodyNotIntact/Unwalked",
            E::BodyNotIntact {
                at: EntityId::Loop(LoopKey::default()),
                breach: Breach::Unwalked,
                detail: "a cycle of a face a chord spans does not walk",
            },
        ),
        (
            "BodyNotIntact/Disagrees",
            E::BodyNotIntact {
                at: EntityId::Vertex(vertex),
                breach: Breach::Disagrees,
                detail: "an end face's cycle around the old vertex is not flanked by the two feet \
                         just split",
            },
        ),
        (
            "BodyNotIntact/Scaffolding",
            E::BodyNotIntact {
                at: EntityId::Edge(edge),
                breach: Breach::Scaffolding,
                detail: "a rim edge carries no certified carrier",
            },
        ),
        (
            "SurgeryInvariant",
            E::SurgeryInvariant {
                at: EntityId::Face(face),
                detail: "a trimline that the carve's own split placed",
            },
        ),
        (
            "RingClearance",
            E::RingClearance {
                face,
                chain: sweep::blend::Convexity::Convex,
                margin: decided(
                    sweep::blend::BlendDecision::RingClearance.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
                bounded: false,
            },
        ),
        (
            "WhollyInside",
            E::WhollyInside {
                at: topo::EntityId::Face(face),
                chain: sweep::blend::Convexity::Convex,
                margin: decided(
                    sweep::blend::BlendDecision::FaceClearance.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
            },
        ),
        (
            "NotFinished",
            E::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::JoinableVertexAtRest { vertex },
                ]),
            },
        ),
        (
            "Carry",
            E::Carry {
                refusal: topo::CarryRefusal::Stale { record: 0 },
            },
        ),
        (
            "Join",
            E::Join {
                refusal: join_refusal(),
            },
        ),
        (
            "Op",
            E::Op {
                site: "strut mev",
                source: Box::new(euler()),
            },
        ),
    ]
    .into_iter()
    .map(|(n, e)| {
        row(
            &format!("Blend/{n}"),
            NodeErrorKind::Blend {
                verb: BlendKind::Fillet,
                error: e,
                site: Box::default(),
            },
        )
    })
    .collect()
}

fn profile() -> Vec<(String, NodeErrorKind)> {
    use payloads::*;
    use profile::{ContactKind, EscalationSite, ProfileError as E, SegmentRef};
    let (a, b) = (
        SegmentRef {
            loop_index: 0,
            segment_index: 1,
        },
        SegmentRef {
            loop_index: 0,
            segment_index: 3,
        },
    );
    [
        ("Band", E::Band(band_error())),
        ("PlaneNotFinite", E::PlaneNotFinite),
        ("EmptyLoop", E::EmptyLoop { loop_index: 0 }),
        ("DegenerateSegment", E::DegenerateSegment(a)),
        (
            "ArcBelowSceneResolution",
            E::ArcBelowSceneResolution {
                at: a,
                check: profile::ArcCheck::Landing,
                margin: geom_core::MarginDiag::value(3.0e-10),
                headroom: geom_core::MarginDiag::value(1.0e-9),
            },
        ),
        (
            "InconsistentArc",
            E::InconsistentArc {
                at: a,
                check: profile::ArcCheck::OnCarrier,
            },
        ),
        ("NearFullArc", E::NearFullArc(a)),
        (
            "ArcPastRoundingReach",
            E::ArcPastRoundingReach {
                at: a,
                past: geom_brep::session_box::PastReach {
                    what: geom_brep::session_box::Kept::Radius,
                    margin: geom_core::MarginDiag::value(-1.0e5),
                    bound: 7.31e5,
                    admitted_from: Some(1.14e-9),
                },
            },
        ),
        (
            "InconsistentEllipse",
            E::InconsistentEllipse {
                at: a,
                check: profile::EllipseCheck::OnCarrier,
            },
        ),
        (
            "EllipseBelowSceneResolution",
            E::EllipseBelowSceneResolution {
                at: a,
                check: profile::EllipseCheck::Landing,
                margin: geom_core::MarginDiag::value(3.0e-10),
                headroom: geom_core::MarginDiag::value(-1.0e9),
            },
        ),
        (
            "MeetingUndecided",
            E::MeetingUndecided {
                first: a,
                second: b,
                smooth: true,
                source: named(geom_brep::EdgePairPose::CoplanarSubSide.erased()),
            },
        ),
        (
            "MeetingUnread",
            E::MeetingUnread {
                first: a,
                second: b,
                why: profile::PairUnread::Kind,
            },
        ),
        (
            "EllipseContainmentUnbuilt",
            E::EllipseContainmentUnbuilt {
                loop_index: 1,
                against_loop: 0,
            },
        ),
        (
            "NonSimple",
            E::NonSimple {
                first: a,
                second: b,
                kind: ContactKind::Crossing,
            },
        ),
        (
            "TangentialContact",
            E::TangentialContact {
                first: a,
                second: b,
            },
        ),
        (
            "TangentJointOnFullTurn",
            E::TangentJointOnFullTurn { loop_index: 0 },
        ),
        (
            "TangentJointOutOfRange",
            E::TangentJointOutOfRange {
                loop_index: 0,
                joint: 9,
                count: 4,
            },
        ),
        (
            "TangencyContradicted",
            E::TangencyContradicted {
                first: a,
                second: b,
                joint: 2,
            },
        ),
        ("SliverLoop", E::SliverLoop { loop_index: 1 }),
        (
            "NestingContradicted",
            E::NestingContradicted { loop_index: 2 },
        ),
        (
            "RayCastingExhausted",
            E::RayCastingExhausted {
                loop_index: 1,
                against_loop: 0,
            },
        ),
        (
            "Escalated(segment)",
            E::Escalated {
                site: EscalationSite::Segment(a),
                gate: profile::Gate::VertexSeparation,
                source: named(profile::Gate::VertexSeparation.erased()),
            },
        ),
        (
            "Escalated(pair)",
            E::Escalated {
                site: EscalationSite::SegmentPair(a, b),
                gate: profile::Gate::CollinearOverlap,
                source: named(profile::Gate::CollinearOverlap.erased()),
            },
        ),
        ("Structure", E::Structure(structure_refusal())),
    ]
    .into_iter()
    .map(|(n, e)| row(&format!("Profile/{n}"), NodeErrorKind::Profile(e)))
    .collect()
}

fn structure_refusal() -> profile::StructureRefusal {
    use profile::structure::{Decision, DecisionValue, StructureRefusalKind};
    profile::StructureRefusal {
        decision: Decision::SegmentShape {
            loop_: 0,
            segment: 2,
        },
        kind: StructureRefusalKind::Flipped {
            recorded: DecisionValue::Index(1),
            found: DecisionValue::Index(2),
        },
    }
}

fn structure_refusal_indeterminate() -> profile::StructureRefusal {
    use profile::structure::{Decision, StructureRefusalKind};
    profile::StructureRefusal {
        decision: Decision::Containment {
            loop_: 1,
            against: 0,
        },
        kind: StructureRefusalKind::Indeterminate {
            gate: profile::Gate::LoopOrientation,
            source: payloads::named(profile::Gate::LoopOrientation.erased()),
        },
    }
}

/// `ProfileReplay` looks through `ReplayError` (a step and a kind) to
/// the path refusal it carries; every `PathError` arm is a sketch edit
/// the person made.
fn profile_replay() -> Vec<(String, NodeErrorKind)> {
    fn l(x: f64) -> geom_core::Told {
        geom_core::Told::computed(&x, geom_core::Dimension::Length)
    }
    fn gl(x: f64) -> geom_core::Told {
        geom_core::Told::given(&x, geom_core::Dimension::Length)
    }
    fn a(x: f64) -> geom_core::Told {
        geom_core::Told::computed(&x, geom_core::Dimension::Angle)
    }
    fn ga(x: f64) -> geom_core::Told {
        geom_core::Told::given(&x, geom_core::Dimension::Angle)
    }
    fn r(x: f64) -> geom_core::Told {
        geom_core::Told::computed(&x, geom_core::Dimension::Dimensionless)
    }
    fn gr(x: f64) -> geom_core::Told {
        geom_core::Told::given(&x, geom_core::Dimension::Dimensionless)
    }
    fn radius_lever(boundary: f64, exact_fit_edge: f64) -> geom_core::Told {
        geom_core::Told::at_most_within(&boundary, &exact_fit_edge, geom_core::Dimension::Length)
    }
    use geom_core::Point2;
    use payloads::*;
    use profile::path::{LeveredTurn, PathError as P, PathNoCornerReason, TurnLever};
    use profile::{
        CornerReason, CornerRefusal, FilletLegCarrier, LegFit, NoCornerReason, OverrunLegs,
    };
    use profile::{CornerWindow, FilletLeg, ReplayError, ReplayErrorKind, TipState};
    let path: Vec<(&'static str, P<f64>)> = vec![
        (
            "JunctionTurnWithinTolerance",
            P::JunctionTurnWithinTolerance {
                turn: LeveredTurn {
                    sin_turn: r(0.9),
                    align: r(0.44),
                    lever: l(3e-10),
                    lever_of: TurnLever::ShorterLeg,
                },
            },
        ),
        (
            "JunctionCusp",
            P::JunctionCusp {
                bound: None,
                margin: l(1e-12),
                arm: l(0.5),
            },
        ),
        (
            "JunctionCusp(tangent)",
            P::JunctionCusp {
                margin: l(1e-12),
                arm: l(1.0),
                bound: Some(profile::DirectionBoundBy::Tangent),
            },
        ),
        (
            "JunctionCusp(cusp)",
            P::JunctionCusp {
                margin: l(1e-12),
                arm: l(1.0),
                bound: Some(profile::DirectionBoundBy::Cusp),
            },
        ),
        (
            "JunctionCusp(written)",
            P::JunctionCusp {
                margin: l(1e-12),
                arm: l(1.0),
                bound: Some(profile::DirectionBoundBy::Author),
            },
        ),
        (
            "CuspDoublesBackOverLeg",
            P::CuspDoublesBackOverLeg {
                at: Point2::new(2.0, 0.0),
            },
        ),
        (
            "SeamTurnWithinTolerance",
            P::SeamTurnWithinTolerance {
                turn: LeveredTurn {
                    sin_turn: r(-0.9),
                    align: r(0.44),
                    lever: l(3e-10),
                    lever_of: TurnLever::ShorterLeg,
                },
            },
        ),
        (
            "SeamArrivalOffDirection",
            P::SeamArrivalOffDirection {
                margin: l(1e-3),
                arm: l(0.5),
            },
        ),
        (
            "SeamArrivalLeverTooShort",
            P::SeamArrivalLeverTooShort { arm: l(1e-12) },
        ),
        (
            "DepartureOffDirection",
            P::DepartureOffDirection {
                margin: l(0.1),
                arm: l(1.0),
                by: profile::DirectionBoundBy::Tangent,
            },
        ),
        (
            "DepartureOffDirection(cusp)",
            P::DepartureOffDirection {
                margin: l(0.1),
                arm: l(1.0),
                by: profile::DirectionBoundBy::Cusp,
            },
        ),
        (
            "DepartureOffDirection(written)",
            P::DepartureOffDirection {
                margin: l(0.1),
                arm: l(1.0),
                by: profile::DirectionBoundBy::Author,
            },
        ),
        (
            "ContinuationTargetOffRay",
            P::ContinuationTargetOffRay {
                across: l(1e-3),
                along: l(0.5),
                target: profile::StraightTarget::Point,
            },
        ),
        (
            "ContinuationTargetOffRay(start)",
            P::ContinuationTargetOffRay {
                across: l(1e-3),
                along: l(0.5),
                target: profile::StraightTarget::Start,
            },
        ),
        (
            "NoCornerForFillet",
            P::NoCornerForFillet {
                reason: PathNoCornerReason::CarriersTangent,
                radius: gl(0.1),
            },
        ),
        (
            "NoCornerOfPair",
            P::NoCornerOfPair {
                radius: gl(0.1),
                corners: Vec::new(),
                radius_lever_of: None,
                asked: None,
            },
        ),
        (
            "FilletArcFlattenedInStorage",
            P::FilletArcFlattenedInStorage {
                turn: a(1e-9),
                radius: gl(0.1),
                arc_length: l(1e-10),
                gate: profile::Gate::VertexSeparation,
                margin: l(1e-12),
            },
        ),
        (
            "FilletCarrierBelowSceneResolution",
            P::FilletCarrierBelowSceneResolution {
                turn: a(0.5),
                radius: gl(1e-9),
                scale: l(10.0),
                gate: profile::Gate::PathJunctionTurn,
                margin: l(1e-12),
            },
        ),
        (
            "ArcLegOnOpenFillet",
            P::ArcLegOnOpenFillet {
                site: "\"fillet corner onto arc\" (`fillet_arc`) makes the arc the arrival side",
            },
        ),
        ("ArcLegOnBoundArrival", P::ArcLegOnBoundArrival),
        ("SeamRetrimsArcFirstSide", P::SeamRetrimsArcFirstSide),
        (
            "NonpositiveLeg",
            P::NonpositiveLeg {
                length: gl(-0.1),
                target: None,
            },
        ),
        (
            "NonpositiveLeg(point)",
            P::NonpositiveLeg {
                length: l(-0.1),
                target: Some(profile::StraightTarget::Point),
            },
        ),
        (
            "NonpositiveLeg(start)",
            P::NonpositiveLeg {
                length: l(-0.1),
                target: Some(profile::StraightTarget::Start),
            },
        ),
        (
            "CoordinateAtDeparture",
            P::CoordinateAtDeparture {
                axis: profile::CoordinateAxis::X,
                at: gl(-0.1),
            },
        ),
        (
            "CoordinateUnreached(behind)",
            P::CoordinateUnreached {
                axis: profile::CoordinateAxis::Y,
                at: gl(-0.1),
                missed: profile::CoordinateMissed::Behind,
            },
        ),
        (
            "CoordinateUnreached(past the box)",
            P::CoordinateUnreached {
                axis: profile::CoordinateAxis::Y,
                at: gl(-0.1),
                missed: profile::CoordinateMissed::PastTheBox,
            },
        ),
        (
            "CoordinateUnreached(outside the box)",
            P::CoordinateUnreached {
                axis: profile::CoordinateAxis::Y,
                at: gl(5000.0),
                missed: profile::CoordinateMissed::OutsideTheBox,
            },
        ),
        (
            "NonpositiveFilletRadius",
            P::NonpositiveFilletRadius { radius: gl(-0.1) },
        ),
        (
            "NonpositiveCircleRadius",
            P::NonpositiveCircleRadius { radius: gl(-0.1) },
        ),
        (
            "NonpositiveEllipseSemiAxis",
            P::NonpositiveEllipseSemiAxis {
                axis: "along",
                length: gl(-1.0),
            },
        ),
        (
            "NonpositiveRectangleSide",
            P::NonpositiveRectangleSide {
                side: "width",
                length: gl(-0.1),
            },
        ),
        ("DegenerateArcSpec", P::DegenerateArcSpec { value: gr(0.0) }),
        (
            "ArcSweepNotShortOfFullTurn",
            P::ArcSweepNotShortOfFullTurn { angle: ga(7.0) },
        ),
        ("CircleSplitCount", P::CircleSplitCount { n: 1 }),
        (
            "PolygonTooFewVertices",
            P::PolygonTooFewVertices { given: 2 },
        ),
        (
            "ZeroDirection",
            P::ZeroDirection {
                dx: gr(0.0),
                dy: gr(0.0),
            },
        ),
        (
            "NonFiniteDirection",
            P::NonFiniteDirection {
                dx: gr(f64::INFINITY),
                dy: gr(0.0),
            },
        ),
        (
            "UnderflowedDirection",
            P::UnderflowedDirection {
                dx: gr(1e-300),
                dy: gr(0.0),
            },
        ),
        ("ArcViaCollinear", P::ArcViaCollinear { offset: l(1e-12) }),
        (
            "DegenerateArcChord",
            P::DegenerateArcChord { chord: l(1e-12) },
        ),
        (
            "ArcCenterNotEquidistant",
            P::ArcCenterNotEquidistant {
                tip_radius: l(0.5),
                end_radius: l(0.6),
            },
        ),
        (
            "DegenerateArcCenter",
            P::DegenerateArcCenter { radius: gl(1e-12) },
        ),
        (
            "NonpositiveStretchFactor",
            P::NonpositiveStretchFactor { factor: gr(-2.0) },
        ),
        (
            "DegenerateStretch",
            P::DegenerateStretch {
                factor: gr(1e12),
                side: "across",
                semi_axis: l(1e-12),
            },
        ),
        (
            "StretchEndOffEllipse",
            P::StretchEndOffEllipse {
                tip_radius: l(0.5),
                end_radius: l(0.6),
                off: l(0.15),
            },
        ),
        (
            "DegenerateEllipseChord",
            P::DegenerateEllipseChord { chord: l(1e-12) },
        ),
        ("ClosesWithNothingDrawn", P::ClosesWithNothingDrawn),
        (
            "ArcMissesAuthoredPoint",
            P::ArcMissesAuthoredPoint {
                piece: profile::Piece {
                    step: 1,
                    role: profile::PieceRole::Leg,
                },
                verb: profile::Verb::ArcTo,
                read: profile::ArcRead::Landing,
                point: Point2::new(-2.7, 2.7e-4),
                miss: l(3.4e-8),
                scale: l(1.36e4),
                turn: a(6.2),
                authored: None,
            },
        ),
        (
            "ArcMissBelowSceneResolution",
            P::ArcMissBelowSceneResolution {
                piece: profile::Piece {
                    step: 1,
                    role: profile::PieceRole::Leg,
                },
                verb: profile::Verb::ArcTo,
                read: profile::ArcRead::ThroughPoint,
                point: Point2::new(0.0, 2.74e8),
                miss: l(3.0e-8),
                scale: l(2.74e8),
                turn: a(6.2),
                authored: None,
            },
        ),
        (
            "Escalated",
            P::Escalated {
                site: profile::EscalatedAt::Door,
                gate: profile::Gate::RaySide,
                source: named(profile::Gate::RaySide.erased()),
            },
        ),
        (
            "NoCornerForFillet(disjoint)",
            P::NoCornerForFillet {
                reason: PathNoCornerReason::CarriersDoNotMeet,
                radius: gl(0.1),
            },
        ),
        (
            "NoCornerForFillet(turn, leg)",
            P::NoCornerForFillet {
                reason: PathNoCornerReason::TurnWithinTolerance {
                    turn: LeveredTurn {
                        sin_turn: r(0.01),
                        align: r(-0.99995),
                        lever: l(5e-8),
                        lever_of: TurnLever::ShorterLeg,
                    },
                    corner: Some(Point2::new(0.25, -0.5)),
                },
                radius: gl(0.05),
            },
        ),
        (
            "NoCornerForFillet(turn, anchors)",
            P::NoCornerForFillet {
                reason: PathNoCornerReason::TurnWithinTolerance {
                    turn: LeveredTurn {
                        sin_turn: r(0.9),
                        align: r(0.44),
                        lever: l(6e-10),
                        lever_of: TurnLever::AnchorSeparation,
                    },
                    corner: None,
                },
                radius: gl(0.05),
            },
        ),
        (
            "NoCornerOfPair(swallows)",
            P::NoCornerOfPair {
                radius: gl(0.3),
                corners: vec![CornerRefusal {
                    at: Point2::new(0.25, -0.5),
                    reason: CornerReason::EnclosesLegCarrier {
                        side: Some(FilletLeg::Incoming),
                        carrier_radius: l(0.2),
                        offset_radius: l(-0.1),
                        largest_tangent_radius: Some(geom_core::Told::at_most(
                            &0.15,
                            geom_core::Dimension::Length,
                        )),
                    },
                }],
                radius_lever_of: None,
                asked: None,
            },
        ),
        (
            "NoCornerOfPair(two)",
            P::NoCornerOfPair {
                radius: gl(0.3),
                corners: vec![
                    CornerRefusal {
                        at: Point2::new(0.25, -0.5),
                        reason: CornerReason::AnchorOutsideTrimmedExtent {
                            legs: [
                                LegFit::new(FilletLegCarrier::Line, 0.4, 1.0, 5e-10),
                                LegFit::new(FilletLegCarrier::Line, 0.4, 0.3, 5e-10),
                            ],
                            overrun: OverrunLegs::One(FilletLeg::Outgoing),
                            radius_at_anchor: Some(radius_lever(0.225, 0.225 - 3.75e-10)),
                        },
                    },
                    CornerRefusal {
                        at: Point2::new(1.25, 0.5),
                        reason: CornerReason::NoTangentCircle(
                            NoCornerReason::OffsetCarriersDisjoint,
                        ),
                    },
                ],
                radius_lever_of: Some(0),
                asked: None,
            },
        ),
        (
            "NoCornerOfPair(two swallows, bounded)",
            P::NoCornerOfPair {
                radius: gl(0.312_345_678),
                corners: vec![
                    CornerRefusal {
                        at: Point2::new(-1.234_567, 0.987_654),
                        reason: CornerReason::EnclosesLegCarrier {
                            side: Some(FilletLeg::Incoming),
                            carrier_radius: l(0.123_456_789),
                            offset_radius: l(-0.176_543_21),
                            largest_tangent_radius: Some(geom_core::Told::at_most(
                                &0.151_234_567,
                                geom_core::Dimension::Length,
                            )),
                        },
                    },
                    CornerRefusal {
                        at: Point2::new(1.234_567, -0.987_654),
                        reason: CornerReason::EnclosesLegCarrier {
                            side: None,
                            carrier_radius: l(0.123_456_789),
                            offset_radius: l(-0.176_543_21),
                            largest_tangent_radius: Some(geom_core::Told::at_most(
                                &0.141_234_567,
                                geom_core::Dimension::Length,
                            )),
                        },
                    },
                ],
                radius_lever_of: None,
                asked: None,
            },
        ),
        (
            "NoCornerOfPair(two swallows, unbounded)",
            P::NoCornerOfPair {
                radius: gl(0.312_345_678),
                corners: vec![
                    CornerRefusal {
                        at: Point2::new(-1.234_567, 0.987_654),
                        reason: CornerReason::EnclosesLegCarrier {
                            side: Some(FilletLeg::Outgoing),
                            carrier_radius: l(0.123_456_789),
                            offset_radius: l(-0.176_543_21),
                            largest_tangent_radius: None,
                        },
                    },
                    CornerRefusal {
                        at: Point2::new(1.234_567, -0.987_654),
                        reason: CornerReason::EnclosesLegCarrier {
                            side: Some(FilletLeg::Incoming),
                            carrier_radius: l(0.123_456_789),
                            offset_radius: l(-0.176_543_21),
                            largest_tangent_radius: None,
                        },
                    },
                ],
                radius_lever_of: None,
                asked: None,
            },
        ),
        (
            "NoCornerOfPair(swallow and anchor)",
            P::NoCornerOfPair {
                radius: gl(0.312_345_678),
                corners: vec![
                    CornerRefusal {
                        at: Point2::new(1.234_567, -0.987_654),
                        reason: CornerReason::EnclosesLegCarrier {
                            side: None,
                            carrier_radius: l(0.123_456_789),
                            offset_radius: l(-0.176_543_21),
                            largest_tangent_radius: Some(geom_core::Told::at_most(
                                &0.151_234_567,
                                geom_core::Dimension::Length,
                            )),
                        },
                    },
                    CornerRefusal {
                        at: Point2::new(-1.234_567, 0.987_654),
                        reason: CornerReason::AnchorOutsideTrimmedExtent {
                            legs: [
                                LegFit::new(FilletLegCarrier::Line, 0.412_345_678, 1.0, 5e-10),
                                LegFit::new(
                                    FilletLegCarrier::Line,
                                    0.412_345_678,
                                    0.301_234_567,
                                    5e-10,
                                ),
                            ],
                            overrun: OverrunLegs::One(FilletLeg::Outgoing),
                            radius_at_anchor: Some(radius_lever(0.225, 0.225 - 3.75e-10)),
                        },
                    },
                ],
                radius_lever_of: Some(1),
                asked: None,
            },
        ),
        (
            "NoCornerOfPair(behind the incoming ray)",
            P::NoCornerOfPair {
                radius: gl(0.312_345_678),
                corners: vec![CornerRefusal {
                    at: Point2::new(-1.234_567, 0.987_654),
                    reason: CornerReason::OutsideAnchors(CornerWindow::BehindIncomingRay),
                }],
                radius_lever_of: None,
                asked: None,
            },
        ),
        (
            "NoCornerOfPair(the incoming side's own point)",
            P::NoCornerOfPair {
                radius: gl(0.312_345_678),
                corners: vec![CornerRefusal {
                    at: Point2::new(-1.234_567, 0.987_654),
                    reason: CornerReason::PointOffTrimmedRun,
                }],
                radius_lever_of: None,
                asked: None,
            },
        ),
        (
            "NoCornerOfPair(both windows)",
            P::NoCornerOfPair {
                radius: gl(0.312_345_678),
                corners: vec![
                    CornerRefusal {
                        at: Point2::new(1.234_567, -0.987_654),
                        reason: CornerReason::OutsideAnchors(CornerWindow::BehindArrivalAnchor),
                    },
                    CornerRefusal {
                        at: Point2::new(-1.234_567, 0.987_654),
                        reason: CornerReason::OutsideAnchors(CornerWindow::BehindIncomingRay),
                    },
                ],
                radius_lever_of: None,
                asked: None,
            },
        ),
        ("Band", P::Band(band_error())),
        ("Structure", P::Structure(structure_refusal())),
        (
            "UnderdeterminedLeg",
            P::UnderdeterminedLeg {
                site: "line_at_angle",
            },
        ),
        (
            "OverdeterminedJunction",
            P::OverdeterminedJunction { site: "leg 2" },
        ),
        (
            "ScheduleDisagrees",
            P::ScheduleDisagrees {
                site: "an emission in another role or order than it settles at this step",
                walk: None,
            },
        ),
        // The stored-form refusal as the close raises it about the
        // fillet's step: the longest inner sentence a deferral carries.
        (
            "Deferred",
            P::Deferred {
                step: 2,
                raised_at: 11,
                deferral: profile::Deferral::FilletStoredForm,
                refusal: Box::new(P::FilletCarrierBelowSceneResolution {
                    turn: a(0.5),
                    radius: gl(1e-9),
                    scale: l(10.0),
                    gate: profile::Gate::PathJunctionTurn,
                    margin: l(1e-12),
                }),
            },
        ),
    ];
    use profile::{EscalatedAt, Gate};
    let routed = [
        (EscalatedAt::Door, Gate::FilletCornerTurn),
        (EscalatedAt::Door, Gate::FilletCornerArm),
        (EscalatedAt::Door, Gate::FilletLegReach),
        (EscalatedAt::Door, Gate::FilletLegFit),
        (EscalatedAt::Door, Gate::FilletEnclosingCarrier),
        (EscalatedAt::Door, Gate::PathContinuationTargetOffset),
        (EscalatedAt::Door, Gate::PathSeamArrivalTurn),
        (EscalatedAt::Door, Gate::PathLegLength),
        (EscalatedAt::Door, Gate::PathCoordinateAhead),
        (EscalatedAt::Door, Gate::PathCoordinateGap),
        (EscalatedAt::Door, Gate::PathCoordinatePastTheBox),
        (EscalatedAt::Door, Gate::PathCornerTurn),
        (EscalatedAt::StoredForm, Gate::VertexSeparation),
        (EscalatedAt::Door, Gate::PathJunctionTurn),
        (EscalatedAt::Seam, Gate::PathJunctionTurn),
        (
            EscalatedAt::ClosingTarget,
            Gate::PathContinuationTargetOffset,
        ),
    ];
    let path: Vec<(String, P<f64>)> = path
        .into_iter()
        .map(|(n, p)| (n.to_owned(), p))
        .chain(routed.into_iter().map(|(site, gate)| {
            (
                format!("Escalated({site:?}, {})", gate.erased()),
                P::Escalated {
                    site,
                    gate,
                    source: geom_core::Indeterminate {
                        predicate: gate.erased(),
                        ..diag()
                    },
                },
            )
        }))
        .collect();
    // The state that takes the most verbs, so its recourse is the
    // longest list a lattice refusal draws.
    let transition = ReplayError::new(
        2,
        ReplayErrorKind::Transition {
            state: TipState::DirectedPoint,
            verb: Some(profile::Verb::CloseTo),
        },
    );
    // An arc spec that a leg's end does not take, by the verb with the
    // most forms there.
    let spec = ReplayError::new(
        2,
        ReplayErrorKind::Transition {
            state: TipState::DirectedPoint,
            verb: Some(profile::Verb::ArcTo),
        },
    );
    path.into_iter()
        .map(|(n, p)| {
            (
                format!("ProfileReplay/Path/{n}"),
                ReplayError::new(2, ReplayErrorKind::Path(p)),
            )
        })
        .chain([
            ("ProfileReplay/Transition".to_owned(), transition),
            ("ProfileReplay/Transition(spec)".to_owned(), spec),
        ])
        .map(|(n, error)| {
            (
                n,
                NodeErrorKind::ProfileReplay {
                    loop_: 0,
                    member: Box::default(),
                    error,
                },
            )
        })
        .chain([
            row(
                "ProfileLaneReplay/Flipped",
                NodeErrorKind::ProfileLaneReplay {
                    loop_: 0,
                    member: Box::default(),
                    step: 2,
                    structure: Some(structure_refusal()),
                },
            ),
            row(
                "ProfileLaneReplay/Indeterminate",
                NodeErrorKind::ProfileLaneReplay {
                    loop_: 0,
                    member: Box::default(),
                    step: 2,
                    structure: Some(structure_refusal_indeterminate()),
                },
            ),
        ])
        .collect()
}

/// A face with no cover: the Euler `mvfs` seed's one face, on the
/// all-poison NURBS placeholder.
fn uncovered_face() -> topo::FaceUncovered {
    use topo::construction::Construct;
    let mut body = topo::Body::<f64>::new();
    let made = body
        .mvfs(
            geom_core::Point3::new(0.0, 0.0, 0.0),
            geom_brep::FaceSense::ALONG,
        )
        .expect("the seed vertex-face-shell");
    let band = geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band");
    topo::face_cover(&body, made.face, band).expect_err("the placeholder has no cover")
}

/// A loop a profile holds of its own face, refusing each way it has, and a
/// joint of it each way that one has.
fn face_loop() -> Vec<(String, NodeErrorKind)> {
    use editor_core::{
        CapEnd, EntityKind, FaceLoopFault as F, FaceLoopKind, FaceLoopRefusal, RoleSeg, StableName,
    };
    use topo::LoopJointRefusal as J;
    let rim = |step| {
        let piece = editor_core::ProfileEdgeRef::Piece {
            step: editor_core::StepId::new(0, step),
            role: profile::PieceRole::Leg,
            member: Vec::new(),
        };
        StableName {
            kind: EntityKind::Edge,
            node: RecipeNodeId::new(0, 1),
            path: vec![RoleSeg::RimEdge(CapEnd::End, piece.into())],
        }
    };
    let joint = |why| F::Joint {
        read: editor_core::VarId::new(0, 3),
        between: [rim(1).into(), rim(2).into()],
        why: Box::new(why),
    };
    let (vertex, edge) = (topo::VertexKey::default(), topo::EdgeKey::default());
    let faults = vec![
        ("NotOnAFace", F::NotOnAFace),
        ("OtherBody", F::OtherBody),
        ("Unevaluated", F::Unevaluated),
        ("OnTheOutline", F::OnTheOutline),
        ("NotOnTheFace", F::NotOnTheFace),
        ("SeveralLoops", F::SeveralLoops { loops: 2 }),
        ("PartlyOff", F::PartlyOff),
        ("Unfollowed", F::Unfollowed),
        (
            "Curve",
            F::Curve {
                kind: geom::CurveKind::Nurbs,
            },
        ),
        ("Unread", F::Unread(topo::ReadbackError::NoCarrier)),
        (
            "Joint/Valence",
            joint(J::Valence {
                vertex,
                arriving: edge,
                leaving: edge,
                valence: 4,
            }),
        ),
        (
            "Joint/PassedTwice",
            joint(J::PassedTwice {
                r#loop: topo::LoopKey::default(),
                vertex,
                edge,
            }),
        ),
        (
            "Joint/Undecided",
            joint(J::Undecided {
                vertex,
                arriving: edge,
                leaving: edge,
                between: edge,
                class: geom_brep::WedgeClass::Lamina,
            }),
        ),
        (
            "Joint/Unread",
            joint(J::Unread {
                vertex,
                arriving: edge,
                leaving: edge,
                between: edge,
            }),
        ),
        (
            "Winding",
            F::Winding(payloads::named(topo::TraceRead::CrossingSense.erased())),
        ),
        ("AllCusps", F::AllCusps),
        ("AnotherWalk", F::AnotherWalk),
    ];
    faults
        .into_iter()
        .map(|(name, fault)| {
            row(
                &format!("FaceLoop/{name}"),
                NodeErrorKind::FaceLoop(FaceLoopRefusal {
                    loop_: 1,
                    of: FaceLoopKind::Hole,
                    fault,
                }),
            )
        })
        .collect()
}

/// A profile step reading a trace, refusing each way it can.
fn trace() -> Vec<(String, NodeErrorKind)> {
    use editor_core::{TraceCrossing, TracePassage, TraceRefusal, TraceStepFault as F};
    use topo::boolean::trace::TraceFault;
    let diag = || payloads::named(topo::TraceRead::CrossingSense.erased());
    let faults = vec![
        ("Undrawn", F::Undrawn),
        ("Unevaluated", F::Unevaluated),
        ("NoSuchFace", F::NoSuchFace { traced: 1 }),
        ("NoPen", F::NoPen),
        ("NoHeading", F::NoHeading),
        ("NotARun", F::NotARun),
        ("OffTrace", F::OffTrace),
        ("NoTrace", F::NoTrace),
        (
            "NoSuchCrossing",
            F::NoSuchCrossing {
                crossing: TraceCrossing {
                    passage: TracePassage::Leave,
                    nth: 2,
                },
                found: 1,
            },
        ),
        ("NoTangent", F::NoTangent),
        (
            "Carrier/Unsupported",
            F::Carrier(TraceFault::Unsupported {
                carrier: geom::SurfaceKind::Nurbs,
            }),
        ),
        (
            "Carrier/Unbounded",
            F::Carrier(TraceFault::Unbounded {
                carrier: geom::SurfaceKind::Sphere,
                what: geom::cover::Unknown::NonFinite,
            }),
        ),
        ("Carrier/Grazing", F::Carrier(TraceFault::Grazing)),
        ("Carrier/Apex", F::Carrier(TraceFault::Apex)),
        ("Carrier/OnCarrier", F::Carrier(TraceFault::OnCarrier)),
        (
            "Carrier/Escalated",
            F::Carrier(TraceFault::Escalated(diag())),
        ),
        (
            "Carrier/Unsettled",
            F::Carrier(TraceFault::Unsettled(geom_brep::roots::Unsettled::Meter {
                row: geom_core::test_support::StandIn::Reading.erased(),
            })),
        ),
        (
            "Carrier/Frame",
            F::Carrier(TraceFault::Frame(geom_core::OrthonormalizeError {
                axis: geom_core::OrthoAxis::V,
                error: geom_core::UnitVec3Error::Degenerate,
            })),
        ),
        (
            "Carrier/Frame/axis",
            F::Carrier(TraceFault::Frame(geom_core::OrthonormalizeError {
                axis: geom_core::OrthoAxis::U,
                error: geom_core::UnitVec3Error::Degenerate,
            })),
        ),
        (
            "Carrier/Frame/underflowed",
            F::Carrier(TraceFault::Frame(geom_core::OrthonormalizeError {
                axis: geom_core::OrthoAxis::V,
                error: geom_core::UnitVec3Error::UnderflowedLength,
            })),
        ),
        (
            "Carrier/Frame/non-finite",
            F::Carrier(TraceFault::Frame(geom_core::OrthonormalizeError {
                axis: geom_core::OrthoAxis::V,
                error: geom_core::UnitVec3Error::NonFiniteLength,
            })),
        ),
        (
            "Carrier/Frame/escalated",
            F::Carrier(TraceFault::Frame(geom_core::OrthonormalizeError {
                axis: geom_core::OrthoAxis::V,
                error: geom_core::UnitVec3Error::Escalated(diag()),
            })),
        ),
        ("Uncovered", F::Uncovered(uncovered_face())),
    ];
    faults
        .into_iter()
        .map(|(name, fault)| {
            row(
                &format!("Trace/{name}"),
                NodeErrorKind::Trace(TraceRefusal {
                    loop_: 0,
                    step: 3,
                    face: Some(0),
                    fault,
                }),
            )
        })
        .collect()
}

/// The editor-core payloads `NodeErrorKind` forwards: expressions,
/// analysis seeds, naming, the name ladder.
fn editor_payloads() -> Vec<(String, NodeErrorKind)> {
    use editor_core::{
        Dimension, EntityKind, EvalError, NamingError, ParamBoxError, ResolveError, RimShare,
        SeedError, SlotId, StableName, VarName, resolve::Diagnosis, resolve::RecipeEditRef,
        resolve::TieWitness,
    };
    use geom_core::Sign;
    use payloads::*;
    let name = || StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, tagged(3)),
        path: Vec::new(),
    };
    let eval = || -> Vec<(&str, EvalError)> {
        vec![
            (
                "UnresolvedVar",
                EvalError::UnresolvedVar {
                    var: editor_core::VarId::new(0, tagged(7)),
                },
            ),
            (
                "OutputRead",
                EvalError::OutputRead {
                    var: editor_core::VarId::new(0, tagged(7)),
                },
            ),
            (
                "NoThread",
                EvalError::NoThread(Box::new(editor_core::NoThread {
                    table: editor_core::VarId::new(0, tagged(7)),
                    name: editor_core::ThreadName::new("M7.5").expect("a name"),
                    near: ["M6", "M7", "M8"]
                        .map(|name| editor_core::ThreadName::new(name).expect("a name"))
                        .to_vec(),
                    of_another_pitch: None,
                })),
            ),
            (
                "ThreadLengthNotPositive",
                EvalError::ThreadLengthNotPositive {
                    size: editor_core::VarId::new(0, tagged(7)),
                    which: editor_core::ThreadLength::Pitch,
                },
            ),
            (
                "DefinitionRefused",
                EvalError::DefinitionRefused {
                    var: editor_core::VarId::new(0, tagged(7)),
                    source: Box::new(EvalError::NonFiniteResult),
                },
            ),
            (
                "VarKindMismatch",
                EvalError::VarKindMismatch {
                    var: editor_core::VarId::new(0, tagged(7)),
                    bound: Dimension::Angle,
                    read: Dimension::Length,
                },
            ),
            (
                "CountExprInContinuousEval",
                EvalError::CountExprInContinuousEval,
            ),
            (
                "ContinuousExprInCountEval",
                EvalError::ContinuousExprInCountEval {
                    found: Dimension::Length,
                },
            ),
            ("CountOverflow", EvalError::CountOverflow),
            (
                "CountToScalarOutOfRange",
                EvalError::CountToScalarOutOfRange(1 << 60),
            ),
            ("NonFiniteResult", EvalError::NonFiniteResult),
            (
                "IndexOutsideMember",
                EvalError::IndexOutsideMember {
                    var: editor_core::VarId::new(0, tagged(7)),
                },
            ),
            ("ModByNonPositive", EvalError::ModByNonPositive(0)),
            // No node raises it — a lowered document holds no authored
            // leaf, so a node's expression never reaches it — but a formula
            // evaluated outside a document does, and it renders through the
            // same `Display` within the same budget.
            (
                "Unlowered",
                EvalError::Unlowered(editor_core::LowerFault::Quantity {
                    dim: Dimension::Length,
                }),
            ),
        ]
    };
    let param_box = [
        (
            "UnknownParam",
            ParamBoxError::UnknownParam {
                param: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("width")),
                ),
            },
        ),
        (
            "AxisUnbound/Unrepresentable",
            ParamBoxError::AxisUnbound {
                param: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("width")),
                ),
                scalar: "Interval".to_owned(),
                lo: 1.0,
                hi: 0.0,
                why: editor_core::analysis::SpanRefusal::Unrepresentable,
            },
        ),
        (
            "AxisUnbound/NeedsSession",
            ParamBoxError::AxisUnbound {
                param: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("width")),
                ),
                scalar: "Sym<Interval>".to_owned(),
                lo: -1.0,
                hi: 1.0,
                why: editor_core::analysis::SpanRefusal::NeedsSession,
            },
        ),
        ("SymbolsOverABox", ParamBoxError::SymbolsOverABox),
    ];
    let seed = [
        (
            "UnknownVar",
            SeedError::UnknownVar {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("width")),
                ),
            },
        ),
        (
            "CountVar",
            SeedError::CountVar {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("n")),
                ),
            },
        ),
        (
            "SeedOnNonFreeVar",
            SeedError::SeedOnNonFreeVar {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("area")),
                ),
            },
        ),
        (
            "TangentUnrepresentable",
            SeedError::TangentUnrepresentable {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("width")),
                ),
            },
        ),
        (
            "SlotUnrepresentable",
            SeedError::SlotUnrepresentable {
                var: editor_core::SpokenVar::new(
                    editor_core::VarId::new(0, tagged(7)),
                    Some(VarName::from_static("width")),
                ),
                slot: 2,
                slots: 2,
            },
        ),
    ];
    let naming = [
        (
            "Duplicate",
            NamingError::Duplicate {
                name: Box::new(name()),
            },
        ),
        (
            "EntityNamed",
            NamingError::EntityNamed {
                name: Box::new(name()),
                held: Box::new(stable(EntityKind::Face, 4)),
            },
        ),
        (
            "KindMismatch",
            NamingError::KindMismatch {
                name: Box::new(name()),
                found: EntityKind::Vertex,
            },
        ),
        (
            "ShortTie",
            NamingError::ShortTie {
                name: Box::new(name()),
                candidates: 1,
            },
        ),
        (
            "Unnamed",
            NamingError::Unnamed {
                kind: EntityKind::Edge,
                body: 0,
            },
        ),
        (
            "MissingUpstream",
            NamingError::MissingUpstream {
                node: RecipeNodeId::new(0, tagged(3)),
            },
        ),
        (
            "Emission",
            NamingError::Emission {
                what: "a cap face with no profile loop behind it",
            },
        ),
        (
            "PastWidth",
            NamingError::PastWidth {
                what: editor_core::names::Numbered::InputPosition,
                index: 7,
            },
        ),
        (
            "SplitLineage",
            NamingError::SplitLineage(topo::SplitLineageCycle {
                edge: topo::EdgeKey::default(),
            }),
        ),
        (
            "UnsupportedSeamVertex",
            NamingError::UnsupportedSeamVertex {
                vertex: topo::VertexKey::default(),
                shape: editor_core::SeamVertexShape::OneOperandSeam,
            },
        ),
        (
            "UnsupportedCrossingSenses",
            NamingError::UnsupportedCrossingSenses {
                vertex: topo::VertexKey::default(),
                shape: editor_core::CrossingSensesShape::NameReadsTwoSenses,
            },
        ),
        (
            "UnsupportedSeamSides",
            NamingError::UnsupportedSeamSides {
                edge: topo::EdgeKey::default(),
                shape: editor_core::SeamSidesShape::NameSpellsTwoSeams,
            },
        ),
        (
            "UnsupportedJoin",
            NamingError::UnsupportedJoin {
                edge: topo::EdgeKey::default(),
                shape: editor_core::JoinShape::Outright,
            },
        ),
        (
            "UnsupportedUnionName",
            NamingError::UnsupportedUnionName {
                name: Box::new(stable(EntityKind::Vertex, 3)),
                shape: editor_core::UnionNameShape::SeveralParents,
            },
        ),
        (
            "HoldingsUnread",
            NamingError::HoldingsUnread {
                face: Some(topo::FaceKey::default()),
                refusal: topo::HeldRefusal::UncutRemainder {
                    face: topo::FaceKey::default(),
                },
            },
        ),
        (
            "LostRegionsUnread",
            NamingError::LostRegionsUnread(topo::OverlapRefusal::OppositeSenses),
        ),
        // Each again where a margin in band is the reason, which speaks its own
        // sentence.
        (
            "HoldingsUnread(InBand)",
            NamingError::HoldingsUnread {
                face: None,
                refusal: topo::HeldRefusal::Overlap {
                    member_face: (1, topo::FaceKey::default()),
                    refusal: undecided_overlap(),
                },
            },
        ),
        (
            "LostRegionsUnread(InBand)",
            NamingError::LostRegionsUnread(undecided_overlap()),
        ),
        (
            "WayInZeroBand",
            NamingError::WayInZeroBand {
                edge: topo::EdgeKey::default(),
                shape: editor_core::WayShape::Carrier,
            },
        ),
        (
            "BandVerdictsDisagree",
            NamingError::BandVerdictsDisagree {
                vertex: topo::VertexKey::default(),
                shape: editor_core::DisagreeShape::PiecesAtOneVertex,
            },
        ),
        (
            "SharedRim",
            NamingError::SharedRim {
                node: RecipeNodeId::new(0, tagged(3)),
                face: topo::FaceKey::default(),
                other: topo::FaceKey::default(),
                found: RimShare::Several,
            },
        ),
        (
            "Settle",
            NamingError::Settle(topo::SettleError::Dead {
                vertex: topo::VertexKey::default(),
                reached: topo::Cell::Vertex(topo::VertexKey::default()),
            }),
        ),
        (
            "SeamVertexPartners",
            NamingError::SeamVertexPartners {
                vertex: topo::VertexKey::default(),
                candidates: vec![stable(EntityKind::Vertex, 3), stable(EntityKind::Vertex, 4)],
            },
        ),
        (
            "ChordOffRim",
            NamingError::ChordOffRim {
                edge: topo::EdgeKey::default(),
                node: RecipeNodeId::new(0, tagged(3)),
                face: topo::FaceKey::default(),
            },
        ),
        (
            "CarrierUnplaced",
            NamingError::CarrierUnplaced {
                edge: topo::EdgeKey::default(),
                carrier: geom::CurveKind::Nurbs,
            },
        ),
        (
            "PartnerUnread",
            NamingError::PartnerUnread {
                vertex: topo::VertexKey::default(),
                partner: topo::VertexKey::default(),
                unread: topo::UnreadPartner {
                    operand: topo::Operand::B,
                    vertex: topo::VertexKey::default(),
                    partner: topo::VertexKey::default(),
                    in_band: topo::EdgeInBand {
                        edge: topo::HalfEdgeKey::default(),
                        face: None,
                        predicate: None,
                    },
                },
            },
        ),
        (
            "MemberEdgeTied",
            NamingError::MemberEdgeTied {
                member: editor_core::VarId::new(0, tagged(7)),
                edge: Box::new(stable(EntityKind::Edge, 3)),
            },
        ),
        ("Band", NamingError::Band(band_error())),
        (
            "Escalated",
            NamingError::Escalated {
                source: named(editor_core::names::NameRead::OnMemberEdge.erased()),
            },
        ),
    ];
    let at = RecipeNodeId::new(0, tagged(8));
    let vanished = |diagnosis| ResolveError::Vanished {
        name: name(),
        diagnosis,
        last_good: None,
    };
    let resolve = || {
        [
            (
                "Vanished(Cascade)",
                ResolveError::Vanished {
                    name: name(),
                    diagnosis: Diagnosis::Cascade { through: name() },
                    last_good: None,
                },
            ),
            (
                "Vanished(WitnessBifurcation)",
                ResolveError::Vanished {
                    name: name(),
                    diagnosis: Diagnosis::WitnessBifurcation(Box::new(
                        editor_core::witness::WitnessBifurcation {
                            kind: editor_core::witness::BifurcationKind::AmbiguousBasin,
                            margin: editor_core::witness::BranchMarginEvidence {
                                margin: 3.0e-10,
                                band_zero: 1.0e-9,
                                band_escalate: 1.0e-8,
                            },
                            implicated: vec![editor_core::witness::Implicated::Constraint(2)],
                            witness_age: editor_core::witness::WitnessAge {
                                solved_under: Vec::new(),
                                at_solve: Vec::new(),
                            },
                        },
                    )),
                    last_good: None,
                },
            ),
            (
                "Vanished(PredicateFlip)",
                ResolveError::Vanished {
                    name: name(),
                    diagnosis: Diagnosis::PredicateFlip {
                        predicate: geom_core::test_support::StandIn::Reading.erased(),
                        from: Sign::Positive,
                        to: Sign::Negative,
                    },
                    last_good: None,
                },
            ),
            (
                "Vanished(BorderDelta)",
                vanished(Diagnosis::BorderDelta {
                    node: at,
                    gone: vec![name()],
                    new: Vec::new(),
                }),
            ),
            (
                "Vanished(GroupResized)",
                vanished(Diagnosis::GroupResized {
                    node: at,
                    was: 2,
                    now: 1,
                    cutters: editor_core::resolve::GroupCutters::NotSeamBounded,
                }),
            ),
            (
                "Vanished(Parted)",
                vanished(Diagnosis::Parted {
                    node: at,
                    site: geom_core::k_stats::QuerySite::new(
                        "refusal_rows_query",
                        "the faces whose boxes meet a face's",
                    )
                    .site(),
                    step: 19,
                }),
            ),
            (
                "Vanished(StructuralParam)",
                vanished(Diagnosis::StructuralParam {
                    node: at,
                    param: SlotId::VDegree,
                }),
            ),
            (
                "Vanished(IndexCount)",
                vanished(Diagnosis::IndexCount {
                    node: at,
                    index: editor_core::VarId::new(0, tagged(2)),
                }),
            ),
            (
                "Vanished(RecipeEdit)",
                vanished(Diagnosis::RecipeEdit {
                    edit: RecipeEditRef::NodeDeleted { node: at },
                }),
            ),
            (
                "Vanished(Upstream)",
                vanished(Diagnosis::Upstream {
                    node: RecipeNodeId::new(0, tagged(9)),
                    cause: editor_core::resolve::UpstreamCause::PredicateFlip {
                        predicate: geom_core::test_support::StandIn::Reading.erased(),
                        at,
                        from: Sign::Negative,
                        to: Sign::Positive,
                    },
                }),
            ),
            (
                "Ambiguous",
                ResolveError::Ambiguous {
                    name: name(),
                    candidates: vec![name(), name()],
                    tie: TieWitness {
                        node: RecipeNodeId::new(0, tagged(4)),
                        at: name(),
                        width: 2,
                    },
                },
            ),
            (
                "ReadGone",
                ResolveError::ReadGone {
                    name: name(),
                    read: editor_core::VarId::new(0, tagged(7)),
                    edit: editor_core::ReadEdit::Deleted,
                },
            ),
            (
                "NodeGone",
                ResolveError::NodeGone {
                    name: name(),
                    edit: RecipeEditRef::NodeDeleted {
                        node: RecipeNodeId::new(0, tagged(3)),
                    },
                },
            ),
        ]
    };
    let mut rows: Vec<(String, NodeErrorKind)> = Vec::new();
    type EvalWrap = fn(EvalError) -> NodeErrorKind;
    let eval_wraps: [(&str, EvalWrap); 5] = [
        ("Expr", |source| NodeErrorKind::Expr {
            slot: SlotId::Distance,
            source,
        }),
        ("PoseScalar", |source| NodeErrorKind::PoseScalar {
            var: editor_core::VarId::new(0, tagged(4)),
            source,
        }),
        ("MeasureNonFinite", |source| {
            NodeErrorKind::MeasureNonFinite { source }
        }),
        ("PayloadExpr", |source| NodeErrorKind::PayloadExpr {
            what: "the assertion's value",
            source,
        }),
        ("IndexCount", |source| NodeErrorKind::IndexCount {
            index: editor_core::VarId::new(0, tagged(2)),
            source,
        }),
    ];
    for (wrap, build) in eval_wraps {
        for (n, e) in eval() {
            rows.push(row(&format!("{wrap}/{n}"), build(e)));
        }
    }
    for (n, source) in param_box {
        rows.push(row(
            &format!("ParamBox/{n}"),
            NodeErrorKind::ParamBox { source },
        ));
    }
    for (n, source) in seed {
        rows.push(row(&format!("Seed/{n}"), NodeErrorKind::Seed { source }));
    }
    for (n, e) in naming {
        rows.push(row(&format!("Naming/{n}"), NodeErrorKind::Naming(e)));
    }
    type Wrap = fn(Box<ResolveError>) -> NodeErrorKind;
    let wraps: [(&str, Wrap); 1] = [("SelectResolve", |error| NodeErrorKind::SelectResolve {
        slot: editor_core::OperandSlot::Selection,
        var: editor_core::VarId::new(0, 7),
        error,
        reference: 0,
    })];
    for (wrap, build) in wraps {
        for (n, e) in resolve() {
            rows.push(row(&format!("{wrap}/{n}"), build(Box::new(e))));
        }
    }
    rows
}

fn stable(kind: editor_core::EntityKind, node: u64) -> editor_core::StableName {
    editor_core::StableName {
        kind,
        node: RecipeNodeId::new(0, tagged(node)),
        path: Vec::new(),
    }
}

fn doc_ref() -> editor_core::DocRef {
    editor_core::DocRef {
        id: editor_core::DocumentId::derive("bracket"),
        pin: editor_core::ContentPin::of_bytes(b"bracket v3"),
    }
}

/// The contact, frame, witness, part and measure arms.
fn document_arms() -> Vec<(String, NodeErrorKind)> {
    use editor_core::{
        EntityKind, FaceName, InterrogateError, PartFault, witness::BifurcationKind,
        witness::BranchMarginEvidence, witness::Implicated, witness::WitnessAge,
        witness::WitnessBifurcation,
    };
    use payloads::*;
    use topo::ReadbackError;
    let face = || stable(EntityKind::Face, 3);
    let mut rows = vec![
        row(
            "FoldStep",
            NodeErrorKind::FoldStep {
                member: 2,
                read: editor_core::VarId::new(0, tagged(2)),
                refusal: Box::new(NodeErrorKind::Boolean {
                    error: Box::new(topo::BooleanError::escalated_on(
                        topo::BooleanDecision::Coincidence(
                            topo::Coincide::CornerCrossing,
                            topo::DeclarationRead::Moot,
                        ),
                        diag(),
                    )),
                    site: Box::default(),
                }),
            },
        ),
        row(
            "SpaceMismatch/WorldAndAnother",
            NodeErrorKind::SpaceMismatch {
                a: editor_core::VarId::WORLD,
                b: editor_core::VarId::new(0, tagged(6)),
            },
        ),
        row(
            "SpaceMismatch/TwoOthers",
            NodeErrorKind::SpaceMismatch {
                a: editor_core::VarId::new(0, tagged(6)),
                b: editor_core::VarId::new(0, tagged(7)),
            },
        ),
        row(
            "CrossingUnverified",
            NodeErrorKind::CrossingUnverified {
                instance: RecipeNodeId::new(0, tagged(6)),
                outer: Box::new(FaceName::new(face()).unwrap()),
                name: Box::new(stable(EntityKind::Edge, 3)),
            },
        ),
        row(
            "MeasureUnsupported",
            NodeErrorKind::MeasureUnsupported(
                editor_core::eval::measure::MeasureUnsupported::Pair {
                    verb: "distance",
                    a: "cylinder",
                    b: "torus",
                },
            ),
        ),
        row(
            "MeasureUnsupported/Diameter",
            NodeErrorKind::MeasureUnsupported(
                editor_core::eval::measure::MeasureUnsupported::Diameter {
                    of: "an elliptical edge",
                },
            ),
        ),
    ];
    for (n, kind) in [
        ("FoldProximity", BifurcationKind::FoldProximity),
        ("AmbiguousBasin", BifurcationKind::AmbiguousBasin),
        ("ResidualFailure", BifurcationKind::ResidualFailure),
    ] {
        rows.push(row(
            &format!("WitnessBifurcation/{n}"),
            NodeErrorKind::WitnessBifurcation(WitnessBifurcation {
                kind,
                margin: BranchMarginEvidence {
                    margin: 3.0e-10,
                    band_zero: 1.0e-9,
                    band_escalate: 1.0e-8,
                },
                implicated: vec![Implicated::Entity(face()), Implicated::Constraint(2)],
                witness_age: WitnessAge {
                    solved_under: Vec::new(),
                    at_solve: Vec::new(),
                },
            }),
        ));
    }
    let interrogate = [
        (
            "NodeFailed",
            InterrogateError::Standing(NodeStanding::Failed {
                node: RecipeNodeId::new(0, tagged(3)),
            }),
        ),
        (
            "NodePoisoned",
            InterrogateError::Standing(NodeStanding::Poisoned {
                node: RecipeNodeId::new(0, tagged(3)),
                through: RecipeNodeId::new(0, tagged(2)),
            }),
        ),
        (
            "NodeNotInDocument",
            InterrogateError::Standing(NodeStanding::NotInDocument {
                node: RecipeNodeId::new(0, tagged(3)),
            }),
        ),
        ("NoSuchName", InterrogateError::NoSuchName),
        ("Ambiguous", InterrogateError::Ambiguous { candidates: 2 }),
        (
            "WrongKind",
            InterrogateError::WrongKind {
                wanted: EntityKind::Face,
                found: EntityKind::Edge,
            },
        ),
        ("WholeBody", InterrogateError::WholeBody),
        (
            "NoBodies",
            InterrogateError::NoBodies { payload: "profile" },
        ),
        ("NoSuchBody", InterrogateError::NoSuchBody { index: 2 }),
        (
            "SeveralOutputs",
            InterrogateError::SeveralOutputs {
                node: RecipeNodeId::new(0, tagged(3)),
            },
        ),
        (
            "Readback",
            InterrogateError::Readback(ReadbackError::NoCarrier),
        ),
    ];
    for (n, error) in interrogate {
        rows.push(row(
            &format!("MeasureRefUnreadable/{n}"),
            NodeErrorKind::MeasureRefUnreadable {
                slot: editor_core::OperandSlot::Measured(editor_core::MeasureVerb::Distance, 0),
                var: editor_core::VarId::new(0, 7),
                error,
            },
        ));
    }
    // A part's piece failure carries the part's own node refusal, typed,
    // and its sentence never renders it: the carried refusal is its own
    // line ([`every_carried_refusal_draws_within_the_budget_at_every_line`]).
    //
    // `PartFault::Unresolved` renders its resolver's own sentence, so its
    // rows are the shipped store's real refusals, raised through the
    // viewer's resolver (`viewer/tests/instance_authoring.rs`,
    // `every_unresolved_part_badge_meets_the_refusal_standard`).
    let parts = [
        ("NoResolver", PartFault::NoResolver),
        (
            "PartProductFailed",
            PartFault::PartProductFailed {
                held: part_held(),
                node: RecipeNodeId::new(0, tagged(7)),
                refusal: NodeErrorKind::Extrude(sweep::ExtrudeError::DegenerateExtrusion).into(),
            },
        ),
        (
            "PartProductFailed(part)",
            PartFault::PartProductFailed {
                held: part_held(),
                node: RecipeNodeId::new(0, tagged(7)),
                refusal: NodeErrorKind::Part {
                    doc_ref: doc_ref(),
                    fault: PartFault::DepthExceeded,
                }
                .into(),
            },
        ),
        (
            "PartProductPoisoned",
            PartFault::PartProductPoisoned {
                held: part_held(),
                node: RecipeNodeId::new(0, tagged(8)),
                through: RecipeNodeId::new(0, tagged(7)),
                refusal: NodeErrorKind::Extrude(sweep::ExtrudeError::DegenerateExtrusion).into(),
            },
        ),
        (
            "PartProductFailureUnrecorded",
            PartFault::PartProductFailureUnrecorded {
                held: part_held(),
                node: RecipeNodeId::new(0, tagged(7)),
            },
        ),
        (
            "ReferenceCycle",
            PartFault::ReferenceCycle {
                cycle: vec![doc_ref(), doc_ref()],
            },
        ),
        ("DepthExceeded", PartFault::DepthExceeded),
        ("NotEntered", PartFault::NotEntered),
    ];
    for (n, fault) in parts {
        rows.push(row(
            &format!("Part/{n}"),
            NodeErrorKind::Part {
                doc_ref: doc_ref(),
                fault,
            },
        ));
    }
    rows.extend(part_products());
    rows.extend(part_products_forwarding());
    rows
}

/// The instance rows of a part with no product, raised through real
/// documents so each carries the gather's own sentence: a sketch-only
/// part, whose world is empty, and a part whose one placement's body
/// was deleted.
fn part_products() -> Vec<(String, NodeErrorKind)> {
    use crate::fixture::resolver::{PartStore, with_resolver};
    use crate::fixture::{insert, len, on_frame, square};
    use editor_core::test_support::evaluate;
    use editor_core::{CancelToken, DocumentId, Node, PartFault, ProductErrorKind, ProfileDoc};
    use geom_core::Tol;
    let tol = Tol::witness();
    let sketch = |label| {
        on_frame(
            ProfileDoc::empty(DocumentId::derive(label), tol),
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![square(0.0, 0.0, 0.5)],
        )
    };
    let stranded = {
        let (doc, profile) = sketch("concision-part-stranded");
        let (doc, body) = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        );
        // The product reads the placement's copy, and the placement
        // goes: the slot reads a body that is gone.
        let (doc, placement) = crate::fixture::place(doc, body);
        crate::fixture::step(doc, editor_core::DocEdit::DeleteNode { id: placement }).0
    };
    let mut store = PartStore::new();
    let parts = [
        (
            "Part/PartProduct",
            store.insert(sketch("concision-part-sketch").0, tol),
            ProductErrorKind::EmptyProduct,
        ),
        (
            "Part/PartProduct(StrandedProduct)",
            store.insert(stranded, tol),
            ProductErrorKind::StrandedProduct,
        ),
    ];
    let opts = with_resolver(store);
    parts
        .into_iter()
        .map(|(name, part, class)| {
            let (doc, instance) = insert(
                ProfileDoc::empty(DocumentId::derive(name), tol),
                crate::fixture::mated_instance(part),
            );
            let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, tol);
            match crate::fixture::own_failure(&ev, instance) {
                Some(error) => match &error.kind {
                    NodeErrorKind::Part {
                        doc_ref,
                        fault: fault @ PartFault::PartProduct { refusal, .. },
                    } if refusal.kind() == class => row(
                        name,
                        NodeErrorKind::Part {
                            doc_ref: *doc_ref,
                            fault: fault.clone(),
                        },
                    ),
                    other => panic!("{name}: the instance refuses as a {class:?} part: {other:?}"),
                },
                None => panic!("{name}: the instance refuses: {:?}", ev.stand(instance)),
            }
        })
        .collect()
}

/// The instance rows of the two gather classes whose sentence forwards
/// the kernel's own refusal, which no document reaches: an aggregate
/// the finish refuses, and a graft the kernel refuses. Each is built as the instance carries it, the
/// gather's refusal whole.
fn part_products_forwarding() -> Vec<(String, NodeErrorKind)> {
    use editor_core::{PartFault, ProductError};
    let inside_out = || topo::ValidationError::NegativeVolume {
        solid: topo::SolidKey::default(),
    };
    [
        (
            "Part/PartProduct(ProductInvalid)",
            ProductError::ProductInvalid {
                findings: topo::NotFinished::for_tests(vec![inside_out()]),
            },
        ),
        (
            "Part/PartProduct(Graft)",
            ProductError::Graft {
                node: RecipeNodeId::new(0, tagged(5)),
                source: Box::new(topo::BooleanError::Band(geom_core::BandError::Empty {
                    zero: 1.0,
                    escalate: 0.5,
                })),
            },
        ),
    ]
    .into_iter()
    .map(|(name, error)| {
        row(
            name,
            NodeErrorKind::Part {
                doc_ref: doc_ref(),
                fault: PartFault::PartProduct {
                    held: part_held(),
                    refusal: error.into(),
                },
            },
        )
    })
    .collect()
}

fn mate() -> Vec<(String, NodeErrorKind)> {
    use editor_core::{DocumentId, LeverRefusal, MateFault as M, MateSide, NoChartWhy, VarKind};
    let n = |id| RecipeNodeId::new(0, tagged(id));
    let c = |id: u32| editor_core::ConstraintId(editor_core::MintId::new(id, 0));
    // Constraint `id` of placement 7, the copy every row's bundle places.
    let r = |id: u32| editor_core::MateRef::new(n(7), c(id));
    [
        (
            "PosesOfAnotherDocument",
            M::PosesOfAnotherDocument {
                expected: DocumentId::derive("a"),
                found: DocumentId::derive("b"),
            },
        ),
        (
            "Overconstrained",
            M::Overconstrained {
                placement: n(7),
                constraints: vec![c(8), c(9)],
                finer: None,
                free: 0,
            },
        ),
        ("NotOnTheCopy", M::NotOnTheCopy { mate: r(9) }),
        (
            "KindsDiffer",
            M::KindsDiffer {
                mate: r(9),
                on: VarKind::Plane,
                to: VarKind::Axis,
            },
        ),
        (
            "NoChart",
            M::NoChart {
                value: r(9),
                why: NoChartWhy::SlideTurnsABall,
            },
        ),
        (
            "SideUnevaluated",
            M::SideUnevaluated {
                mate: r(9),
                side: MateSide::To,
                refusal: Box::new(
                    NodeErrorKind::PoseDegenerate {
                        construction: editor_core::pose::PoseConstruction::Through,
                    }
                    .into(),
                ),
            },
        ),
        (
            "Unleverable",
            M::Unleverable {
                mate: r(9),
                refusal: Box::new(LeverRefusal::Reach {
                    instance: n(6),
                    part: doc_ref(),
                    refusal: editor_core::ReachRefusal::NoExtent,
                }),
            },
        ),
    ]
    .into_iter()
    .map(|(name, fault)| {
        row(
            &format!("Mate/{name}"),
            NodeErrorKind::Mate(Box::new(fault)),
        )
    })
    .collect()
}

fn shell() -> Vec<(String, NodeErrorKind)> {
    use payloads::*;
    use topo::{FaceKey, ShellError as S, ShellKey};
    let (face, other, shell) = (FaceKey::default(), FaceKey::default(), ShellKey::default());
    let mut rows: Vec<(String, S<f64>)> = replace_face()
        .into_iter()
        .map(|(arm, error)| {
            (
                format!("Face/{arm}"),
                S::Face {
                    face,
                    error: Box::new(error),
                },
            )
        })
        .collect();
    rows.extend(
        [
            (
                "Band",
                S::Band {
                    error: band_error(),
                },
            ),
            (
                "Thickness",
                S::Thickness {
                    thickness: -0.1,
                    refusal: topo::ThicknessRefusal::Size(
                        geom_core::Size::given(-0.1).expect_err("a negative wall is no size"),
                    ),
                },
            ),
            ("NoSolid", S::NoSolid),
            (
                "Roles",
                S::Roles {
                    error: payloads::zero_volume(shell),
                },
            ),
            (
                "Partition",
                S::Partition {
                    shell,
                    error: euler(),
                },
            ),
            (
                "WallClearance",
                S::WallClearance {
                    face,
                    other,
                    gap: 0.001,
                    needed: 0.002,
                },
            ),
            (
                "OffsetsCross",
                S::OffsetsCross {
                    face,
                    other,
                    overlap: 0.001,
                    thickness: 0.002,
                },
            ),
            (
                "CavityCrosses",
                S::CavityCrosses {
                    face,
                    other,
                    crossing: topo::clearance::Crossing::Coincidence {
                        faces: (face, other),
                        stations: [(0.5, 0.25), (0.75, 0.5)],
                        distance: 1e-16,
                    },
                },
            ),
            (
                "CavityUncertified",
                S::CavityUncertified {
                    refusal: topo::clearance::EngineRefusal::Uncertified {
                        a: face,
                        b: other,
                        shared: topo::clearance::SharedCell::Edge(topo::EdgeKey::default()),
                        arm: topo::clearance::CertificateArm::Departure,
                        spent: None,
                    },
                },
            ),
            ("ChartSenseMixed", S::ChartSenseMixed { face, other }),
            (
                "ModeNotBuilt(square)",
                S::ModeNotBuilt {
                    mode: topo::OpeningMode::Square,
                },
            ),
            (
                "ModeNotBuilt(mitred)",
                S::ModeNotBuilt {
                    mode: topo::OpeningMode::Mitred,
                },
            ),
            (
                "NoFlatEnd(smooth)",
                S::NoFlatEnd {
                    face,
                    wall: other,
                    why: topo::NoFlatEnd::Smooth,
                    square: true,
                    error: Box::new(topo::ReplaceFaceError::StaleFace { face }),
                },
            ),
            (
                "NoFlatEnd(short)",
                S::NoFlatEnd {
                    face,
                    wall: other,
                    why: topo::NoFlatEnd::Short,
                    square: false,
                    error: Box::new(topo::ReplaceFaceError::StaleFace { face }),
                },
            ),
            ("OpenFaceStale", S::OpenFaceStale { face }),
            ("OpenFaceRepeated", S::OpenFaceRepeated { face }),
            ("OpenFacesExhaustShell", S::OpenFacesExhaustShell { shell }),
            (
                "OpenFacesDisconnect",
                S::OpenFacesDisconnect {
                    shell,
                    components: 2,
                },
            ),
            (
                "OpenFaceChartPartial",
                S::OpenFaceChartPartial { face, other },
            ),
            (
                "Insert",
                S::Insert {
                    error: topo::VoidInsertError::NotStrictlyContained { shell },
                },
            ),
            (
                "OpenFaceRimNotExpressible",
                S::OpenFaceRimNotExpressible {
                    face,
                    what: "a rim on a cone that is not a circle",
                },
            ),
            (
                "OpeningTouched",
                S::OpeningTouched {
                    face,
                    thicker: true,
                },
            ),
            ("OpeningFilled", S::OpeningFilled { face }),
            (
                "Rim",
                S::Rim {
                    face,
                    error: euler(),
                },
            ),
            ("Escalated", S::Escalated { source: diag() }),
            (
                "RimSeamMixed",
                S::RimSeamMixed {
                    edge: topo::EdgeKey::default(),
                    stations: geom_brep::MixedStations::Class {
                        transverse: 3,
                        smooth: 4,
                    },
                },
            ),
            (
                "Join",
                S::Join {
                    refusal: join_refusal(),
                },
            ),
            (
                "Carry",
                S::Carry {
                    refusal: topo::CarryRefusal::Stale { record: 0 },
                },
            ),
            (
                "NotValid",
                S::NotValid {
                    findings: topo::NotFinished::for_tests(vec![
                        topo::ValidationError::ShellDisconnected {
                            shell,
                            components: 2,
                        },
                    ]),
                },
            ),
        ]
        .map(|(n, e)| (n.to_owned(), e)),
    );
    rows.into_iter()
        .map(|(n, e)| row(&format!("Shell/{n}"), shell_refused(e)))
        .collect()
}

/// Every `topo::DraftError` arm, each cell it cites named as a document
/// names it.
fn draft() -> Vec<(String, NodeErrorKind)> {
    use editor_core::{Site, SiteEntry, SiteName, SiteOn, SiteOperand};
    use payloads::*;
    use topo::{
        CornerFault, DraftError as D, DraftQuestion, EdgeKey, EntityId, FaceKey, VertexKey,
    };
    // Three faces, told apart so that each is said by its own name.
    let faces: [FaceKey; 3] =
        [1_u64, 2, 3].map(|k| slotmap::KeyData::from_ffi((1 << 32) | k).into());
    let [wall, other, third] = faces;
    let (edge, vertex) = (EdgeKey::default(), VertexKey::default());
    let leg = |i| crate::fixture::leg(i);
    let node = RecipeNodeId::new(0, tagged(6));
    let named = |key: EntityId| match key {
        EntityId::Face(f) => {
            let at = faces.iter().position(|&face| face == f).unwrap_or(0);
            crate::fixture::fname(node, editor_core::RoleSeg::Lateral(leg(at as u64).into()))
        }
        EntityId::Edge(_) => crate::fixture::rim_edge(node, editor_core::CapEnd::End, leg(0)),
        _ => crate::fixture::minted(
            editor_core::EntityKind::Vertex,
            node,
            editor_core::RoleSeg::CapVertex(
                editor_core::CapEnd::End,
                editor_core::ProfileVertexRef::Piece {
                    step: editor_core::StepId::new(0, 1),
                    role: editor_core::PieceRole::Leg,
                    member: Vec::new(),
                },
            ),
        ),
    };
    let unread = {
        use geom_brep::curve_pair::{MeetFault, MeetUnread};
        MeetUnread::of(MeetFault::Unwalked(geom::PieceWalkRefusal::Exhausted))
            .expect("a walk that ran out is a reading that did not finish")
    };
    // A plane edge fits no surface, so one fit refusal stands for them.
    let fit = topo::ReplaceFaceError::Fit {
        face: wall,
        error: geom_brep::OffsetFitError::NonFiniteSample { uv: (0.5, 0.25) },
    };
    let mut rows: Vec<(String, D<f64>)> = replace_face()
        .into_iter()
        .chain([("Fit".into(), fit)])
        .map(|(arm, error)| {
            (
                format!("Restate/{arm}"),
                D::Restate {
                    edge: Some(edge),
                    error: Box::new(error),
                },
            )
        })
        .collect();
    rows.extend(
        [
            (
                "Band",
                D::Band {
                    error: band_error(),
                },
            ),
            ("NoWalls", D::NoWalls),
            ("WallStale", D::WallStale { wall }),
            ("WallRepeated", D::WallRepeated { wall }),
            (
                "NotPlanar",
                D::NotPlanar {
                    wall,
                    kind: geom::SurfaceKind::Cylinder,
                },
            ),
            ("BlendSupport", D::BlendSupport { wall, band: other }),
            (
                "NeighbourNotPlanar",
                D::NeighbourNotPlanar {
                    wall,
                    neighbour: other,
                    kind: geom::SurfaceKind::Cylinder,
                },
            ),
            ("Angle", D::Angle { angle: 1.6 }),
            ("ParallelToNeutral", D::ParallelToNeutral { wall }),
            ("PivotMissesWall", D::PivotMissesWall { wall, gap: 0.004 }),
            ("FacesPull", D::FacesPull { wall }),
            (
                "TooSteep",
                D::TooSteep {
                    wall,
                    steepest_sine: 0.97,
                },
            ),
            ("MeetsNeutral", D::MeetsNeutral { wall }),
            (
                "WallInPart",
                D::WallInPart {
                    wall,
                    left_out: other,
                },
            ),
            (
                "Corner",
                D::Corner {
                    vertex,
                    walls: vec![wall, other, third],
                    fault: CornerFault::Splits,
                },
            ),
            (
                "SweptPast",
                D::SweptPast {
                    wall,
                    neighbour: other,
                    edge,
                },
            ),
            ("Interfere", D::Interfere { wall, other }),
            (
                "Passes",
                D::Passes {
                    wall: Some(wall),
                    feature: other,
                },
            ),
            (
                "Passes/no one wall",
                D::Passes {
                    wall: None,
                    feature: other,
                },
            ),
            ("PassEachOther", D::PassEachOther { shell: wall, other }),
            (
                "InterferenceUncertified",
                D::InterferenceUncertified {
                    wall,
                    other,
                    refusal: topo::clearance::EngineRefusal::Uncertified {
                        a: wall,
                        b: other,
                        shared: topo::clearance::SharedCell::Edge(edge),
                        arm: topo::clearance::CertificateArm::Departure,
                        spent: None,
                    },
                },
            ),
            (
                "BoundaryUnread",
                D::BoundaryUnread {
                    face: wall,
                    why: unread,
                },
            ),
            (
                "PassUnread",
                D::PassUnread {
                    feature: other,
                    error: Box::new(topo::PointInSolidError::Escalated {
                        face: other,
                        diag: diag(),
                    }),
                },
            ),
            (
                "RecordedTouch",
                D::RecordedTouch {
                    wall,
                    cell: topo::Cell::Vertex(vertex),
                },
            ),
            (
                "SharedPoint",
                D::SharedPoint {
                    wall,
                    vertex,
                    other: vertex,
                },
            ),
            (
                "Undecided",
                D::Undecided {
                    wall: Some(wall),
                    question: DraftQuestion::Interference,
                    source: diag(),
                },
            ),
            (
                "Carry",
                D::Carry {
                    refusal: topo::CarryRefusal::Stale { record: 0 },
                },
            ),
            (
                "NotValid",
                D::NotValid {
                    findings: topo::NotFinished::for_tests(vec![
                        topo::ValidationError::ShellDisconnected {
                            shell: topo::ShellKey::default(),
                            components: 2,
                        },
                    ]),
                },
            ),
        ]
        .map(|(n, e)| (n.to_owned(), e)),
    );
    rows.into_iter()
        .map(|(name, error)| {
            let entries = error
                .site()
                .into_iter()
                .map(|key| SiteEntry {
                    on: SiteOn::Operand(SiteOperand {
                        read: editor_core::VarId::new(0, 6),
                        member: Some(0),
                    }),
                    cited: SiteName::Named(named(key)),
                    point: None,
                })
                .collect();
            row(
                &format!("Draft/{name}"),
                NodeErrorKind::Draft {
                    error: Box::new(error),
                    site: Box::new(Site { entries, at: None }),
                },
            )
        })
        .collect()
}

/// **The offset door's join refusal, typed**: the refusal a regularity
/// reading in the band raises, carried as the door carries it
/// ([`topo::JoinRefusal`]) and rendered through its own `Display`, so a
/// regression in the door's words reds this row. A body whose reading
/// lands in the band is the STEP fixture `halfcap_eps6` (its split
/// vertex is 1e-8 m off the pole), which `step-import`'s rows feed to
/// the door itself; this crate cannot build one at the run's one
/// tolerance, since `split_edge` refuses inside the same band.
fn join_refused_offset() -> topo::ReplaceFaceError<f64> {
    topo::ReplaceFaceError::Join {
        refusal: join_refusal(),
    }
}

/// The in-band join reading every door that ends with the join carries
/// typed (`topo::JoinRefusal`).
fn join_refusal() -> topo::JoinRefusal {
    topo::JoinRefusal::Undecided(topo::JoinUndecided {
        vertex: topo::VertexKey::default(),
        reading: topo::JoinReading::Regularity(payloads::named(
            topo::EdgeJoinRead::RegularPoint.erased(),
        )),
    })
}

/// Every `topo::ReplaceFaceError` arm but `Fit` ([`offset_fit_routes`]
/// renders that one per fit refusal), and every `OffsetError` arm
/// through `Offset`. `TogetherAxialCorner` carries the longest `what`
/// any raise site passes.
fn replace_face() -> Vec<(String, topo::ReplaceFaceError<f64>)> {
    use geom::SurfaceKind::{Cone, Plane, Torus};
    use geom_brep::OffsetError as O;
    use payloads::*;
    use topo::{EdgeKey, FaceKey, ReplaceFaceError as R, VertexKey};
    let (face, other) = (FaceKey::default(), FaceKey::default());
    let (edge, vertex) = (EdgeKey::default(), VertexKey::default());
    let offset = |arm: &str, error| (format!("Offset/{arm}"), R::Offset { face, error });
    let mut rows = vec![
        offset(
            "RadiusFloor",
            O::RadiusFloor {
                kind: geom::SurfaceKind::Cylinder,
                realized: -0.1,
            },
        ),
        offset(
            "TorusRing",
            O::TorusRing {
                realized_minor: 2.0,
            },
        ),
        offset("NotClosedUnderOffset", O::NotClosedUnderOffset),
        offset("ApproxNesting", O::ApproxNesting),
        offset("ScrewWall", O::ScrewWall),
        offset("Spheroid", O::Spheroid),
        offset("EllipticCylinder", O::EllipticCylinder),
        offset("Escalated", O::Escalated { source: diag() }),
    ];
    rows.extend(
        [
            (
                "Band",
                R::Band {
                    error: band_error(),
                },
            ),
            ("StaleFace", R::StaleFace { face }),
            (
                "ApproxLaneUnsupported",
                R::ApproxLaneUnsupported {
                    face,
                    scalar: "interval",
                },
            ),
            ("BlendSupport", R::BlendSupport { face, band: other }),
            ("SharedSurfaceKey", R::SharedSurfaceKey { face, other }),
            ("EmptyGroup", R::EmptyGroup),
            ("GroupChartsDiffer", R::GroupChartsDiffer { face, other }),
            ("PendingSurface", R::PendingSurface { face }),
            (
                "ApexWindow",
                R::ApexWindow {
                    face,
                    v_min: 0.5,
                    v_max: 2.0,
                    slide: -0.75,
                },
            ),
            (
                "NappeStraddles",
                R::NappeStraddles {
                    face,
                    station_min: -0.5,
                    station_max: 1.5,
                    what: "faces of one cone that do not all lie on the same side of its apex, so \
                           one offset cannot move them all the same way",
                },
            ),
            ("ApexWindowUnknown", R::ApexWindowUnknown { face }),
            ("ApexInsideFace", R::ApexInsideFace { face }),
            (
                "NeighborPairUnroutable",
                R::NeighborPairUnroutable {
                    edge,
                    kind: Torus,
                    other_kind: Cone,
                },
            ),
            (
                "NeighborPoseUnroutable",
                R::NeighborPoseUnroutable {
                    edge,
                    kind: Plane,
                    other_kind: Cone,
                    why: "the plane no longer passes through the cone's apex",
                },
            ),
            (
                "MovedEdgeOffRegion",
                R::MovedEdgeOffRegion {
                    edge,
                    cause: topo::MovedEdgeCause::OffItsReading,
                },
            ),
            (
                "MovedEdgesMeet",
                R::MovedEdgesMeet {
                    face,
                    edge,
                    other: edge,
                },
            ),
            (
                "MovedEdgesUnread",
                R::MovedEdgesUnread {
                    face,
                    edge,
                    other: edge,
                    why: geom_brep::curve_pair::MeetUnread::of(
                        geom_brep::curve_pair::MeetFault::Unwalked(
                            geom::PieceWalkRefusal::Exhausted,
                        ),
                    )
                    .expect("a spent walk is an unread meeting"),
                },
            ),
            (
                "MovedEdgeMeetsItself",
                R::MovedEdgeMeetsItself {
                    wall: face,
                    face,
                    edge,
                },
            ),
            (
                "MovedEdgeItselfUnread",
                R::MovedEdgeItselfUnread {
                    wall: face,
                    face,
                    edge,
                    why: topo::SelfMeetingUnread::NoParts(
                        geom_brep::curve_pair::PartsUnread::TurnsBack,
                    ),
                },
            ),
            (
                "MovedCornersPass",
                R::MovedCornersPass {
                    edge,
                    cause: topo::PassCause::Seam,
                },
            ),
            (
                "MovedCornersPass",
                R::MovedCornersPass {
                    edge,
                    cause: topo::PassCause::Unnamed,
                },
            ),
            (
                "MovedCornersPass",
                R::MovedCornersPass {
                    edge,
                    cause: topo::PassCause::UsedUp(topo::UsedUp {
                        face,
                        kind: geom::SurfaceKind::Plane,
                        width: 0.0005,
                        at_a_seam: false,
                    }),
                },
            ),
            (
                "MovedCornersPass",
                R::MovedCornersPass {
                    edge,
                    cause: topo::PassCause::UsedUp(topo::UsedUp {
                        face,
                        kind: geom::SurfaceKind::Plane,
                        width: 0.0005,
                        at_a_seam: true,
                    }),
                },
            ),
            (
                "CutNotLaid",
                R::CutNotLaid {
                    face,
                    why: topo::CutTrouble::Touches,
                },
            ),
            (
                "CutNotLaid",
                R::CutNotLaid {
                    face,
                    why: topo::CutTrouble::ArcsUnjoined,
                },
            ),
            (
                "CutNotLaid",
                R::CutNotLaid {
                    face,
                    why: topo::CutTrouble::HoleSide,
                },
            ),
            (
                "EdgeUncovered",
                R::EdgeUncovered {
                    edge,
                    source: topo::EdgeUncovered::Carrier(geom::cover::Uncovered::new(
                        geom::cover::Entity::Curve(geom::CurveKind::Nurbs),
                        geom::cover::Unknown::PoisonedNet,
                    )),
                },
            ),
            (
                "FittedBoundaryUnsupported",
                R::FittedBoundaryUnsupported {
                    edge,
                    what: "a curve on this face's fit that does not run along its fitted rows",
                },
            ),
            (
                "CarrierLaneUnsupported",
                R::CarrierLaneUnsupported {
                    edge,
                    what: "it is drawn on a fitted or cone surface, where the offset has no exact \
                           shift for it",
                },
            ),
            (
                "MovedCircleCollapses",
                R::MovedCircleCollapses {
                    edge,
                    distance: -2.0,
                },
            ),
            (
                "MovedCircleBeyondRange",
                R::MovedCircleBeyondRange {
                    edge,
                    distance: f64::MAX,
                    refusal: geom_core::Size::new(f64::INFINITY).unwrap_err(),
                },
            ),
            (
                "IsoRow",
                R::IsoRow {
                    edge,
                    error: geom_brep::IsoRowError::Escalated { source: diag() },
                },
            ),
            (
                "VertexDisagreement",
                R::VertexDisagreement { vertex, gap: 0.01 },
            ),
            ("VertexBeyondRange", R::VertexBeyondRange { vertex }),
            (
                "EdgeSection",
                R::EdgeSection {
                    edge,
                    kind: geom::SurfaceKind::Plane,
                    other_kind: geom::SurfaceKind::Nurbs,
                    verdict: topo::SectionVerdict::NoBranch,
                },
            ),
            (
                "EdgeSection(apex)",
                R::EdgeSection {
                    edge,
                    kind: geom::SurfaceKind::Plane,
                    other_kind: geom::SurfaceKind::Cone,
                    verdict: topo::SectionVerdict::Closed(geom_brep::SectionError::ApexStandOff(
                        diag(),
                    )),
                },
            ),
            (
                "CornerSection",
                R::CornerSection {
                    vertex,
                    edge,
                    verdict: topo::CornerVerdict::NoRoot,
                },
            ),
            ("DeclaredEdgeTilted", R::DeclaredEdgeTilted { edge }),
            (
                "MixedEdge",
                R::MixedEdge {
                    edge,
                    stations: geom_brep::MixedStations::Class {
                        transverse: 3,
                        smooth: 4,
                    },
                },
            ),
            (
                "ReanchorPastCarrierEnd",
                R::ReanchorPastCarrierEnd { edge, gap: 0.25 },
            ),
            (
                "ReanchorCollapse",
                R::ReanchorCollapse { edge, offset: -1.0 },
            ),
            ("DeclaredLineCollapses", R::DeclaredLineCollapses { edge }),
            (
                "DeclaredLineBeyondRange",
                R::DeclaredLineBeyondRange { edge },
            ),
            (
                "ReanchorInconclusive",
                R::ReanchorInconclusive {
                    edge,
                    error: geom::one_foot::FootUnsettled::Unproved { last: 0.5 },
                },
            ),
            (
                "NurbsLaneUnsupported",
                R::NurbsLaneUnsupported {
                    edge,
                    scalar: "interval",
                },
            ),
            (
                "TogetherNonPlanar",
                R::TogetherNonPlanar { face, kind: Torus },
            ),
            ("TogetherPartialSet", R::TogetherPartialSet { face }),
            (
                "TogetherCorner",
                R::TogetherCorner {
                    vertex,
                    planes: 2,
                    what: "fewer than three distinct planes meet here, so no point is \
                           determined",
                },
            ),
            ("TogetherChartMixed", R::TogetherChartMixed { face, other }),
            ("TogetherFaceRepeated", R::TogetherFaceRepeated { face }),
            (
                "TogetherEdgeDisagreement",
                R::TogetherEdgeDisagreement { edge, gap: 0.05 },
            ),
            (
                "TogetherAxialUnsupported",
                R::TogetherAxialUnsupported {
                    face,
                    kind: geom::SurfaceKind::Nurbs,
                },
            ),
            (
                "TogetherNotAxial",
                R::TogetherNotAxial {
                    face,
                    what: "a cylinder whose axis is skew to the body's",
                },
            ),
            (
                "TogetherAxialCorner",
                R::TogetherAxialCorner {
                    vertex,
                    surfaces: 2,
                    what: "a line profile and a plane parallel to the axis meet here off the \
                           axis: the plane fixes an azimuth and the line one coordinate, and \
                           nothing records where along the line the corner stands",
                },
            ),
            (
                "TogetherAxialEdge",
                R::TogetherAxialEdge {
                    edge,
                    what: "a rim whose moved cap stands at or past the torus wall's inner equator, \
                           or out of its reach — the section there is a node, one folded loop or \
                           nothing, not two ovals",
                },
            ),
            (
                "TogetherConicArc",
                R::TogetherConicArc {
                    edge,
                    conic: geom_brep::OpenConic::Hyperbola,
                },
            ),
            (
                "TogetherAxialMeetingLine",
                R::TogetherAxialMeetingLine {
                    caps: [face, face],
                    wall: face,
                    clearance: 0.07,
                },
            ),
            ("Escalated", R::Escalated { source: diag() }),
            (
                "Op",
                R::Op {
                    edge: Some(edge),
                    error: euler(),
                },
            ),
            (
                "Op(rechart)",
                R::Op {
                    edge: None,
                    error: euler(),
                },
            ),
            ("Join", join_refused_offset()),
            (
                "ResultNotClosed",
                R::ResultNotClosed {
                    errors: vec![topo::ValidationError::ShellDisconnected {
                        shell: topo::ShellKey::default(),
                        components: 2,
                    }],
                },
            ),
        ]
        .map(|(n, e)| (n.to_owned(), e)),
    );
    rows
}

use editor_core::coincide::Recourse;
use editor_core::{AtRestEvidence, CheckEvidence, PiecesAnswer};

test_utils::f6_variants! {
    /// `CheckEvidence`'s arms, for the `Check/` rows.
    const CHECK_EVIDENCE: CheckEvidence = [
        Connectedness, NotAtRest, UnprovenCoincidence, Interference, CarriedInterference,
        CarriedCoincidence, AtRest, Unused,
    ];
}

test_utils::f6_variants! {
    /// `AtRestEvidence`'s arms, for the `Check/AtRest(…)` rows.
    const AT_REST_EVIDENCE: AtRestEvidence = [
        NoLane, AddedUndecided, Malformed, InsideArrival, NotGathered, CapReached, Carried,
    ];
}

test_utils::f6_variants! {
    /// `PiecesAnswer`'s arms, for the `Check/Connectedness(…)` rows.
    const PIECES_ANSWER: PiecesAnswer = [Assert, Change, Failing, Each, None];
}

test_utils::f6_variants! {
    /// `coincide::Recourse`'s arms, for the `Check/UnprovenCoincidence(…)`
    /// rows.
    const COINCIDENCE_RECOURSE: Recourse = [
        Mate, OneConstruction, OneVariable, Assert, Budget, ReadTheAxis, MemberBudget,
    ];
}

/// **Every arm of a finding's evidence has a row in [`check_findings`]**,
/// and so does every arm of the evidence it forwards and of the recourse
/// it words: a new one stops the roster compiling, and then reds here
/// until a row renders it.
#[test]
fn every_check_evidence_arm_has_a_row() {
    use test_utils::f6::variant_identifier;
    let rows = check_findings();
    let (mut evidence, mut at_rest, mut recourses, mut answers) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (_, finding) in &rows {
        evidence.push(variant_identifier(&finding.evidence));
        match &finding.evidence {
            CheckEvidence::AtRest { evidence } => {
                at_rest.push(variant_identifier(evidence));
                // Some arms arrive only across a seam.
                if let AtRestEvidence::Carried(row) = evidence {
                    at_rest.push(variant_identifier(&row.finding));
                }
            }
            CheckEvidence::UnprovenCoincidence { recourse, .. } => {
                recourses.push(variant_identifier(recourse));
            }
            CheckEvidence::Connectedness { answer, .. } => answers.push(variant_identifier(answer)),
            CheckEvidence::NotAtRest { .. }
            | CheckEvidence::Interference { .. }
            | CheckEvidence::CarriedInterference { .. }
            | CheckEvidence::CarriedCoincidence { .. }
            | CheckEvidence::Unused { .. } => {}
        }
    }
    let reports: Vec<String> = [
        ("CheckEvidence", CHECK_EVIDENCE.identifiers(), evidence),
        ("AtRestEvidence", AT_REST_EVIDENCE.identifiers(), at_rest),
        ("PiecesAnswer", PIECES_ANSWER.identifiers(), answers),
        (
            "coincide::Recourse",
            COINCIDENCE_RECOURSE.identifiers(),
            recourses,
        ),
    ]
    .iter()
    .filter_map(|(of, census, seen)| {
        let seen: Vec<&str> = seen.iter().map(String::as_str).collect();
        test_utils::census::set_difference(
            census,
            &seen,
            &format!("{of}'s arms and the check rows disagree"),
            "rendered by a row and not an arm of the census",
            "an arm with no row: give it one in `check_findings`",
        )
    })
    .collect();
    assert!(reports.is_empty(), "{}", reports.join("\n"));
}

/// The clauses a check finding opens with, each naming what it is about:
/// its check, its subject, and the part a carried one is of.
const OPENINGS: &[&str] = &[
    "check at-rest",
    "check connectedness",
    "check unproven-coincidence",
    "check unused",
    "body THE-TAG",
    "member 1 of body THE-TAG",
    "node THE-TAG",
    "at node THE-TAG",
    "instance THE-TAG",
    "read THE-TAG",
    "document THE-PART",
    // The product gather's own subject, in the refusal a finding forwards.
    "product",
];

/// `text` with each id read as a word: a part's document, which a finding
/// names by the id a person opens it by, and which the key check cannot
/// tell from an arena key; and the tag of a node no document says.
fn unnumbered(text: &str) -> String {
    text.split(' ')
        .map(|word| {
            let id = word.trim_end_matches(':');
            match id.len() {
                32 | 12 if !id.bytes().all(|b| b.is_ascii_hexdigit()) => word.to_owned(),
                32 => word.replace(id, "THE-PART"),
                12 => word.replace(id, "THE-TAG"),
                _ => word.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// **Every check finding's headline fits the window it is listed in**
/// (`check_headlines_over_the_corpus::overlong`, which measures real
/// documents' too) and has a refusal's shape: one recourse, no stage
/// prefix, no key. It holds none of what it stands
/// on: no margin, no census's reading, no replay's or budget's mechanics.
/// The whole, which the window folds away and a log prints, keeps the
/// shape and has no budget.
#[test]
fn every_check_finding_has_a_headline_within_its_budget() {
    use editor_core::Speaker;
    use test_utils::refusal::{BUDGET, problems};
    let mut found = Vec::new();
    for (name, finding) in check_findings() {
        let headline = finding.headline(Speaker::TAG).to_string();
        let whole = finding.to_string();
        let words = headline.split_whitespace().count();
        eprintln!("MEASURE {words} Check/{name}: {headline}");
        eprintln!("WHOLE {} {name}: {whole}", whole.split_whitespace().count());
        found.extend(crate::check_headlines_over_the_corpus::overlong(
            &name,
            &finding,
            Speaker::TAG,
        ));
        found.extend(problems(&name, &unnumbered(&headline), OPENINGS, false));
        for provenance in [
            "margin",
            "census",
            "symbol",
            "the door",
            "decided from values",
        ] {
            if headline.contains(provenance) {
                found.push(format!("{name}'s headline says {provenance:?}: {headline}"));
            }
        }
        let over = format!(" words, over {BUDGET}: ");
        found.extend(
            problems(&name, &unnumbered(&whole), OPENINGS, false)
                .into_iter()
                .filter(|problem| !problem.contains(&over)),
        );
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// **Two cells a reader is shown alike are said as two in the headline**:
/// a face and itself in another copy, whose names are one, as two copies'
/// of one body, and two bodies' caps that only an id parts, as one body's
/// and another's.
///
/// *Breaks if* the headline says one face lines up with itself.
#[test]
fn two_things_shown_alike_are_said_as_two() {
    let own = one_coincidence(Recourse::Assert, 7, 7);
    let headline = own.headline(editor_core::Speaker::TAG).to_string();
    assert!(
        headline.starts_with(
            "the end cap of one copy of node 000000000007 lines up with the end cap of another copy \
             of node 000000000007 "
        ),
        "{headline}"
    );
    let two = one_coincidence(Recourse::Assert, 7, 9)
        .headline(editor_core::Speaker::TAG)
        .to_string();
    assert!(
        two.starts_with(
            "the end cap of one node 000000000007 lines up with the end cap of another node \
             000000000009 "
        ),
        "two nodes shown alike are said as two: {two}"
    );
}

/// An unproven coincidence between the end caps of the nodes `a` and `b`,
/// read off two bodies.
fn one_coincidence(recourse: Recourse, a: u64, b: u64) -> editor_core::CheckFinding {
    use editor_core::coincide::{
        Construction, Map, NamedCell, NamedCoincidence, Origin, Residual, RowOrigin, Unreplayed,
    };
    let cap = |node| editor_core::StableName {
        kind: editor_core::EntityKind::Face,
        node: RecipeNodeId::new(0, tagged(node)),
        path: vec![editor_core::test_support::synthetic_cap(
            editor_core::CapEnd::End,
        )],
    };
    let read = |n| editor_core::VarId::new(0, tagged(n));
    let built = |node, maps| {
        Ok(Construction {
            origin: Origin::Minted(cap(node)),
            maps,
        })
    };
    editor_core::CheckFinding {
        check: editor_core::CheckId::UnprovenCoincidence,
        subject: editor_core::FindingSubject::Node(RecipeNodeId::new(0, tagged(4))),
        evidence: CheckEvidence::UnprovenCoincidence {
            row: Box::new(NamedCoincidence {
                cells: vec![
                    NamedCell::Entity {
                        input: read(7),
                        name: cap(a),
                    },
                    NamedCell::Entity {
                        input: read(8),
                        name: cap(b),
                    },
                ],
                relation: topo::Relation::SameOriented,
                site: topo::DecisionSite::PlaneLadder,
                margin: geom_core::MarginDiag::value(0.0),
                discharge: topo::Discharge::Numeric,
                origin: RowOrigin::Node,
            }),
            residual: Box::new(Residual {
                constructions: vec![
                    built(a, Vec::new()),
                    built(b, vec![Map::Mirror(RecipeNodeId::new(0, tagged(5)))]),
                ],
                replay: Unreplayed::Numeric,
                axes: None,
                untried: Vec::new(),
            }),
            recourse,
            restated: Vec::new(),
            quieting: None,
        },
        quiet: None,
    }
}

/// **No check finding advises lowering the tolerance.**
#[test]
fn no_check_finding_advises_a_lower_tolerance() {
    for (name, finding) in &check_findings() {
        let text = finding.to_string();
        // A member budget's recourse lowers a count, no tolerance.
        let lowers_a_count = matches!(
            finding.evidence,
            CheckEvidence::UnprovenCoincidence {
                recourse: Recourse::MemberBudget,
                ..
            }
        );
        assert_eq!(text.contains("lower"), lowers_a_count, "{name}: {text}");
    }
}

/// A shell's refusal, with no name for a face it says.
fn shell_refused(error: topo::ShellError<f64>) -> NodeErrorKind {
    NodeErrorKind::Shell {
        error: Box::new(error),
        site: Box::default(),
    }
}

/// A shell whose wall's fit reached a cap.
fn capped_shell() -> NodeErrorKind {
    let face = topo::FaceKey::default();
    shell_refused(topo::ShellError::Face {
        face,
        error: Box::new(topo::ReplaceFaceError::Fit {
            face,
            error: geom_brep::OffsetFitError::SeedOverCap {
                capped: geom_core::test_support::sample_capped_for_a_refusals_text(
                    geom_brep::offset_fit::OFFSET_FIT_SAMPLE_CAP,
                    1,
                    0,
                ),
                grid: (49, 49),
            },
        }),
    })
}

fn check_findings() -> Vec<(String, editor_core::CheckFinding)> {
    use editor_core::{CheckEvidence as E, CheckFinding, CheckId};
    use payloads::*;
    let copy = |n| editor_core::CopyRef {
        var: editor_core::VarId::new(0, tagged(n)),
        member: 0,
        node: editor_core::RecipeNodeId(editor_core::MintId::new(0, tagged(n))),
        through: None,
    };
    let interference = |overlap| editor_core::InterferenceFinding {
        a: copy(7),
        b: copy(8),
        evidence: Vec::new(),
        overlap,
        quiet: None,
        quiet_at: Vec::new(),
        quieting: None,
    };
    let finding = |check, evidence| CheckFinding {
        check,
        subject: editor_core::FindingSubject::Output {
            read: editor_core::VarId(RecipeNodeId::new(0, tagged(4)).0),
            member: Vec::new(),
        },
        evidence,
        quiet: None,
    };
    let read = |n| editor_core::VarId::new(0, tagged(n));
    let bounded = || {
        interference(editor_core::Overlap::Bounded {
            faces: vec![editor_core::FaceSite {
                copy: copy(7),
                face: editor_core::StableName {
                    kind: editor_core::EntityKind::Face,
                    node: RecipeNodeId::new(0, tagged(9)),
                    path: vec![editor_core::test_support::synthetic_cap(
                        editor_core::CapEnd::End,
                    )],
                },
            }],
        })
    };
    // Two faces of one operation's output: one it made, one of a piece it
    // left.
    let added_face = |cap| editor_core::FaceSite {
        copy: copy(7),
        face: editor_core::StableName {
            kind: editor_core::EntityKind::Face,
            node: RecipeNodeId::new(0, tagged(9)),
            path: vec![editor_core::test_support::synthetic_cap(cap)],
        },
    };
    let part = std::sync::Arc::new(editor_core::ProfileDoc::empty_derived(
        "a-part",
        geom_core::Tol::witness(),
    ));
    let route = || editor_core::Route {
        through: RecipeNodeId::new(0, tagged(6)),
        of: part.id(),
        via: Vec::new(),
    };
    let pin = editor_core::ContentPin::of_bytes(b"a part");
    let at_rest = |evidence| finding(CheckId::AtRest, E::AtRest { evidence });
    let cap_reached = |refusal: NodeErrorKind| {
        at_rest(AtRestEvidence::Carried(Box::new(
            editor_core::CarriedAtRestFinding {
                route: route(),
                pin,
                read: read(1),
                finding: AtRestEvidence::CapReached {
                    node: RecipeNodeId::new(0, tagged(5)),
                    capped: refusal.capped().expect("a cap was reached"),
                    refusal: refusal.into(),
                },
                held: part_held(),
            },
        )))
    };
    let inside_out = || topo::ValidationError::NegativeVolume {
        solid: topo::SolidKey::default(),
    };
    let undecided = || topo::ValidationError::CensusEscalated {
        a: null_face(),
        b: null_face(),
        cause: diag(),
    };
    use editor_core::coincide::Recourse as R;
    // Each kind of pose in its longest words: a face onto a face, and an
    // axis onto a pose another copy reads.
    let mated = |kind| {
        use editor_core::coincide::{MateEdit, MatePose};
        let face = |body, node| MatePose::Face {
            body: read(body),
            face: Box::new(editor_core::StableName {
                kind: editor_core::EntityKind::Face,
                node: RecipeNodeId::new(0, tagged(node)),
                path: vec![editor_core::test_support::synthetic_cap(
                    editor_core::CapEnd::End,
                )],
            }),
        };
        let plane = kind == editor_core::VarKind::Plane;
        R::Mate(Box::new(MateEdit {
            placement: RecipeNodeId::new(0, tagged(5)),
            copy: read(8),
            kind,
            on: face(6, 8),
            to: if plane {
                face(7, 7)
            } else {
                MatePose::Read(read(3))
            },
            sense: editor_core::MateSense::Same,
            reader: (!plane).then(|| read(7)),
            drops: Vec::new(),
        }))
    };
    vec![
        (
            "NotAtRest",
            finding(
                CheckId::Connectedness,
                E::NotAtRest {
                    errors: vec![inside_out(), inside_out()],
                },
            ),
        ),
        (
            "UnprovenCoincidence(OneConstruction)",
            one_coincidence(R::OneConstruction, 7, 7),
        ),
        (
            "UnprovenCoincidence(Mate, plane)",
            one_coincidence(mated(editor_core::VarKind::Plane), 7, 8),
        ),
        (
            "UnprovenCoincidence(Mate, axis)",
            one_coincidence(mated(editor_core::VarKind::Axis), 7, 8),
        ),
        (
            "UnprovenCoincidence(OneVariable)",
            one_coincidence(
                R::OneVariable {
                    from: read(2),
                    to: read(3),
                    to_named: false,
                },
                7,
                8,
            ),
        ),
        (
            "UnprovenCoincidence(Assert)",
            one_coincidence(R::Assert, 7, 8),
        ),
        (
            "UnprovenCoincidence(Budget)",
            one_coincidence(R::Budget, 7, 8),
        ),
        (
            "UnprovenCoincidence(ReadTheAxis)",
            one_coincidence(R::ReadTheAxis, 7, 8),
        ),
        (
            "UnprovenCoincidence(MemberBudget)",
            one_coincidence(R::MemberBudget, 7, 8),
        ),
        (
            "CarriedCoincidence",
            finding(
                CheckId::UnprovenCoincidence,
                E::CarriedCoincidence {
                    finding: Box::new(editor_core::CarriedCoincidence {
                        route: route(),
                        pin,
                        finding: one_coincidence(R::OneConstruction, 7, 8),
                        doc: editor_core::PinnedDoc::forged(std::sync::Arc::clone(&part)),
                    }),
                },
            ),
        ),
        (
            "CarriedInterference",
            finding(
                CheckId::AtRest,
                E::CarriedInterference {
                    finding: Box::new(editor_core::CarriedInterference {
                        route: route(),
                        pin,
                        read: read(1),
                        finding: bounded(),
                        doc: editor_core::PinnedDoc::forged(std::sync::Arc::clone(&part)),
                    }),
                },
            ),
        ),
        (
            "Interference(Added)",
            finding(
                CheckId::AtRest,
                E::Interference {
                    finding: Box::new(interference(editor_core::Overlap::Added {
                        added: added_face(editor_core::CapEnd::Start),
                        reached: added_face(editor_core::CapEnd::End),
                    })),
                },
            ),
        ),
        (
            "AtRest(AddedUndecided)",
            at_rest(AtRestEvidence::AddedUndecided {
                added: added_face(editor_core::CapEnd::Start),
                reached: added_face(editor_core::CapEnd::End),
            }),
        ),
        (
            "AtRest(NoLane)",
            at_rest(AtRestEvidence::NoLane(undecided())),
        ),
        (
            "AtRest(Malformed)",
            at_rest(AtRestEvidence::Malformed(inside_out())),
        ),
        (
            "AtRest(InsideArrival)",
            at_rest(AtRestEvidence::InsideArrival(undecided())),
        ),
        (
            "AtRest(NotGathered)",
            at_rest(AtRestEvidence::NotGathered(
                editor_core::ProductError::ProductInvalid {
                    findings: topo::NotFinished::for_tests(vec![inside_out()]),
                }
                .into(),
            )),
        ),
        ("AtRest(CapReached)", cap_reached(capped_shell())),
        (
            "AtRest(CapReached, in a part's part)",
            cap_reached(NodeErrorKind::Part {
                doc_ref: doc_ref(),
                fault: editor_core::PartFault::PartProductFailed {
                    held: part_held(),
                    node: RecipeNodeId::new(0, tagged(7)),
                    refusal: capped_shell().into(),
                },
            }),
        ),
        (
            "AtRest(Carried)",
            at_rest(AtRestEvidence::Carried(Box::new(
                editor_core::CarriedAtRestFinding {
                    route: route(),
                    pin,
                    read: read(1),
                    finding: AtRestEvidence::NoLane(undecided()),
                    held: part_held(),
                },
            ))),
        ),
        (
            "Unused",
            finding(
                CheckId::Unused,
                E::Unused {
                    named: vec![read(2)],
                },
            ),
        ),
        (
            "Connectedness(Failing)",
            finding(
                CheckId::Connectedness,
                E::Connectedness {
                    actual: 2,
                    expected: 1,
                    answer: editor_core::PiecesAnswer::Failing(RecipeNodeId::new(0, tagged(5))),
                },
            ),
        ),
        (
            "Connectedness",
            finding(
                CheckId::Connectedness,
                E::Connectedness {
                    actual: 2,
                    expected: 1,
                    answer: editor_core::PiecesAnswer::None,
                },
            ),
        ),
        (
            "Interference(bounded)",
            finding(
                CheckId::AtRest,
                E::Interference {
                    finding: Box::new(bounded()),
                },
            ),
        ),
        (
            "Interference(unlocalized)",
            finding(
                CheckId::AtRest,
                E::Interference {
                    finding: Box::new(interference(editor_core::Overlap::Unlocalized(
                        editor_core::Unlocalized::Lane,
                    ))),
                },
            ),
        ),
    ]
    .into_iter()
    .chain(real_counts())
    .map(|(n, f)| (n.to_owned(), f))
    .collect::<Vec<_>>()
}

/// The counts of pieces whose answer only the check mints, as real
/// documents report them: a count nothing states, one a plain number
/// fails, and one that fails at one member of the family it is over.
fn real_counts() -> [(&'static str, editor_core::CheckFinding); 3] {
    use crate::review_9816::{a_failing_count, found, one_of_three_in_two};
    use editor_core::{AssertionRelation, Formula, Operand};
    let first = |w: &crate::review_9816::W| {
        found(&w.doc)
            .into_iter()
            .next()
            .expect("the document has a count of pieces to report")
    };
    let (failing, ..) = a_failing_count("headline-count", |_| Formula::count(2));
    let (unsaid, _) = one_of_three_in_two();
    let (mut family, cut) = one_of_three_in_two();
    let every = crate::fixture::member_here(&family.doc, cut.into());
    family.assert_related(
        Operand::source(every),
        AssertionRelation::Equal,
        Formula::count(1),
    );
    [
        ("Connectedness(Assert)", first(&unsaid)),
        ("Connectedness(Change)", first(&failing)),
        ("Connectedness(Each)", first(&family)),
    ]
}

/// **Every detail a blend refusal is raised with fits its chain.** The
/// `UnsupportedChain`, `UnsupportedGeometry` and `BodyNotIntact` arms
/// each render a raise site's `detail` in front of
/// their recourse, and the rows above render one representative detail
/// apiece. So this reads every detail the blend module raises those arms
/// with — the second argument of each `unbuilt_chain`,
/// `unbuilt_geometry`, `unresolved`, `unwalked`,
/// `disagrees`, `scaffolding` and `degenerate` call in
/// `sweep/src/blend`, and the `detail:` of each of those arms built
/// directly, a literal or a `const` resolved in the same tree — and
/// renders each through the feature tree's chain, under both verbs.
/// A raise site added later is read the day it is written.
#[test]
fn every_blend_detail_renders_within_the_budget() {
    use sweep::blend::{BlendError as E, BlendKind, Breach};
    use topo::{EdgeKey, EntityId, FaceKey};
    let details = blend_details();
    let mut rows = Vec::new();
    for (helper, site, detail) in &details {
        let detail: &'static str = Box::leak(detail.clone().into_boxed_str());
        let at = EntityId::Face(FaceKey::default());
        let error = || match *helper {
            "unbuilt_chain" => E::UnsupportedChain {
                edge: EdgeKey::default(),
                detail,
            },
            "unbuilt_geometry" => E::UnsupportedGeometry { at, detail },
            "unresolved" => E::BodyNotIntact {
                at,
                breach: Breach::Unresolved,
                detail,
            },
            "unwalked" => E::BodyNotIntact {
                at,
                breach: Breach::Unwalked,
                detail,
            },
            "disagrees" => E::BodyNotIntact {
                at,
                breach: Breach::Disagrees,
                detail,
            },
            "scaffolding" => E::BodyNotIntact {
                at,
                breach: Breach::Scaffolding,
                detail,
            },
            // A stale key is `unresolved`, a pending surface `scaffolding`:
            // measured at the longer of the two.
            "surface_missed" => [Breach::Unresolved, Breach::Scaffolding]
                .into_iter()
                .map(|breach| E::BodyNotIntact { at, breach, detail })
                .max_by_key(|e| {
                    e.render(geom_brep::recourse::Reading::Build)
                        .split_whitespace()
                        .count()
                })
                .expect("two breaches"),
            other => panic!("no arm for {other}"),
        };
        for verb in [BlendKind::Fillet, BlendKind::Chamfer] {
            rows.push((
                format!("Blend/{helper}@{site}"),
                as_the_viewer_shows_it(NodeErrorKind::Blend {
                    verb,
                    error: error(),
                    site: Box::default(),
                }),
            ));
        }
    }
    // A reader that found nothing, or lost most of what it reads, would
    // pass vacuously: every helper is read, and the count holds its
    // floor — the sites the module raised when this floor was set. A
    // floor that a real removal crosses is lowered with it.
    for helper in [
        "unbuilt_chain",
        "unbuilt_geometry",
        "unresolved",
        "unwalked",
        "disagrees",
        "scaffolding",
    ] {
        assert!(
            details.iter().any(|(h, _, _)| *h == helper),
            "no `{helper}` detail was read from sweep/src/blend"
        );
    }
    assert!(
        details.len() >= BLEND_DETAIL_FLOOR,
        "{} blend details read, below the floor of {BLEND_DETAIL_FLOOR}",
        details.len()
    );
    // `BodyNotIntact` names the entity where the body did not hold
    // together: a corrupt body, whose report needs the key. Keyed by the
    // arm the detail is raised with, not by the row's name.
    let problems: Vec<String> = rows
        .iter()
        .zip(details.iter().flat_map(|d| [d, d]))
        .flat_map(|((name, text), (helper, _, _))| {
            eprintln!("MEASURE {} {name}: {text}", text.split_whitespace().count());
            let keyed = matches!(
                *helper,
                "unresolved"
                    | "unwalked"
                    | "disagrees"
                    | "scaffolding"
                    | "degenerate"
                    | "surface_missed"
            );
            test_utils::refusal::problems(name, text, &[], keyed)
        })
        .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// How many detail-carrying raise sites [`blend_details`] read from
/// `sweep/src/blend` when this floor was set.
const BLEND_DETAIL_FLOOR: usize = 187;

/// Every `(helper, file:line, detail)` the blend module raises a
/// detail-carrying refusal with, read from its source: each helper call,
/// and each of the helpers' arms built directly with a `detail:` field.
fn blend_details() -> Vec<(&'static str, String, String)> {
    use test_utils::source::{
        balanced_end, boundary_before, code_and_literals, code_only, crate_dir, line, rust_sources,
        top_level_split,
    };
    let dir = crate_dir(env!("CARGO_MANIFEST_DIR")).join("../sweep/src/blend");
    // Each file in two views, blanked in place so their bytes line up:
    // the code alone, where every bracket and comma is real, locates a
    // call and its arguments; the code with its literals reads them.
    let files: Vec<(std::path::PathBuf, String, String)> = rust_sources(&dir)
        .into_iter()
        .map(|p| {
            let text = std::fs::read_to_string(&p).expect("a blend source reads");
            let code = test_utils::source::blanked(code_only, "a blend source", &text);
            let view = test_utils::source::blanked(code_and_literals, "a blend source", &text);
            (p, code, view)
        })
        .collect();
    let constant = |name: &str| -> String {
        let decl = format!("const {name}: &str =");
        let found: Vec<String> = files
            .iter()
            .flat_map(|(_, code, view)| {
                test_utils::source::initializers(code, &decl)
                    .into_iter()
                    .map(|r| view[r].to_owned())
            })
            .collect();
        assert!(
            found.len() == 1,
            "`{name}` is declared {} times, not once",
            found.len()
        );
        decode(&found[0])
    };
    let mut out = Vec::new();
    for (path, code, view) in &files {
        for helper in [
            "unbuilt_chain",
            "unbuilt_geometry",
            "unresolved",
            "unwalked",
            "disagrees",
            "scaffolding",
            "degenerate",
            "surface_missed",
        ] {
            let call = format!("{helper}(");
            for (at, _) in code.match_indices(&call) {
                // A call, not the definition.
                if code[..at].ends_with("fn ") || !boundary_before(code, at) {
                    continue;
                }
                let open = at + helper.len();
                let close = balanced_end(code, open).expect("the call closes");
                let parts = top_level_split(&code[open + 1..close], ',');
                let detail = parts[1].start + open + 1..parts[1].end + open + 1;
                let arg = view[detail].trim();
                let site = format!(
                    "{}:{}",
                    path.file_name().unwrap().to_string_lossy(),
                    line(code, at)
                );
                let detail = if arg.starts_with('"') {
                    decode(arg)
                } else {
                    constant(arg)
                };
                out.push((helper, site, detail));
            }
        }
        // An arm built directly rather than through its helper, with its
        // detail as a field: `BlendError::BodyNotIntact { at, detail: … }`.
        // A pattern (`{ .. }`, `{ detail, .. }`) or the helper's own
        // shorthand (`{ at, detail }`) states no `detail:` field and is
        // not a raise site. A direct `BodyNotIntact` is rendered as its
        // longest breach, so its detail is measured at the worst case.
        for (arm, helper) in [
            ("UnsupportedChain", "unbuilt_chain"),
            ("UnsupportedGeometry", "unbuilt_geometry"),
            ("BodyNotIntact", longest_breach()),
        ] {
            let needle = format!("{arm} {{");
            for (at, _) in code.match_indices(&needle) {
                // A path to the arm, not the enum's own declaration.
                if !(code[..at].ends_with("BlendError::") || code[..at].ends_with("Self::")) {
                    continue;
                }
                let open = at + arm.len() + 1;
                let close = balanced_end(code, open).expect("the braces close");
                for field in top_level_split(&code[open + 1..close], ',') {
                    let field = field.start + open + 1..field.end + open + 1;
                    let text = &code[field.clone()];
                    if !text.trim_start().starts_with("detail:") {
                        continue;
                    }
                    let value_at = field.start + text.find("detail:").unwrap() + "detail:".len();
                    let arg = view[value_at..field.end].trim();
                    let site = format!(
                        "{}:{}",
                        path.file_name().unwrap().to_string_lossy(),
                        line(code, at)
                    );
                    let detail = if arg.starts_with('"') {
                        decode(arg)
                    } else {
                        constant(arg)
                    };
                    out.push((helper, site, detail));
                }
            }
        }
    }
    out
}

/// The helper of the breach whose `BodyNotIntact` rendering is longest,
/// measured rather than assumed, so a kind added or reworded moves it.
/// The match is exhaustive: a new kind does not compile here until it
/// is named, and then belongs in the list.
fn longest_breach() -> &'static str {
    use sweep::blend::{BlendError, Breach};
    let helper = |breach| match breach {
        Breach::Unresolved => "unresolved",
        Breach::Unwalked => "unwalked",
        Breach::Disagrees => "disagrees",
        Breach::Scaffolding => "scaffolding",
    };
    let at = topo::EntityId::Face(topo::FaceKey::default());
    [
        Breach::Unresolved,
        Breach::Unwalked,
        Breach::Disagrees,
        Breach::Scaffolding,
    ]
    .into_iter()
    .max_by_key(|&breach| {
        let detail = "";
        BlendError::BodyNotIntact { at, breach, detail }
            .render(geom_brep::recourse::Reading::Build)
            .split_whitespace()
            .count()
    })
    .map(helper)
    .expect("a breach to measure")
}

/// A plain Rust string literal's value: `\`-newline continuations and
/// `\"` decoded, anything else refused rather than guessed.
fn decode(literal: &str) -> String {
    let inner = test_utils::source::plain_string_literal(literal)
        .unwrap_or_else(|| panic!("not a plain string literal: {literal}"));
    let mut out = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\n') => {
                while chars.peek().is_some_and(|c| c.is_whitespace()) {
                    chars.next();
                }
            }
            Some('"') => out.push('"'),
            other => panic!("an escape this reader does not decode: \\{other:?} in {literal}"),
        }
    }
    out
}

/// **The part's nodes as the pinned part holds them**: every node a
/// corpus part fault names, by tag, held as an extrude of one part
/// document, so the part's sentence MENTIONS them. With an empty hold
/// every node is words (`node <tag>`) and a law row over the corpus
/// (`no_node_refusal_spells_a_mention_into_its_words`) would have no
/// mention to find flattened.
fn part_held() -> std::sync::Arc<editor_core::HeldNodes> {
    std::sync::Arc::new(editor_core::HeldNodes::of_nodes(
        editor_core::DocumentId::derive("refusal-concision-part"),
        (1..=16).map(|n| {
            editor_core::test_support::spoken(RecipeNodeId::new(0, tagged(n)), Some("Extrude"))
        }),
    ))
}
