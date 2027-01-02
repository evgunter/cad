//! **The frame loop's decisions, replayed.**
//!
//! Three rules used to live inside `app`-gated code that no test can
//! execute: when a batch clears the status line, when the id pass is
//! asked, and when the two picking paths are reported as disagreeing.
//! A fourth — the rebuild-on-stale loop — was written at its one
//! consumer and retried forever when a build refused. Each is a value
//! now, and each is driven here the way the frame loop drives it.
//!
//! The rows that could not exist before are the point: every one of
//! these is a rule whose failure is silent in a running application.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use crate::common::plate_index;
use test_utils::refusal::tagged;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use common::asm;
use pncad::document::NodeStanding;
use pncad::document::{
    CheckEvidence, CheckFinding, CheckId, ChecksReport, Doc, DocumentId, Formula, Node,
    ProductError, ProfileProgram, RecipeNodeId, SlotId, SpokenNode, VarName,
};
use pncad::geom_core::{Point3, Tol};
use pncad::prelude::{EntityKind, StableName};
use pncad::quantity::{M, MM};
use pncad::select::{HitTestError, NodePickError, UnnamedEntity};
use viewer::camera::{Camera, CameraOp};
use viewer::display::{AdmissionFault, DisplayFault, DisplayView, PruneReport, Withdrawn};
use viewer::evalseam::{
    FitService, IndexDone, IndexRequest, IndexService, InlineFitter, InlineIndexer, MemoReport,
};
use viewer::frame::{self, RankedVerdict, StartupNotice, StatusUpdate};
use viewer::generation::Generation;
use viewer::idpass::{self, IdQueryLog, IdStep, IdSubject};
use viewer::input::{self, InputMap, ViewportSize};
use viewer::pickcache::{self, CacheStep, IndexLanding, IndexSeam, PickCache};
use viewer::pickindex::{self, IdMap, PatchNameFault, PictureKey};
use viewer::platform;
use viewer::prefs::{Absent, Notice, Prefs, PrefsError, PrefsStore};
use viewer::props::SlotValue;
use viewer::scene::{self, DisplayTolerance, FittedDelta, PLATE_EXTENT};
use viewer::session::{
    AtRestBadge, DocSession, FaceSelection, Hovered, Outstanding, Refusal, Selection, SessionOp,
    Step,
};

/// The badge's count over a document that asks nothing.
const NO_REQUIREMENT: frame::RequirementCount = frame::RequirementCount {
    broken: 0,
    undecided: 0,
    pending: 0,
};

/// An empty document and its evaluation: the landed pair a door that
/// says its names within an evaluation is handed where nothing is drawn.
fn empty_landed(
    name: &str,
) -> (
    Doc<pncad::document::ProfileProgram>,
    pncad::document::Evaluation<f64>,
) {
    let doc = Doc::empty_derived(name, Tol::witness());
    let evaluation = editor_core::test_support::evaluate(
        &doc,
        None,
        &pncad::document::CancelToken::new(),
        &pncad::document::EvalOptions::default(),
        Tol::witness(),
    );
    (doc, evaluation)
}

fn plate_session(tol: Tol) -> (DocSession, RecipeNodeId) {
    let (doc, extrude) = scene::plate_with_hole(tol).expect("the plate authors");
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    (session, extrude)
}

// --- the status-line policy ----------------------------------------

#[test]
fn a_hover_only_batch_leaves_the_status_line_alone() {
    // The defect this rule exists for: the pointer drifting over the
    // viewport wiped the ratified expression-driven affordance, because
    // a hover makes the batch non-empty on every frame it changes what
    // the cursor is over.
    let hover_only = [SessionOp::Hover(None)];
    assert_eq!(
        frame::frame_status_untargeted(&[], &hover_only, None),
        RankedVerdict::Keep,
        "a hover is not an action on the document"
    );
    assert_eq!(
        frame::frame_status_untargeted(&[], &[], None),
        RankedVerdict::Keep,
        "and neither is a frame with no operations at all"
    );
}

#[test]
fn a_clean_action_clears_and_a_refusal_shows_even_from_a_hover_batch() {
    let acted = [SessionOp::Select(Selection::None)];
    assert_eq!(
        frame::frame_status_untargeted(&[], &acted, None),
        RankedVerdict::Clear
    );

    // A refusal always reaches the line, whatever the batch was: a
    // hover cannot refuse today, and silence would be the wrong answer
    // if one ever did.
    let refusal = viewer::session::Refusal::NothingToDo {
        direction: viewer::session::Step::Undo,
    };
    let shown = frame::frame_status_untargeted(&[], &[SessionOp::Hover(None)], Some(&refusal));
    assert_eq!(
        shown,
        RankedVerdict::Show(frame::Message::new(
            frame::Subject::Document,
            refusal.to_string(),
            frame::Retold::Again,
        )),
        "the document's answer to the act is about the document"
    );
    assert!(!refusal.to_string().is_empty());
}

/// **A tool's notice is not erased by the batch that carried its own
/// pick** — the composition seam, as the rule that closes it.
///
/// The defect this row exists for: the blend tool declines a pick on a
/// second body and says so, but the declined click is still a `Select`
/// that the session performs cleanly. The batch's own verdict is an
/// acting op and no refusal, `Clear`, and the explanation is wiped in
/// the same frame it was written — net effect, the selection jumps to
/// another body and the sentence saying why it did not join the blend
/// is shown for zero frames.
///
/// Both halves are asserted, because the first is what makes the
/// second necessary rather than decorative.
#[test]
fn a_tool_notice_survives_the_batch_that_carried_its_own_pick() {
    use viewer::blend::BlendEvent;
    use viewer::nodes::DrawnBody;
    use viewer::tools::ToolNotice;

    let declined = [SessionOp::Select(Selection::None)];
    // Both notices through the door the frame loop uses, so each
    // carries the answer its event arm gives rather than a second
    // spelling of it.
    let target = DrawnBody::new(RecipeNodeId::new(0, tagged(3)), 0);
    let notice = frame::tool_notice(
        &ToolNotice::Blend(BlendEvent::OtherTarget {
            held: target,
            picked: an_edge_of(RecipeNodeId::new(0, tagged(5))),
        }),
        None,
    );

    // The batch alone, with the notice left out: the frame acted,
    // nothing refused, so the line is cleared. This is the seam.
    assert_eq!(
        frame::frame_status_untargeted(&[], &declined, None),
        RankedVerdict::Clear,
        "a declined pick still performs cleanly, so the batch alone clears"
    );

    // The frame policy: the notice is what the line shows.
    assert_eq!(
        frame::frame_status_untargeted(std::slice::from_ref(&notice), &declined, None),
        RankedVerdict::Show(notice.clone())
    );

    // A refusal outranks it — the answer to what the user asked the
    // DOCUMENT for is the louder of the two.
    let refusal = Refusal::NothingToDo {
        direction: Step::Undo,
    };
    assert_eq!(
        frame::frame_status_untargeted(std::slice::from_ref(&notice), &declined, Some(&refusal)),
        RankedVerdict::Show(frame::Message::new(
            frame::Subject::Document,
            refusal.to_string(),
            frame::Retold::Again,
        ))
    );

    // SEVERAL notices in one frame are all shown, joined. Assigning
    // `status` from each in turn keeps the last and loses the rest,
    // which is the keep-last defect the batch policy already exists to
    // stop for refusals.
    let second = frame::tool_notice(
        &ToolNotice::Blend(BlendEvent::TargetLost {
            target,
            node: pncad::document::SpokenNode::absent(target.node()),
            edges: 6,
        }),
        None,
    );
    let both = frame::frame_status_untargeted(&[notice.clone(), second.clone()], &declined, None);
    let RankedVerdict::Show(line) = &both else {
        panic!("two notices are shown, got {both:?}");
    };
    assert!(
        line.text().contains(&notice.text()) && line.text().contains(&second.text()),
        "{line}"
    );
    assert_eq!(
        line.text(),
        [notice.text(), second.text()].join(frame::NOTICE_SEPARATOR)
    );
    assert_eq!(
        line.subject(),
        frame::Subject::Document,
        "notices that agree on a subject are joined under it, so the \
         joined line still knows what retires it"
    );
}

/// **A joined line splits back into the notices it was made from.**
///
/// The defect: `frame_status` joined notices with `"; "` and a notice
/// is free to write `"; "` inside its own sentence, so at two notices
/// a reader met a separator that might be a boundary and might be the
/// notice talking. Unfalsifiable at one notice, wrong at two.
///
/// Both texts here are real notices' own renderings, not
/// prose written for the row: a preferences file naming a theme nobody
/// registered is told so in a sentence that writes a `LIST_SEPARATOR`,
/// and `NotShown` writes an em-dash.
/// Under the old spelling the first alone makes this split return
/// three pieces where two went in.
///
/// Asserted as the SPLIT and not as a separator count: a count is the
/// weaker half of the same claim, and `Withdrawal`'s own row already
/// says why a count passes over text that reads as one item too many.
#[test]
fn a_joined_line_splits_back_into_the_notices_it_was_made_from() {
    let (prefs, _) = Prefs::from_toml("[appearance]\ntheme = \"aurora\"\n").expect("parses");
    let (_, unknown) = prefs.resolve_theme();
    let nests = frame::Message::new(
        frame::Subject::Document,
        unknown.expect("no such theme").to_string(),
        frame::Retold::Again,
    );
    let dashes = frame::Message::new(
        frame::Subject::Document,
        AdmissionFault::NotShown {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(3))).into(),
            space: Box::new(spoken_space(9)),
        }
        .to_string(),
        frame::Retold::Again,
    );
    assert!(
        nests.text().contains(frame::LIST_SEPARATOR),
        "the row is about a notice that carries the within-a-notice \
         mark; this one no longer does, so it proves nothing: {nests}"
    );

    let RankedVerdict::Show(line) = frame::frame_status_untargeted(
        &[nests.clone(), dashes.clone()],
        &[SessionOp::Select(Selection::None)],
        None,
    ) else {
        panic!("two notices are shown");
    };
    assert_eq!(
        line.text()
            .split(frame::NOTICE_SEPARATOR)
            .collect::<Vec<_>>(),
        vec![nests.text(), dashes.text()],
        "the boundary between two notices is legible as a boundary and \
         as nothing else, whatever either notice's own sentence says"
    );
}

/// **A notice cannot be constructed carrying the boundary mark.**
///
/// The rule above is a claim about every string any producer will
/// ever hand `Message`, which no signature carries — so the only door
/// enforces it, and this is the row that goes red if it stops.
///
/// The door rewrites rather than refuses because it is reachable from
/// the keyboard: `delta_not_a_number` echoes what was typed into the
/// δ field, so a pasted bullet must not be able to take the
/// application down. That path is asserted here too, through its own
/// door, because it is the one that makes the choice necessary.
#[test]
fn a_notice_cannot_carry_the_boundary_mark() {
    let asked = frame::Message::new(
        frame::Subject::Document,
        "one \u{2022} two",
        frame::Retold::Again,
    );
    assert!(
        !asked.text().contains(frame::NOTICE_MARK),
        "the door takes the boundary mark out: {asked}"
    );

    let pasted = "1 \u{2022} 2".parse::<f64>().expect_err("not a number");
    let typed = frame::delta_not_a_number("1 \u{2022} 2", &pasted);
    assert!(
        !typed.text().contains(frame::NOTICE_MARK),
        "a bullet pasted into the δ field reaches a notice verbatim: {typed}"
    );

    let RankedVerdict::Show(line) = frame::frame_status_untargeted(
        &[asked.clone(), typed.clone()],
        &[SessionOp::Select(Selection::None)],
        None,
    ) else {
        panic!("two notices are shown");
    };
    assert_eq!(
        line.text().split(frame::NOTICE_SEPARATOR).count(),
        2,
        "a notice that asked for the mark still cannot forge a boundary: {line}"
    );
}

/// **The two marks are two marks**, which is the whole of the rule.
///
/// `Message::new` derives what it rewrites a boundary mark to from
/// `LIST_SEPARATOR`, so an all-whitespace list separator would make
/// `str::replace` insert between every character of every notice.
/// Nothing else in the crate would notice.
#[test]
fn the_boundary_mark_belongs_to_the_boundary_alone() {
    assert_eq!(
        frame::NOTICE_SEPARATOR.matches(frame::NOTICE_MARK).count(),
        1,
        "the separator carries the mark it is named for, once"
    );
    assert!(
        !frame::LIST_SEPARATOR.contains(frame::NOTICE_MARK),
        "a notice's own list mark is not a boundary"
    );
    assert!(
        !frame::LIST_SEPARATOR.trim().is_empty(),
        "what the door rewrites a boundary mark TO has to be a mark"
    );
}

/// Each admission fault's position in the vocabulary, as an
/// exhaustive match — the census's oracle, and `path_authoring`'s
/// `ordinal` shape ported to a payload-carrying enum.
///
/// **A fault added to `AdmissionFault` takes a number BEFORE
/// `NotShown`'s, and `NotShown` keeps the last one.** The row below
/// reads the vocabulary's size off `NotShown` — it has no other way to
/// know it — so a fault numbered past it would be a fault the census
/// never renders. Renumbering the arms is free; the obligation is only
/// that `NotShown` ends them.
fn cause_ordinal(cause: &AdmissionFault) -> usize {
    match cause {
        AdmissionFault::NoSuchNode { .. } => 0,
        AdmissionFault::DrawsNothing { .. } => 1,
        AdmissionFault::NotASpace { .. } => 2,
        AdmissionFault::NotDrawn { .. } => 3,
        AdmissionFault::InTheWorld { .. } => 4,
        AdmissionFault::NotEvaluated { .. } => 5,
        AdmissionFault::DrawnOnAFrame { .. } => 6,
        AdmissionFault::DrawnInSpaces(_) => 7,
        AdmissionFault::NoSpace { .. } => 8,
        AdmissionFault::Stranded { .. } => 9,
        AdmissionFault::MovedSpace { .. } => 10,
        AdmissionFault::NoSuchSpace { .. } => 11,
        AdmissionFault::NotShown { .. } => 12,
    }
}

/// A space no document holds, by its tagged id: `the space <id>`.
fn spoken_space(tag: u64) -> viewer::spaces::Stands {
    let doc = pncad::document::ProfileDoc::empty(
        pncad::document::DocumentId::derive("frame-policy-spaces"),
        pncad::geom_core::Tol::witness(),
    );
    viewer::spaces::Stands::at(&doc, pncad::document::VarId::new(0, tagged(tag)))
}

/// One of each admission fault.
fn every_cause() -> Vec<AdmissionFault> {
    vec![
        AdmissionFault::NoSuchNode {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(4))).into(),
        },
        AdmissionFault::DrawsNothing {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(5))).into(),
        },
        AdmissionFault::NotASpace {
            space: Box::new(spoken_space(19)),
        },
        AdmissionFault::NotDrawn {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(20))).into(),
        },
        AdmissionFault::InTheWorld {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(6))).into(),
        },
        AdmissionFault::NotEvaluated {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(7))).into(),
        },
        AdmissionFault::DrawnOnAFrame {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(21))).into(),
            into: Some(Box::new(spoken_space(25))),
        },
        AdmissionFault::DrawnInSpaces(viewer::world::InSpaces {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(22))).into(),
            spaces: vec![spoken_space(23), spoken_space(24)],
        }),
        AdmissionFault::NoSpace {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(8))).into(),
        },
        AdmissionFault::Stranded {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(26))).into(),
        },
        AdmissionFault::MovedSpace {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(9))).into(),
            into: Box::new(spoken_space(10)),
        },
        AdmissionFault::NoSuchSpace {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(15))).into(),
            space: Box::new(spoken_space(16)),
        },
        AdmissionFault::NotShown {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(17))).into(),
            space: Box::new(spoken_space(18)),
        },
    ]
}

/// **No cause a withdrawal can carry writes the mark its causes are
/// joined on.**
///
/// `Display for Withdrawal` joins a withdrawal's causes flat with
/// `LIST_SEPARATOR`, so a cause whose own sentence writes one reads as
/// an item more than it is — the ambiguity-at-two the notice level
/// answered with a mark of its own. One level in there is no mark left
/// to take: every remaining candidate is punctuation a sentence is
/// entitled to, and a door that rewrote it would show a reader words
/// its author did not write.
///
/// What is held instead is the POPULATION. The admission tests answer
/// `AdmissionFault` and `Withdrawn::cause` stores what they answer, so
/// the sentences this claim ranges over are exactly these arms' — the
/// compiler's census, `cause_ordinal` being exhaustive and the
/// ordinals having to run from 0 with no hole, one ordinal per sentence
/// where an arm chooses its sentence by a guard (`MovedSpace`'s two) —
/// and this row is the
/// claim over it. Over the whole of `DisplayFault` it would rest on which
/// faults a prune happens to raise, which is not something a reader of
/// either type could see.
#[test]
fn a_withdrawn_cause_never_carries_the_list_mark() {
    let covered: std::collections::BTreeSet<usize> =
        every_cause().iter().map(cause_ordinal).collect();
    let contiguous: std::collections::BTreeSet<usize> = (0..covered.len()).collect();
    assert_eq!(
        covered, contiguous,
        "the causes covered here leave a hole: every ordinal from 0 needs a sample",
    );
    assert_eq!(
        covered.len(),
        cause_ordinal(&AdmissionFault::NotShown {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(1))).into(),
            space: Box::new(spoken_space(2)),
        }) + 1,
        "the vocabulary is bigger than this row covers — see `cause_ordinal`'s obligation",
    );

    for cause in every_cause() {
        let sentence = cause.to_string();
        // The subject's kind is the spoken node's to say (a frame's root
        // may be a `Place`), so no sentence writes "instance" itself.
        assert!(
            !sentence.to_lowercase().contains("instance"),
            "a cause names its subject's kind through the spoken node, not \
             its own words: {sentence}"
        );
        assert!(
            !sentence.contains(frame::LIST_SEPARATOR),
            "a cause that writes the list mark nests inside the join that \
             uses it, and the withdrawal reads as one cause more than it \
             has: {sentence}"
        );
    }
}

/// **"Not evaluated yet" ranks with the gesture-order faults, below a
/// real failure** (`Refusal::rank`): it is a wait on a landing, not a
/// decision about what the user tried, so a batch that meets both keeps
/// the decision.
#[test]
fn a_space_not_known_yet_ranks_below_a_space_that_refuses() {
    let admission = |fault| Refusal::Display(DisplayFault::Admission(fault));
    let waiting = admission(AdmissionFault::NotEvaluated {
        node: SpokenNode::absent(RecipeNodeId::new(0, tagged(1))).into(),
    });
    let refused = admission(AdmissionFault::InTheWorld {
        node: SpokenNode::absent(RecipeNodeId::new(0, tagged(2))).into(),
    });
    assert!(waiting.rank() > refused.rank());
    let kept = Refusal::preferred(Some(waiting), refused);
    assert!(
        matches!(
            kept,
            Some(Refusal::Display(DisplayFault::Admission(
                AdmissionFault::InTheWorld { .. }
            )))
        ),
        "the real failure replaces the wait: {kept:?}"
    );
}

/// **A withdrawal's cause list splits back into the causes it joined.**
///
/// The row above is the claim about each sentence; this is the claim
/// about the join, driven through the one public door from a report to
/// its notices. Every cause the type admits is in this one withdrawal,
/// so the split is over the whole population rather than over a pair
/// chosen for the row.
///
/// The preamble is taken off at its own mark — the em-dash
/// `Display for Withdrawal` writes once, before the first cause — and
/// what is left is the list. A cause's own sentence may carry an
/// em-dash and two of these do; `split_once` takes the first, which is
/// the preamble's, and that is why the em-dash was never the boundary
/// the notice level had to move off.
#[test]
fn a_withdrawals_cause_list_splits_back_into_its_causes() {
    let causes = every_cause();
    let report = PruneReport {
        superseded: causes
            .iter()
            .enumerate()
            .map(|(seat, cause)| Withdrawn {
                held: viewer::display::Held::Node(RecipeNodeId::new(0, tagged(seat as u64 + 20))),
                cause: cause.clone(),
            })
            .collect(),
        ..PruneReport::default()
    };
    let withdrawal = frame::Withdrawal::all(&report)
        .next()
        .expect("a report with superseded placements words them");
    let sentence = withdrawal.to_string();
    let (preamble, list) = sentence
        .split_once(" \u{2014} ")
        .expect("the preamble is followed by the causes");
    assert!(
        preamble.contains(&causes.len().to_string()),
        "the preamble counts what it introduces: {preamble}"
    );
    assert_eq!(
        list.split(frame::LIST_SEPARATOR).collect::<Vec<_>>(),
        causes
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        "the join is invertible: each piece is one cause's own rendering, \
         whole, and there are as many pieces as there were causes"
    );
}

/// **A startup line carrying two notices splits back into those two.**
///
/// The live case and not a constructed one: a preferences file naming
/// a theme the registry does not hold AND an input preset it does not
/// hold parses cleanly, both names resolve to `None`, and both arms
/// report — which `prefs`'s module docs call the ordinary recovery.
/// Both arms write a `frame::LIST_SEPARATOR` inside one sentence, so a
/// flat join on that mark made a two-notice line read as four items.
///
/// The boundary is `frame::NOTICE_SEPARATOR` because these are several
/// notices, not the items of a list ONE notice carries: nothing counts
/// them and no preamble introduces them.
#[test]
fn a_startup_line_splits_back_into_the_preferences_notices_it_was_made_from() {
    let (prefs, parsed) =
        Prefs::from_toml("[appearance]\ntheme = \"aurora\"\n\n[keys]\npreset = \"modal\"\n")
            .expect("a file this well-formed parses");
    assert!(
        parsed.is_empty(),
        "the file is understood; what is unknown is the two NAMES: {parsed:?}"
    );
    let (_, theme_notice) = prefs.resolve_theme();
    let (_, keys_notice) = prefs.resolve_keys();
    let resolved: Vec<StartupNotice> = [theme_notice, keys_notice]
        .into_iter()
        .flatten()
        .map(StartupNotice::Preferences)
        .collect();
    let notices: Vec<String> = resolved.iter().map(ToString::to_string).collect();
    assert_eq!(
        notices.len(),
        2,
        "two unknown names are two notices: {notices:?}"
    );
    assert!(
        notices
            .iter()
            .all(|notice| notice.contains(frame::LIST_SEPARATOR)),
        "and each of them writes the list mark inside its own sentence, \
         which is what a flat join on that mark cannot survive: {notices:?}"
    );

    let line = frame::startup_notices(&resolved).expect("two notices are news");
    assert_eq!(
        line.text()
            .split(frame::NOTICE_SEPARATOR)
            .collect::<Vec<_>>(),
        notices.iter().map(String::as_str).collect::<Vec<_>>(),
        "the join is invertible: each piece is one notice's own rendering, \
         whole, and there are as many pieces as there were notices"
    );
}

/// **The mark cannot be held by any claim about the sentences here,
/// because a preferences notice echoes text out of the user's file.**
///
/// A TOML quoted key may hold anything, [`prefs::Notice::UnknownKey`]
/// prints it back, and so a preferences notice can carry any character
/// a boundary might be spelled with — the bullet included. What holds
/// the line is `frame::Message::new`, which rewrites the boundary mark
/// out of every text that reaches it, and that is why the startup path
/// builds one message per notice rather than one string.
#[test]
fn a_startup_notice_echoing_a_key_that_holds_the_boundary_mark_still_splits_back() {
    let key = format!("a{}b", frame::NOTICE_MARK);
    let (_, parsed) = Prefs::from_toml(&format!("\"{key}\" = 1\n\"{key}2\" = 1\n"))
        .expect("a quoted key is well-formed TOML");
    let parsed: Vec<StartupNotice> = parsed.into_iter().map(StartupNotice::Preferences).collect();
    let notices: Vec<String> = parsed.iter().map(ToString::to_string).collect();
    assert_eq!(notices.len(), 2, "two unknown keys are two notices");
    assert!(
        notices
            .iter()
            .all(|notice| notice.contains(frame::NOTICE_MARK)),
        "each echoes the user's key, boundary mark and all: {notices:?}"
    );

    let line = frame::startup_notices(&parsed).expect("two notices are news");
    assert_eq!(
        line.text().matches(frame::NOTICE_SEPARATOR).count(),
        1,
        "one boundary in a line of two notices, whatever the file said: {}",
        line.text()
    );
}

/// **The startup arms that are not a `prefs::Notice`, word for word
/// through the door.** The split-back rows compare against each
/// notice's own rendering, so they cannot see a sentence change; these
/// can, the launch directory's above all, whose words live in
/// `frame::StartupNotice`'s `Display` and nowhere else.
#[test]
fn each_non_notice_startup_arm_reaches_the_line_in_its_own_words() {
    for (notice, said) in [
        (
            StartupNotice::PrefsUnparsed(PrefsError::NotATable),
            "preferences must be a TOML table",
        ),
        (
            StartupNotice::PrefsUnread(viewer::prefs::StoreError {
                doing: "read",
                because: "permission denied".to_owned(),
            }),
            "preferences: could not read (permission denied)",
        ),
        (
            StartupNotice::LaunchDirUnreadable(std::io::Error::other("no such directory")),
            "launch directory unreadable (no such directory); a file dialog opens where \
             its backend chooses until one is used",
        ),
    ] {
        let line = frame::startup_notices(&[notice]).expect("a notice at startup is news");
        assert_eq!(
            line.text(),
            said,
            "the arm's sentence, unchanged by the door"
        );
        assert_eq!(
            line.subject(),
            frame::Subject::Preferences,
            "startup news is filed under preferences: {said}"
        );
        assert_eq!(
            line.retold(),
            frame::Retold::Never,
            "nothing promises the next launch says it again: {said}"
        );
    }
}

/// **Every subject this unit assigned, pinned.**
///
/// The reason this row exists: a subject chosen inside an `app`-gated
/// draw path is unfalsifiable — the reviewer of this unit changed the
/// projection writer's subject from `Camera` to `Preferences` and the
/// whole suite stayed green, because the paint in question is a
/// `ViewerBehavior` method and nothing headless can execute one. The
/// doors moved that decision into `frame`; this is what makes moving
/// it worth anything.
///
/// One assertion per door, so a flipped subject reds exactly the line
/// that names it.
#[test]
fn every_writer_this_unit_assigned_carries_the_subject_its_door_states() {
    let (cursor, pick) = (empty_landed("cursor"), empty_landed("pick"));
    let camera = Camera::framing(Some(scene::plate_bounds()), 16.0 / 9.0).expect("a plate frames");
    let projection = camera
        .view_projection(0.0)
        .expect_err("a zero aspect has no projection");
    let disagreement = idpass::Disagreement {
        from_gpu: idpass::IdAnswer::Refused(PatchNameFault::Nothing),
        from_ray: Vec::new(),
    };
    assert_eq!(
        disagreement.notice((&cursor.0, &cursor.1)).subject(),
        frame::Subject::Cursor,
        "what the two picking paths said is about THIS cursor"
    );

    let delta = DisplayTolerance::new(0.0).expect_err("zero is not a δ");
    for (message, what) in [
        (frame::delta_refusal(&delta), "a δ the display refused"),
        (
            frame::unindexed_refusal(&pickcache::NotIndexed::Building),
            "a pick against an index still building",
        ),
        (
            frame::delta_not_a_number("2,5", &"2,5".parse::<f64>().expect_err("not a number")),
            "a δ field holding something that is not a number",
        ),
    ] {
        assert_eq!(
            message.subject(),
            frame::Subject::Display,
            "{what} is about the picture drawn from the document"
        );
    }

    assert_eq!(
        frame::store_refusal(&viewer::prefs::StoreError {
            doing: "write",
            because: "read-only file system".to_owned(),
        })
        .subject(),
        frame::Subject::Preferences,
        "a preferences file that could not be written is about that file"
    );
    let startup = frame::startup_notices(&[StartupNotice::Preferences(Notice::UnknownKey(
        "x".to_owned(),
    ))])
    .expect("a notice at startup is news");
    assert_eq!(startup.subject(), frame::Subject::Preferences);
    assert_eq!(
        frame::startup_notices(&[]),
        None,
        "and a file with nothing to say says nothing"
    );

    for (message, what) in [
        (
            frame::pick_refusal(
                &pickindex::PickError::Camera(projection),
                (&pick.0, &pick.1),
            ),
            "a cursor action the pick index refused",
        ),
        (
            frame::tool_news(
                &viewer::tools::ToolKind::Blend.refuses(&"the held edges are on another body"),
            ),
            "what a tool has to say",
        ),
    ] {
        assert_eq!(
            message.subject(),
            frame::Subject::Document,
            "{what} answers an act aimed at the document"
        );
    }
}

/// **Both axes, stated independently.**
///
/// The ruling this row exists for: whether a fact is a badge or a line
/// message is decided by whether it is a read of held state or the
/// outcome of something that happened, and its subject is decided by
/// which event retires it. Two questions, two answers, no forced
/// pairing — so the table below has a badge and a message under one
/// subject, and one channel carrying several subjects.
///
/// Unfalsifiable before: a badge had no subject to get wrong.
#[test]
fn a_badge_and_a_line_message_answer_the_subject_question_separately() {
    let camera = Camera::framing(Some(scene::plate_bounds()), 16.0 / 9.0).expect("a plate frames");
    let projection = camera
        .view_projection(0.0)
        .expect_err("a zero aspect has no projection");
    let delta = DisplayTolerance::new(0.0).expect_err("zero is not a δ");
    let build = pickindex::PickIndexError::DrawnTwice {
        node: RecipeNodeId::new(0, tagged(3)),
        body: 0,
    };
    let lineage = ProductError::ContactLineage {
        node: RecipeNodeId::new(0, tagged(2)),
        what: "face",
    };
    let budget = FittedDelta {
        delta: DisplayTolerance::new(1.0e-3).expect("a positive δ"),
        requested: DisplayTolerance::new(1.0e-6).expect("a positive δ"),
        requested_cost: Some(9.0e6),
        probe_triangles: 137_000,
        largest_probe: 125_000,
        stop: scene::ProbeStop::Converged,
    };
    let keeps_nothing = Absent.unusable().expect("this store keeps nothing");

    // Every badge, and what ends it. The three seam reads first —
    // these are the facts this ruling moved off the line.
    for (badge, subject, what) in [
        (
            frame::scene_badge(Some(&delta)),
            frame::Subject::Display,
            "a scene the rebuild refused ends when a rebuild lands",
        ),
        (
            frame::index_badge(Some(&build), None, None),
            frame::Subject::Display,
            "a held pick-index refusal ends when a build lands",
        ),
        (
            frame::projection_badge(Some(&projection)),
            frame::Subject::Camera,
            "a view matrix that will not form ends when the camera moves \
             somewhere one does",
        ),
        (
            frame::at_rest_badge(Some(&AtRestBadge {
                loud: 0,
                quiet: 0,
                could_not_look: 0,
            })),
            frame::Subject::Document,
            "the at-rest verdict ends when the document accepts another act",
        ),
        (
            Some(frame::checks_badge(
                Some(&ChecksReport {
                    document: DocumentId(1),
                    findings: vec![CheckFinding {
                        check: CheckId::Connectedness,
                        subject: editor_core::FindingSubject::Output {
                            read: editor_core::VarId(RecipeNodeId::new(0, tagged(3)).0),
                            member: Vec::new(),
                        },
                        evidence: CheckEvidence::Connectedness {
                            actual: 2,
                            expected: 1,
                            answer: editor_core::PiecesAnswer::None,
                        },
                        quiet: None,
                    }],
                    skipped: Vec::new(),
                    pending: Vec::new(),
                }),
                None,
                NO_REQUIREMENT,
                true,
            )),
            frame::Subject::Document,
            "so do the advisory checks",
        ),
        (
            frame::product_badge(Some(&lineage), &Doc::empty_derived("badge", Tol::witness())),
            frame::Subject::Document,
            "and the gather's verdict on the landed pair",
        ),
        (
            frame::delta_badge(Some(&budget), M),
            frame::Subject::Display,
            "the budget's δ ends when the picture is drawn at another",
        ),
        (
            frame::prefs_badge(Some(&keeps_nothing)),
            frame::Subject::Preferences,
            "a store that keeps nothing ends when the file is written",
        ),
    ] {
        assert_eq!(
            badge.expect("this state badges").subject(),
            subject,
            "{what}"
        );
    }

    // **The two axes are independent, and here is each of the four
    // corners that this crate populates.** A subject never decided a
    // channel: `Camera`, `Display` and `Preferences` each carry a
    // badge AND a line message, so neither answer can be read off the
    // other.
    let refused_fold = frame::fold_status(&viewer::camera::Folded {
        camera,
        applied: Vec::new(),
        refused: Some((
            CameraOp::Dolly { factor: 0.0 },
            viewer::camera::CameraOpError::NonPositiveDolly { factor: 0.0 },
        )),
    });
    let StatusUpdate::Show(camera_news) = refused_fold else {
        panic!("a refused fold is news");
    };
    assert_eq!(
        camera_news.subject(),
        frame::projection_badge(Some(&projection))
            .expect("a projection that will not form badges")
            .subject(),
        "a move the camera refused is an OUTCOME and a projection that \
         will not form is a READ, and both are about the camera"
    );
    assert_eq!(
        frame::unindexed_refusal(&pickcache::NotIndexed::Building).subject(),
        frame::index_badge(Some(&build), None, None)
            .expect("a held refusal badges")
            .subject(),
        "and one seam does not speak with two voices: the click it \
         refused is the line's, the build it refused is the toolbar's, \
         and the subject is the seam's"
    );

    assert_eq!(
        frame::store_refusal(&keeps_nothing.refusal()).subject(),
        frame::prefs_badge(Some(&keeps_nothing))
            .expect("a store that keeps nothing badges")
            .subject(),
        "and the preferences subject is the third: a write that failed \
         is the line's, a store that can never be written is the \
         toolbar's"
    );

    // The silence of each new member, so the `None` is a row like the
    // rest of the family's.
    assert_eq!(frame::scene_badge(None), None, "a scene that built");
    assert_eq!(
        frame::index_badge(None, None, None),
        None,
        "a cache holding no refusal"
    );
    assert_eq!(
        frame::projection_badge(None),
        None,
        "a camera that projects"
    );
}

/// **The failed-nodes badge names each row the graph draws FAILED, and
/// only those**, each as a link to its row: loud, about the document,
/// saying where and never what. The poisoned copy downstream of the
/// failed extrude is not named — its row points at the named one.
#[test]
fn the_failed_badge_names_exactly_the_rows_the_tree_draws_failed() {
    let tol = Tol::witness();
    let (doc, extrude, moved) = common::broken_document(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let rows = session.node_rows();
    assert!(
        matches!(
            common::status_of(&rows, moved),
            viewer::nodes::RowStatus::Poisoned { .. }
        ),
        "the premise: the copy is drawn downstream"
    );
    let badge = frame::failed_badge(session.landed_pair()).expect("a failed run badges");
    assert_eq!(badge.subject(), frame::Subject::Document, "its subject");
    assert_eq!(badge.tone(), frame::Tone::Actionable, "its tone");
    assert_eq!(
        badge
            .said()
            .mentions()
            .filter_map(|mention| mention.node().map(|node| node.id()))
            .collect::<Vec<_>>(),
        [extrude],
        "it names the failed extrude, as a mention, and not its poisoned copy"
    );
    let (landed, _) = session.landed_pair().expect("landed");
    assert_eq!(
        badge.label(),
        format!(
            "failed: {}",
            viewer::nodes::spelled(&landed.spoken(extrude))
        ),
        "where, never what"
    );
}

/// **A copy with no value takes away its own picture and no other's,
/// and its node row is the notice.**
///
/// The index is built over every drawn copy; a copy whose node failed
/// or was poisoned is held undrawn with its reason, and every other
/// copy is drawn and picked. No badge is added for it: the graph's one
/// loud row already says it. Every expected value here is a literal or
/// a fixture id, so a badge that came back, or an index that refused
/// again, reds the row.
#[test]
fn a_copy_with_no_value_is_left_to_its_tree_row_and_the_rest_draw() {
    let tol = Tol::witness();

    // A POISONED copy: the extrude fails, and the placement of it is
    // held undrawn, poisoned through the extrude. The extrude is held
    // undrawn too: its one reader has no value, so nothing takes it over.
    // Neither draws anything.
    let (doc, extrude, moved) = common::broken_document(tol);
    assert_ne!(extrude, moved, "the body over the failure is another node");
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = common::index_at(&session, common::plate_delta())
        .expect("a poisoned copy does not refuse the index");
    assert_eq!(
        index
            .undrawn()
            .iter()
            .map(|copy| (copy.node(), copy.error().clone()))
            .collect::<Vec<_>>(),
        vec![
            (
                extrude,
                NodePickError::Standing(NodeStanding::Failed { node: extrude })
            ),
            (
                moved,
                NodePickError::Standing(NodeStanding::Poisoned {
                    node: moved,
                    through: extrude
                })
            )
        ],
        "the failed body and its poisoned copy are held undrawn, with their standings"
    );
    assert!(index.parts().is_empty(), "and nothing else is drawn");
    assert_eq!(
        frame::index_badge(None, Some(&index), session.landed_pair()),
        None,
        "no badge beside the graph's row"
    );
    let rows = session.node_rows();
    assert_eq!(
        common::status_of(&rows, extrude).tone(),
        frame::Tone::Actionable,
        "the cause is the loud one"
    );

    // A FAILED placed body beside a healthy one — the shape of the
    // report, where the Boolean the kernel refused is itself placed.
    // The healthy copy is drawn and picked.
    let empty: Doc<ProfileProgram> = Doc::empty_derived("vnews-derived-fault", tol);
    let (doc, healthy_profile) = common::square_profile(&empty, 0.04, tol);
    let (doc, healthy) = common::inserted(
        &doc,
        Node::Extrude {
            profile: healthy_profile.into(),
            distance: common::len(0.008),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, broken_profile) = common::square_profile(&doc, 0.02, tol);
    let (doc, broken) = common::inserted(
        &doc,
        Node::Extrude {
            profile: broken_profile.into(),
            distance: Formula::div(common::len(0.008), common::scl(0.0))
                .expect("length / scalar is a length"),
            slide: pncad::document::straight(),
        },
        tol,
    );
    assert_ne!(healthy, broken, "two bodies");
    let (doc, healthy_copy) = common::placed(&doc, healthy, tol);
    let (doc, broken_copy) = common::placed(&doc, broken, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = common::index_at(&session, common::plate_delta())
        .expect("one failed copy does not refuse the index");
    assert_eq!(
        index
            .undrawn()
            .iter()
            .map(|copy| copy.node())
            .collect::<Vec<_>>(),
        vec![broken, broken_copy, common::product_assemble(&session)],
        "the failed body, its copy and the product's ⊔ poisoned through it are held undrawn"
    );
    assert!(
        !index.ids_of_node(healthy_copy).is_empty(),
        "the healthy copy is drawn and has ids"
    );
    assert!(
        index.ids_of_node(broken_copy).is_empty(),
        "the failed copy has none"
    );
    let scene = index.scene().expect("the healthy copy's scene builds");
    assert!(scene.stats().triangles > 0, "and it is on screen");
    assert_eq!(
        frame::index_badge(None, Some(&index), session.landed_pair()),
        None,
        "no badge beside the graph's row"
    );

    // **A copy the graph names no failed row for is said loudly**: a
    // copy with no value whose standing ends at no failed row is on
    // screen nowhere else. Built here as a placement added after the
    // run the index is read against, which that run never saw.
    let (landed, evaluation) = session.landed_pair().expect("landed");
    let (later, _) = common::placed(landed, healthy, tol);
    let index = pickindex::PickIndex::build(
        &later,
        evaluation,
        PictureKey::of(
            session.landed_generation().expect("landed"),
            common::plate_delta(),
            viewer::world::Shown::none(),
        ),
        tol,
    )
    .expect("an unrun copy does not refuse the index");
    let badge = frame::index_badge(None, Some(&index), Some((&later, evaluation)))
        .expect("the unrun copy badges");
    assert_eq!(badge.tone(), frame::Tone::Actionable);
    assert_eq!(
        viewer::nodes::said_in(&later, badge.said()),
        "picture: copy 2 of Extrude is not drawn: pick: this node is not a node of the document \
         this evaluation ran over. Recourse: ask about one of that document's nodes, or evaluate the \
         document the node is in",
        "the copy, by what it copies, and its build's own words; the failed copy is still not badged"
    );

    // The refusals that are the index's own are loud, in their own
    // words, and say that nothing is drawn.
    let own = pickindex::PickIndexError::DrawnTwice {
        node: RecipeNodeId::new(0, tagged(3)),
        body: 0,
    };
    let badge = frame::index_badge(Some(&own), None, session.landed_pair()).expect("it badges");
    assert_eq!(badge.tone(), frame::Tone::Actionable);
    assert_eq!(
        badge.label(),
        format!("pick index: {own} — nothing is drawn or picked until the index builds")
    );
}

/// **A mate refusal takes away the copies it reaches and draws the
/// rest.** A placement mated against a bundle that refused reads that
/// placement's copy, so the evaluation reports it poisoned through the
/// refused placement; both are held undrawn, every other copy of the
/// bench is drawn and picked, and the graph's rows are the notice.
#[test]
fn a_mate_refusal_draws_every_copy_it_does_not_reach() {
    let tol = Tol::witness();
    let bench = common::asm::bench("vnews-derived-mate", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    // post_a seated under the shelf, then the shelf's own bundle a mate
    // its evaluation refuses, against post_b: post_a is chained to the
    // refused shelf.
    common::asm::unpin(&mut session, bench.post_a);
    common::commit_mate_in_one_change(
        &mut session,
        common::asm::seat_op(&bench, bench.post_a, common::asm::middle_seat_values()),
    );
    common::asm::unpin(&mut session, bench.shelf_i);
    common::commit_mate_after_into(
        &mut session,
        common::asm::no_centre_op(&bench, bench.post_b),
    );
    let offender = bench.shelf_i;
    let index = common::index_at(&session, common::asm::delta())
        .expect("a placement the solve refused does not refuse the index");
    let undrawn: Vec<_> = index.undrawn().iter().map(|copy| copy.node()).collect();
    assert!(
        undrawn.contains(&bench.post_a) && undrawn.contains(&offender),
        "the refused shelf and the post chained to it are held undrawn: {undrawn:?}"
    );
    let Some(NodePickError::Standing(NodeStanding::Poisoned { node, through })) = index
        .undrawn()
        .iter()
        .find(|copy| copy.node() == bench.post_a)
        .map(|copy| copy.error())
    else {
        panic!(
            "post_a is poisoned through the shelf: {:?}",
            index.undrawn()
        );
    };
    assert_eq!((*node, *through), (bench.post_a, offender));
    assert!(
        !index.ids_of_node(bench.post_b).is_empty(),
        "post_b, which the refusal does not reach, is drawn and picked"
    );
    let (doc, _) = session.landed_pair().expect("landed");
    for copy in viewer::world::drawn_nodes(doc, index.run_standing()) {
        assert_eq!(
            index.ids_of_node(copy).is_empty(),
            undrawn.contains(&copy),
            "a copy is drawn exactly when it is not held undrawn: {copy:?}"
        );
    }
    assert_eq!(
        frame::index_badge(None, Some(&index), session.landed_pair()),
        None,
        "the graph's rows are the notice"
    );
}

/// **What the line could not do with a seam refusal.**
///
/// The defect the three moves close, and it is an ORDERING one: the
/// status line is painted in the toolbar, earlier in `update` than the
/// panes that write these sentences, and `perform_batch` runs after
/// both. So on every frame whose batch acted cleanly the `Clear` took
/// the sentence before any frame drew it, and the chrome said nothing
/// about a picture it could not draw for as long as the user kept
/// acting.
///
/// **The badge half of that is a type fact and not an assertion**:
/// `frame::apply` and `frame::deliver` write only the line, so no
/// verdict of either kind can reach a badge. What the rows above pin is
/// the badge's subject and its silence; what this one pins is the sweep
/// it is out of.
#[test]
fn an_acting_frame_sweeps_the_line_a_seam_refusal_would_have_been_on() {
    let camera = Camera::framing(Some(scene::plate_bounds()), 16.0 / 9.0).expect("a plate frames");
    let projection = camera
        .view_projection(0.0)
        .expect_err("a zero aspect has no projection");

    // A camera sentence, of the shape the projection refusal used to
    // have, and the frame's own verdict on a clean acting batch.
    let mut status = Some(frame::Message::new(
        frame::Subject::Camera,
        format!("projection: {projection}"),
        frame::Retold::Again,
    ));
    let acting = [SessionOp::Undo];
    let verdict = frame::frame_status_untargeted(&[], &acting, None);
    assert_eq!(
        verdict,
        RankedVerdict::Clear,
        "an act the document accepted makes every standing complaint \
         stale — including one about a picture that is still not drawn"
    );
    frame::apply(&mut status, verdict);
    assert_eq!(
        status, None,
        "which is the sweep the seam refusals are now out of"
    );

    // And the read is unchanged by any of it: the fault is the same
    // fault, so the toolbar says the same thing.
    assert_eq!(
        frame::projection_badge(Some(&projection)).map(|b| b.subject()),
        Some(frame::Subject::Camera),
    );
}

/// **The expiry-issuer roster names exactly the subjects with one.**
///
/// `frame::SUBJECTS_WITH_AN_EXPIRY_ISSUER` had no reader anywhere,
/// tests included, so the claim it makes about the vocabulary was
/// prose in a `const`. It is a claim about MESSAGES — a badge asks no
/// issuer for anything — and the policies that issue are the only ones
/// there are.
#[test]
fn the_policies_that_expire_are_the_subjects_the_roster_names() {
    let camera = Camera::framing(Some(scene::plate_bounds()), 16.0 / 9.0).expect("a plate frames");
    let clean = viewer::camera::Folded {
        camera,
        applied: vec![CameraOp::Orbit {
            yaw: 0.2,
            pitch: 0.1,
        }],
        refused: None,
    };
    let moved = SessionOp::PreviewVariableGesture {
        var: pncad::document::VarId::WORLD,
        value: 1.0,
    };
    let issued: Vec<frame::Subject> = [
        frame::fold_status(&clean),
        frame::cursor_status(IdStep::Void),
        frame::cursor_status(IdStep::Ask { serial: 7 }),
        frame::cursor_status(IdStep::Hold),
        frame::tool_status(None, Some(viewer::tools::ToolKind::Boolean)),
        frame::drag_status(&[moved]),
        frame::drag_status(&[SessionOp::CancelGesture]),
        frame::tool_status(
            Some(viewer::tools::ToolKind::Boolean),
            Some(viewer::tools::ToolKind::Boolean),
        ),
    ]
    .into_iter()
    .filter_map(|update| match update {
        StatusUpdate::Expire(subject) => Some(subject),
        _ => None,
    })
    .collect();

    for subject in frame::SUBJECTS_WITH_AN_EXPIRY_ISSUER {
        assert!(
            issued.contains(&subject),
            "{subject:?} is named as having an issuer and no policy issues it"
        );
    }
    for subject in issued {
        assert!(
            frame::SUBJECTS_WITH_AN_EXPIRY_ISSUER.contains(&subject),
            "{subject:?} is issued by a policy and the roster does not name it"
        );
    }
}

/// **The rank-2 join's subject, including the arm nothing reached.**
///
/// `joined_subject`'s disagreeing arm is the one reviewable call in
/// this unit and had no row: mutating its fallback left every other
/// row green.
#[test]
fn a_joined_line_keeps_a_shared_subject_and_falls_back_when_they_differ() {
    let acted = [SessionOp::Select(Selection::None)];
    let cursor =
        |text: &str| frame::Message::new(frame::Subject::Cursor, text, frame::Retold::Again);

    // Agreeing notices keep the subject, so the joined line is still
    // retired by that subject's own event.
    let RankedVerdict::Show(shown) =
        frame::frame_status_untargeted(&[cursor("one"), cursor("two")], &acted, None)
    else {
        panic!("two notices are news");
    };
    assert_eq!(shown.subject(), frame::Subject::Cursor);
    let mut status = Some(shown);
    frame::deliver(
        &mut Vec::new(),
        &mut status,
        frame::cursor_status(IdStep::Ask { serial: 3 }),
    );
    assert_eq!(
        status, None,
        "and it really is retired by that event, not merely labelled"
    );

    // Disagreeing notices fall back, because no single recurring event
    // can retire a sentence about several things at once: expiring the
    // whole line on a cursor move would delete the clause that was not
    // about the cursor.
    let mixed = [
        cursor("the picking paths disagree"),
        frame::tool_news(
            &viewer::tools::ToolKind::Blend.refuses(&"the held edges are on another body"),
        ),
    ];
    let RankedVerdict::Show(shown) = frame::frame_status_untargeted(&mixed, &acted, None) else {
        panic!("two notices are news");
    };
    assert_eq!(
        shown.subject(),
        frame::Subject::Document,
        "the fallback, and it is the conservative one: `Document` has \
         no `Expire` issuer, so the joined line is swept only by an act \
         the document accepts"
    );
    let mut status = Some(shown);
    frame::deliver(
        &mut Vec::new(),
        &mut status,
        frame::cursor_status(IdStep::Ask { serial: 4 }),
    );
    assert!(
        status.is_some(),
        "a cursor move must not take the half of the line that was not \
         about the cursor"
    );
}

/// **The two populations `crates/viewer/README.md` certifies, counted
/// from the sources rather than by hand.**
///
/// Both are universals with a sweep rule written at the claim, and a
/// rule with a hand-written number beside it is a measurement: §Q6
/// says it owes a guard, a scheduled re-measure, or a written reason
/// it can have neither. The completeness ARGUMENT — `Badge`'s fields
/// and constructors private to `frame`, `ViewerApp::store` private to
/// `app` — says the population is closed; it says nothing about the
/// count staying right, and the store count shipped WRONG (it said
/// four, counting `store.load()` on the local binding in the
/// constructor, which is not a read of the field). This row is that
/// guard.
///
/// **It runs the stated rule, not a proxy for it.** The badge rule
/// ranges over what a function RETURNS, so the scan is over return
/// types and takes multi-line headers (the #2055 lesson); the store
/// rule ranges over reads of the FIELD, so the scan is over
/// `self.store`, which is the only spelling a field read has.
#[test]
fn the_readme_counts_its_two_populations_correctly() {
    let dir = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(dir.join("README.md")).expect("the crate README");

    // Every `frame` door that yields a badge, by return type. `Badge`
    // has no public constructor, so this is the whole family.
    let frame = test_utils::source::code_only(
        &std::fs::read_to_string(dir.join("src/frame.rs")).expect("frame.rs"),
    );
    // `Badge` must END there: `-> BadgeSite` is a door that returns a
    // POLICY about a badge, and a prefix match counts it as one more
    // badge. The three bracketed spellings already close themselves.
    let bare_badge = frame
        .match_indices("-> Badge")
        .filter(|(at, needle)| {
            frame[at + needle.len()..]
                .chars()
                .next()
                .is_none_or(|next| !next.is_alphanumeric() && next != '_')
        })
        .count();
    let badge_doors = frame.matches("-> Option<Badge>").count()
        + bare_badge
        + frame.matches("-> Vec<Badge>").count()
        + frame.matches("-> [Badge").count();
    assert_eq!(badge_doors, 13, "the badge family");
    assert!(
        readme.contains(
            "`frame` function returning a `Badge`, the most of them an `Option<Badge>`** — thirteen"
        ),
        "the README states the badge population as a word and it must be the counted one"
    );

    // Every read of `ViewerApp`'s store field. The field is private to
    // `app`, so this file is the whole population.
    let app = test_utils::source::code_only(
        &std::fs::read_to_string(dir.join("src/app.rs")).expect("app.rs"),
    );
    let store_reads = app.matches("self.store").count();
    assert_eq!(store_reads, 3, "reads of ViewerApp::store");
    assert!(
        readme.contains("only `PrefsStore` value — three"),
        "and the README states that population as a word too"
    );
}

/// **The checks badge is always there, and no finding makes it loud**
/// (Ev, 2026-12-10: whether any check is flagging anything is visible at
/// a glance, but not loudly). It counts by severity, highest first, and
/// "unused" — every feature, the moment after it is made — is the
/// lowest. Its silence used to be a row here; its presence is now.
#[test]
fn findings_never_make_the_checks_badge_loud() {
    let finding = |check, evidence, quiet| CheckFinding {
        check,
        subject: editor_core::FindingSubject::Node(RecipeNodeId::new(0, tagged(3))),
        evidence,
        quiet,
    };
    let unused = || {
        finding(
            CheckId::Unused,
            CheckEvidence::Unused { named: Vec::new() },
            None,
        )
    };
    let split = |quiet| {
        finding(
            CheckId::Connectedness,
            CheckEvidence::Connectedness {
                actual: 2,
                expected: 1,
                answer: editor_core::PiecesAnswer::None,
            },
            quiet,
        )
    };
    let report = |findings, skipped, pending| ChecksReport {
        document: DocumentId(1),
        findings,
        skipped,
        pending,
    };
    for (what, report, words) in [
        (
            "nothing landed, or the product gave the registry no subject",
            None,
            "checks: not run",
        ),
        (
            "checked and fine",
            Some(report(Vec::new(), Vec::new(), Vec::new())),
            "checks: clear",
        ),
        (
            "a SKIPPED check is not a finding: the window says what was not run",
            Some(report(Vec::new(), vec![CheckId::Connectedness], Vec::new())),
            "checks: clear",
        ),
        (
            "a feature nothing uses yet is a note",
            Some(report(vec![unused()], Vec::new(), Vec::new())),
            "checks: 1 note",
        ),
        (
            "the most severe leads, each severity counted",
            Some(report(
                vec![unused(), split(None), unused()],
                Vec::new(),
                Vec::new(),
            )),
            "checks: 1 caution, 2 notes",
        ),
        (
            "a finding an assertion quiets is a note, whatever its check",
            Some(report(
                vec![split(Some(RecipeNodeId::new(0, tagged(4))))],
                Vec::new(),
                Vec::new(),
            )),
            "checks: 1 note",
        ),
        (
            "findings with a check still running",
            Some(report(
                vec![unused()],
                Vec::new(),
                vec![CheckId::UnprovenCoincidence],
            )),
            "checks: 1 note, more pending",
        ),
    ] {
        let badge = frame::checks_badge(report.as_ref(), None, NO_REQUIREMENT, true);
        assert_eq!(badge.label(), words, "{what}");
        assert_eq!(badge.tone(), frame::Tone::Advisory, "{what}: never loud");
        assert_eq!(
            badge.affordance(),
            frame::Affordance::Opens,
            "{what}: it opens the window whatever it says"
        );
    }
    // The registry run and refused is a refusal, said in its own words
    // on hover — not "not run", and not loud either.
    let refused = frame::checks_badge(
        None,
        Some("the tolerance forms no band"),
        NO_REQUIREMENT,
        true,
    );
    assert_eq!(refused.label(), "checks: refused");
    assert_eq!(refused.tone(), frame::Tone::Advisory);
    assert!(
        refused
            .detail()
            .is_some_and(|detail| detail.contains("the tolerance forms no band")),
        "the hover says the registry's own words: {:?}",
        refused.detail()
    );
    assert_eq!(
        frame::checks_badge(
            Some(&report(Vec::new(), Vec::new(), Vec::new())),
            Some("stale"),
            NO_REQUIREMENT,
            true
        )
        .label(),
        "checks: clear",
        "a report outranks a refusal beside it"
    );
    assert!(
        frame::check_severity(&unused()) < frame::check_severity(&split(None)),
        "unused is below a body in pieces"
    );
    assert_eq!(
        frame::check_severity(&unused()),
        frame::CheckSeverity::Note,
        "and unused is the lowest there is"
    );
    let uncounted = finding(
        CheckId::Connectedness,
        CheckEvidence::NotAtRest { errors: Vec::new() },
        None,
    );
    assert_eq!(
        (
            frame::check_severity(&split(None)),
            frame::check_severity(&uncounted)
        ),
        (frame::CheckSeverity::Caution, frame::CheckSeverity::Warning),
        "a body in pieces holds at today's values; one that cannot be counted is unchecked"
    );
}

/// **The checks badge counts the document's requirements first and by
/// name**, whatever the registry did, and is loud exactly while one is
/// broken; `clear` is never said beside one that is broken, undecided
/// or pending.
///
/// *Breaks if* the undecided are counted with the broken, a finding is
/// said ahead of them, an undecided or pending one is loud, or a
/// document whose registry did not run says so in their place.
#[test]
fn the_checks_badge_counts_requirements_first_and_by_name() {
    use pncad::document::{CheckEvidence, CheckFinding, CheckId, ChecksReport, DocumentId};
    let clear = ChecksReport {
        document: DocumentId(1),
        findings: Vec::new(),
        skipped: Vec::new(),
        pending: Vec::new(),
    };
    let noted = ChecksReport {
        findings: vec![CheckFinding {
            check: CheckId::Unused,
            subject: editor_core::FindingSubject::Node(RecipeNodeId::new(0, tagged(3))),
            evidence: CheckEvidence::Unused { named: Vec::new() },
            quiet: None,
        }],
        ..clear.clone()
    };
    for (report, refused, [broken, undecided, pending], words) in [
        (
            Some(&clear),
            None,
            [1, 0, 0],
            "checks: 1 requirement broken",
        ),
        (
            Some(&clear),
            None,
            [0, 1, 0],
            "checks: 1 requirement undecided",
        ),
        (Some(&clear), None, [0, 0, 1], "checks: pending"),
        (
            Some(&noted),
            None,
            [2, 3, 1],
            "checks: 2 requirements broken, 3 requirements undecided, 1 note, more pending",
        ),
        (
            None,
            None,
            [1, 0, 0],
            "checks: 1 requirement broken, others not run",
        ),
        (
            None,
            Some("the tolerance forms no band"),
            [0, 2, 0],
            "checks: 2 requirements undecided, others refused",
        ),
    ] {
        let count = frame::RequirementCount {
            broken,
            undecided,
            pending,
        };
        let badge = frame::checks_badge(report, refused, count, true);
        assert_eq!(badge.label(), words);
        let tone = if broken > 0 {
            frame::Tone::Actionable
        } else {
            frame::Tone::Advisory
        };
        assert_eq!(badge.tone(), tone, "{words}");
        assert_eq!(badge.affordance(), frame::Affordance::Opens, "{words}");
    }
}

/// **Every badge's silence is a row now**, which is the whole reason
/// the family became a vocabulary: a badge's "only when there is
/// something to say" rule used to be an `&&` inside a `ui` closure,
/// where no test could reach it and nothing but a human eye said
/// whether it was right.
#[test]
fn a_badge_that_has_nothing_to_say_says_nothing() {
    assert_eq!(frame::at_rest_badge(None), None, "no verdict, no badge");
    assert_eq!(frame::failed_badge(None), None, "nothing landed");
    assert_eq!(frame::delta_badge(None, M), None, "the user's own δ");
    assert_eq!(
        frame::product_badge(None, &Doc::empty_derived("badge", Tol::witness())),
        None
    );
    assert_eq!(
        frame::prefs_badge(None),
        None,
        "a store that keeps preferences says nothing about keeping them"
    );
    assert_eq!(
        frame::outlines_badge(0),
        None,
        "every committed profile drew, or there are none — the same zero"
    );
    assert_eq!(
        frame::held_edges_badge(None, None),
        None,
        "nothing held, or a held body the index names whole"
    );
}

/// A refusal of one of `target`'s drawn edges' names, as
/// `PickIndex::edge_names_in` answers it.
fn unnamed_on(target: viewer::nodes::DrawnBody) -> pickindex::EdgeNamesRefused {
    pickindex::EdgeNamesRefused {
        node: target.node(),
        body: target.body(),
        first: common::unnamed_edge(target.node(), target.body()),
        named: 11,
        refused: 1,
    }
}

/// **One fault, one subject.** A drawn edge the index cannot name is
/// badged on the held mark and said on the line by the refused load,
/// and both wear the document's subject: the names are the document's
/// evaluation's, so what can change the answer is an edit the document
/// accepts, not another index build over the same table.
#[test]
fn an_unnamed_drawn_edge_wears_one_subject_on_both_channels() {
    use viewer::blend::BlendEvent;
    use viewer::nodes::DrawnBody;
    use viewer::tools::ToolNotice;

    let target = DrawnBody::new(RecipeNodeId::new(0, tagged(3)), 0);
    let refused = unnamed_on(target);
    let spelled = frame::Spelled {
        doc: None,
        value: refused.clone(),
    };
    let badge = frame::held_edges_badge(Some(&spelled), None).expect("a refusal badges");
    let line = frame::tool_notice(
        &ToolNotice::Blend(BlendEvent::EdgesUnnamed { refused }),
        None,
    );
    assert_eq!(badge.subject(), frame::Subject::Document);
    assert_eq!(line.subject(), badge.subject());
}

/// **A held-edge refusal speaks its node only from the document it is
/// spelled in.** The viewport made it last frame; an `Open` since then
/// lands another document, which may hold the same id as another node,
/// so the badge says the tag there rather than that document's label.
#[test]
fn a_held_edge_refusal_is_said_from_its_own_document_and_by_tag_from_another() {
    let tol = Tol::witness();
    let (session, extrude) = plate_session(tol);
    let (landed, _) = session.landed_pair().expect("landed");
    let refused = unnamed_on(viewer::nodes::DrawnBody::new(extrude, 0));
    let label = |spelled: &frame::Spelled<pickindex::EdgeNamesRefused>| {
        frame::held_edges_badge(Some(spelled), Some(landed))
            .expect("a refusal badges")
            .label()
            .to_owned()
    };
    let own = label(&frame::Spelled::in_landed(refused.clone(), Some(landed)));
    assert!(
        own.contains(&viewer::nodes::spelled(&landed.spoken(extrude))) && own.contains("Extrude"),
        "spoken from the document it is spelled in: {own}"
    );
    let other: Doc<ProfileProgram> = Doc::empty_derived("another", tol);
    let foreign = label(&frame::Spelled::in_landed(refused.clone(), Some(&other)));
    assert_eq!(
        foreign,
        format!("held edges: the mark may leave some out — {refused}"),
        "a refusal spelled in another document is said by its tags"
    );
}

/// **The profiles badge counts, in agreeing words, and says it is the
/// document's.** One and two are the two nouns; the subject is the
/// document because no camera move brings an undrawable point back.
#[test]
fn the_outlines_badge_counts_what_it_could_not_draw() {
    for (undrawn, label) in [
        (
            1,
            "outlines: 1 outline with a point the viewport cannot draw",
        ),
        (
            2,
            "outlines: 2 outlines with a point the viewport cannot draw",
        ),
    ] {
        let badge = frame::outlines_badge(undrawn).expect("something went undrawn");
        assert_eq!(badge.label(), label);
        assert_eq!(badge.subject(), frame::Subject::Document);
        assert_eq!(
            badge.tone(),
            frame::Tone::Advisory,
            "no camera move brings the arc back"
        );
    }
}

/// The tone split is the actionable-or-not rule, stated by a value
/// rather than picked at four call sites — the rule the rows' tone
/// states for poisoned rows and that nothing used to say.
#[test]
fn a_badge_states_whether_a_reader_has_anything_to_do_about_it() {
    let certified = frame::at_rest_badge(Some(&AtRestBadge {
        loud: 0,
        quiet: 0,
        could_not_look: 0,
    }))
    .expect("a certified assembly badges");
    assert_eq!(
        certified.tone(),
        frame::Tone::Advisory,
        "good news is a report: {}",
        certified.label()
    );
    assert!(
        certified.label().starts_with("at rest: "),
        "{}",
        certified.label()
    );
    assert_eq!(certified.label(), "at rest: clear");

    // An overlap no assertion quiets leads the badge; one every
    // assertion quiets is reported after it. Either is a finding about
    // copies that evaluated, so neither is red: red is for a node that
    // failed to evaluate.
    for (loud, quiet, tone) in [(1, 2, frame::Tone::Advisory), (0, 2, frame::Tone::Advisory)] {
        let badge = frame::at_rest_badge(Some(&AtRestBadge {
            loud,
            quiet,
            could_not_look: 0,
        }))
        .expect("a certified assembly badges");
        assert_eq!(
            badge.tone(),
            tone,
            "{loud} loud, {quiet} quiet: {}",
            badge.label()
        );
        assert!(
            badge
                .label()
                .contains(&format!("interference: {loud} loud, {quiet} quiet")),
            "{}",
            badge.label()
        );
        assert_eq!(
            badge.label().starts_with("at rest: interference"),
            loud > 0,
            "a loud overlap leads the badge, and only a loud one: {}",
            badge.label()
        );
    }

    // What the check could not look at is counted by finding, and
    // "clear" is never said beside it.
    for (quiet, label) in [
        (0, "at rest: 2 finding(s) the check could not look at"),
        (
            3,
            "at rest: interference: 0 loud, 3 quiet; 2 finding(s) the check could not look at",
        ),
    ] {
        let blind = frame::at_rest_badge(Some(&AtRestBadge {
            loud: 0,
            quiet,
            could_not_look: 2,
        }))
        .expect("a finding the check could not look at badges");
        assert_eq!(
            blind.tone(),
            frame::Tone::Advisory,
            "what the check could not look at is a finding, not a failure"
        );
        assert_eq!(blind.label(), label);
    }

    let fitted = FittedDelta::as_requested(DisplayTolerance::new(1.0e-3).expect("a positive δ"));
    assert_eq!(
        frame::delta_badge(Some(&fitted), M),
        None,
        "a fit with nothing to say is the second half of this badge's \
         `None`, and it used to be a second condition at the call site"
    );

    // A store that keeps nothing is the family's purest ADVISORY: the
    // theme applies on screen either way and nothing a reader can do
    // inside the session gives the store somewhere to write. It is
    // also the row that holds the label to the store's own words
    // rather than to prose the chrome composes about them.
    let keeps_nothing = Absent.unusable().expect("this store keeps nothing");
    let kept = frame::prefs_badge(Some(&keeps_nothing)).expect("this state badges");
    assert_eq!(
        kept.tone(),
        frame::Tone::Advisory,
        "there is nothing to act on: {}",
        kept.label()
    );
    assert_eq!(
        kept.label(),
        format!("preferences: {keeps_nothing}"),
        "the badge names itself and renders the store's own words"
    );
    assert!(
        kept.label().contains(&keeps_nothing.because),
        "the store's reason reaches the reader: {}",
        kept.label()
    );
    assert_eq!(kept.detail(), None, "a label, and the label says it all");
}

/// The checks badge is a BUTTON, and that is a decision rather than
/// an accident (`frame::Affordance::Opens` argues it; no GUI-DESIGN
/// clause rules it): a tooltip is the wrong home for text a reader
/// needs to keep open while they act on it, because it is gone the
/// moment the pointer moves toward the feature it names. A uniformity pass over
/// the family must not flatten it, so the value says so.
#[test]
fn the_checks_badge_is_a_control_and_the_rest_are_labels() {
    let report = ChecksReport {
        document: DocumentId(1),
        findings: vec![CheckFinding {
            check: CheckId::Connectedness,
            subject: editor_core::FindingSubject::Output {
                read: editor_core::VarId(RecipeNodeId::new(0, tagged(3)).0),
                member: Vec::new(),
            },
            evidence: CheckEvidence::Connectedness {
                actual: 2,
                expected: 1,
                answer: editor_core::PiecesAnswer::None,
            },
            quiet: None,
        }],
        skipped: Vec::new(),
        pending: Vec::new(),
    };
    let badge = frame::checks_badge(Some(&report), None, NO_REQUIREMENT, true);
    assert_eq!(badge.affordance(), frame::Affordance::Opens);
    assert_eq!(badge.label(), "checks: 1 caution");
    assert!(
        badge.detail().is_some(),
        "and it says what opening it does — the hover is the invitation, \
         never the findings themselves"
    );
    assert!(
        !badge.label().contains("component"),
        "the findings' own sentences live in the window it opens, so the \
         badge composes no prose about them: {}",
        badge.label()
    );

    // The other three, each NAMED and each required to be present. The
    // previous spelling ran `.flatten()` over a list whose
    // `product_badge(EmptyProduct)` entry is `None` by design and whose
    // δ member was missing altogether: it promised three labels and
    // asserted about one, and stayed green with either affordance
    // flipped.
    let node = RecipeNodeId::new(0, tagged(2));
    let lineage = ProductError::ContactLineage { node, what: "face" };
    let budget = FittedDelta {
        delta: DisplayTolerance::new(1.0e-3).expect("a positive δ"),
        requested: DisplayTolerance::new(1.0e-6).expect("a positive δ"),
        requested_cost: Some(9.0e6),
        probe_triangles: 137_000,
        largest_probe: 125_000,
        stop: scene::ProbeStop::Converged,
    };
    for (which, badge) in [
        (
            "at rest",
            frame::at_rest_badge(Some(&AtRestBadge {
                loud: 0,
                quiet: 0,
                could_not_look: 0,
            })),
        ),
        (
            "product",
            frame::product_badge(Some(&lineage), &Doc::empty_derived("badge", Tol::witness())),
        ),
        ("δ", frame::delta_badge(Some(&budget), M)),
        (
            "preferences",
            frame::prefs_badge(Some(&Absent.unusable().expect("this store keeps nothing"))),
        ),
    ] {
        let badge = badge.unwrap_or_else(|| panic!("the {which} badge is drawn for this input"));
        assert_eq!(
            badge.affordance(),
            frame::Affordance::Read,
            "the {which} badge is a label, not a control: {}",
            badge.label()
        );
    }
}

#[test]
fn the_chooser_probe_is_confident_only_with_neither_backend_reading() {
    // The first-light defect (#1097, a WSL distro): with no portal
    // service and no zenity, `rfd` returns the same bare `None` a
    // cancel does, and the app dropped it — Open/Save As "silently do
    // nothing". The probe's decision logic is a pure function of the
    // two readings, so these rows hold whatever is on the CI box's
    // PATH.
    use platform::{ChooserBackend, SessionBus, Zenity};
    assert_eq!(
        platform::chooser_backend_of(Zenity::OnPath, SessionBus::NotAdvertised),
        ChooserBackend::ZenityPresent
    );
    assert_eq!(
        platform::chooser_backend_of(Zenity::OnPath, SessionBus::Advertised),
        ChooserBackend::ZenityPresent,
        "zenity needs no portal"
    );
    assert_eq!(
        platform::chooser_backend_of(Zenity::NotOnPath, SessionBus::Advertised),
        ChooserBackend::PortalPossible,
        "a session bus makes a portal POSSIBLE — a hint, never a verdict"
    );
    assert_eq!(
        platform::chooser_backend_of(Zenity::NotOnPath, SessionBus::NotAdvertised),
        ChooserBackend::Absent
    );
}

#[test]
fn the_chooser_verdict_is_unusable_only_when_absent_and_says_why_itself() {
    // The gate and its reason are ONE answer: a control disabled over
    // this value shows the `Some`'s words, so an arm that answered
    // `Some` with no dialog missing would disable a working door with
    // a false reason, and one that answered `None` with none possible
    // is #1097's dead click.
    use platform::ChooserBackend;
    assert_eq!(ChooserBackend::ZenityPresent.unusable(), None);
    assert_eq!(
        ChooserBackend::PortalPossible.unusable(),
        None,
        "a portal is a hint, and a hint attempts the dialog"
    );
    assert!(
        ChooserBackend::Absent.unusable().is_some(),
        "the one arm the chrome disables the dialogs over, and it says why"
    );
}

#[test]
fn a_file_dialog_opens_at_the_first_place_that_still_exists() {
    // Ev's finding: Save As… on a never-saved document opened at the
    // filesystem root, because no directory was set and the backend's
    // own default was taken. The rule is three places in order — the
    // document's directory, the last dialog's, the launch directory —
    // and the first that is still a directory wins.
    use std::path::Path;
    let document = Path::new("/models/plate.pncad");
    let last = Path::new("/recent");
    let launch = Path::new("/launch");
    let all_exist = |_: &Path| true;
    let only = |exists: &'static str| move |dir: &Path| dir == Path::new(exists);

    assert_eq!(
        frame::dialog_dir(Some(document), Some(last), Some(launch), all_exist),
        Some(Path::new("/models")),
        "the document's own directory outranks every memory"
    );
    assert_eq!(
        frame::dialog_dir(None, Some(last), Some(launch), all_exist),
        Some(last),
        "with nothing saved, where the last dialog went"
    );
    assert_eq!(
        frame::dialog_dir(None, None, Some(launch), all_exist),
        Some(launch),
        "with nothing remembered, where the viewer was launched from — never the backend's root"
    );
    assert_eq!(
        frame::dialog_dir(None, None, None, all_exist),
        None,
        "with nothing at all, nothing is invented"
    );

    // A vanished candidate falls through to the next, at every rank.
    assert_eq!(
        frame::dialog_dir(Some(document), Some(last), Some(launch), only("/recent")),
        Some(last),
        "a document whose directory is gone falls through to the last dialog's"
    );
    assert_eq!(
        frame::dialog_dir(Some(document), Some(last), Some(launch), only("/launch")),
        Some(launch),
        "a remembered directory deleted since falls through to the launch directory"
    );
    assert_eq!(
        frame::dialog_dir(Some(document), Some(last), Some(launch), |_| false),
        None,
        "every candidate gone is the backend's default, not a refusal"
    );

    // A bare relative file name has `""` for a parent, and `""` is
    // not a place to open at whatever the witness says of it — and
    // it must not stop the search before the remembered directory.
    assert_eq!(
        frame::dialog_dir(Some(Path::new("plate.pncad")), Some(last), None, all_exist),
        Some(last),
        "an empty parent is no candidate"
    );
    assert_eq!(
        frame::containing_dir(Path::new("plate.pncad")),
        None,
        "nor a directory to remember"
    );
    assert_eq!(frame::containing_dir(document), Some(Path::new("/models")));
}

#[test]
fn an_empty_batch_and_a_pure_cursor_stream_move_no_camera() {
    // The other half of the same defect: the event stream now carries
    // cursor events, so "the stream was non-empty" stopped meaning "the
    // camera moved" — and landing a fold that moved nothing cleared the
    // status line on every hovering frame.
    let camera = common::framed(4.0 / 3.0);
    let viewport = ViewportSize {
        width_px: 800.0,
        height_px: 600.0,
    };
    let map = InputMap::default();
    let cursor_only = [
        input::ViewportEvent::Hover {
            pos_px: [10.0, 20.0],
        },
        input::ViewportEvent::Leave,
    ];
    let folded = input::fold_events(&map, &camera, viewport, &cursor_only);
    assert!(
        !frame::folded_is_a_camera_event(&folded),
        "cursor events denote no camera operation"
    );

    let orbit = [input::ViewportEvent::Drag {
        button: input::PointerButton::Middle,
        shift: false,
        alt: false,
        delta_px: [12.0, 0.0],
    }];
    let moved = input::fold_events(&map, &camera, viewport, &orbit);
    assert!(frame::folded_is_a_camera_event(&moved));
    assert!(matches!(
        moved.applied.first(),
        Some(CameraOp::Orbit { .. })
    ));
}

// --- the id query's bookkeeping ------------------------------------

/// What the viewport hands the log for a picture built at `revision`
/// from the index at `generation`.
fn subject(revision: u64, generation: Generation) -> IdSubject {
    IdSubject {
        revision,
        generation: Some(generation),
    }
}

#[test]
fn the_id_query_is_asked_once_per_cursor_and_re_asked_when_the_picture_moves() {
    let mut log = IdQueryLog::new();
    let asked_about = subject(1, Generation::FIRST);
    let IdStep::Ask { serial: first } = log.step(Some([10.0, 20.0]), asked_about) else {
        panic!("the first look at a cursor asks");
    };
    assert_eq!(log.outstanding(), Some(first));
    assert_eq!(
        log.step(Some([10.0, 20.0]), asked_about),
        IdStep::Hold,
        "a still cursor over an unchanged picture asks nothing"
    );
    let IdStep::Ask { serial: moved } = log.step(Some([11.0, 20.0]), asked_about) else {
        panic!("a moved cursor asks again");
    };
    assert_ne!(moved, first);
    // The picture changing under a STILL cursor is also a new question:
    // the answer is about what is drawn, not only about the pointer.
    let IdStep::Ask { serial: repainted } =
        log.step(Some([11.0, 20.0]), subject(2, Generation::FIRST.next()))
    else {
        panic!("a new generation re-asks");
    };
    assert_ne!(repainted, moved);
}

/// **Both halves of the subject, one direction each.**
///
/// The query's answer is an id the GPU read out of ONE picture and the
/// viewport resolves through ONE index's id map, and the two move
/// independently: `ViewerApp::sync_scene` rebuilds on a display or
/// focus change at a standing generation, and a rebuild it REFUSES
/// leaves a landed index beside the picture already on screen. So a key
/// carrying either half alone holds a question that should be re-asked
/// — silently, because a held query keeps the last answer MATCHED and
/// the disagreement check then compares two pictures and reports two
/// picking paths.
#[test]
fn a_new_picture_and_a_new_index_each_re_ask_on_their_own() {
    let cursor = Some([10.0, 20.0]);
    let mut log = IdQueryLog::new();
    let IdStep::Ask { serial: opened } = log.step(cursor, subject(1, Generation::FIRST)) else {
        panic!("the first look at a cursor asks");
    };

    // Hiding a part: a rebuilt picture at the generation already in
    // hand. Keyed on the generation alone this is a `Hold`.
    let IdStep::Ask { serial: repainted } = log.step(cursor, subject(2, Generation::FIRST)) else {
        panic!("a new picture at one generation re-asks");
    };
    assert_ne!(repainted, opened);
    assert_eq!(
        log.step(cursor, subject(2, Generation::FIRST)),
        IdStep::Hold,
        "and the re-asked question is held once it is asked"
    );

    // An index landing over a refused rebuild: a new generation at the
    // picture still on screen. Keyed on the revision alone this is a
    // `Hold`.
    let IdStep::Ask { serial: landed } = log.step(cursor, subject(2, Generation::FIRST.next()))
    else {
        panic!("a new index at one picture re-asks");
    };
    assert_ne!(landed, repainted);
    assert_eq!(
        log.step(cursor, subject(2, Generation::FIRST.next())),
        IdStep::Hold,
        "and that one is held once it is asked too"
    );
}

#[test]
fn leaving_the_pane_voids_the_outstanding_answer() {
    // The defect: leaving issued no query, reset no serial, and left
    // the last answer matched — so the comparison fired every frame
    // against a hover that had been cleared, printing the exact message
    // issue #1097 §4 tells the operator to read as a clear-value fault.
    let mut log = IdQueryLog::new();
    let asked_about = subject(1, Generation::FIRST);
    assert!(matches!(
        log.step(Some([10.0, 20.0]), asked_about),
        IdStep::Ask { .. }
    ));
    assert!(log.outstanding().is_some());
    assert_eq!(log.step(None, asked_about), IdStep::Void);
    assert_eq!(
        log.outstanding(),
        None,
        "nothing is outstanding once the pointer is gone"
    );
    // And coming back asks fresh rather than reusing the void answer.
    assert!(matches!(
        log.step(Some([10.0, 20.0]), asked_about),
        IdStep::Ask { .. }
    ));
}

// --- the two paths' agreement, by name ------------------------------

/// The reply the GPU side posts when its readback succeeds.
fn answer(serial: u32, id: u32) -> idpass::IdReply {
    idpass::IdReply {
        serial,
        read: Ok(id),
    }
}

/// **The status line tells two tied faces apart.**
///
/// A refusal whose whole subject is that two answers cannot be
/// separated cannot render them as the same words. Two faces of ONE
/// node are told apart by their words alone — the full form never says
/// two names of one table alike, which `name_words_corpus` gates over
/// the corpus, so no pair whose words collide is left to build this
/// premise from — and `frame::pick_refusal` says each tied face in its
/// words within the landed evaluation's table, never its role path: the
/// status line is a user surface.
#[test]
fn the_status_line_renders_two_tied_faces_as_two_different_phrases() {
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    let index = plate_index(&session);
    let (landed, evaluation) = session.landed_pair().expect("landed");
    let names: Vec<StableName> = index
        .ids()
        .ids()
        .filter_map(|id| index.name_of(id).ok())
        .cloned()
        .collect();
    let first = names.first().expect("the plate draws a face").clone();
    let second = names
        .iter()
        .find(|name| name.node == first.node && name.path != first.path)
        .expect("the plate draws two faces of one node")
        .clone();
    let hit_at = |name: StableName, t: f64| pncad::select::PickHit {
        name,
        node: index.parts().first().expect("a part").node(),
        body: 0,
        t,
        point: Point3::new(0.0, 0.0, t),
    };
    let refusal = pickindex::PickError::HitTest(pncad::select::HitTestError::Ambiguous {
        hits: vec![hit_at(first.clone(), 1.0), hit_at(second.clone(), 1.0)],
    });

    // By name alone the two faces are two phrases: their words tell
    // them apart.
    assert_ne!(
        first.to_string(),
        second.to_string(),
        "two faces of one node render apart through `Display` alone"
    );

    let text = frame::pick_refusal(&refusal, (landed, evaluation))
        .text()
        .to_owned();
    let rendered = |name: &StableName| {
        viewer::nodes::said(&pncad::document::sentence!(
            pncad::document::Speaker::of(landed)
                .within(evaluation)
                .unread()
                .name(name)
        ))
    };
    assert!(
        text.contains("of Extrude"),
        "each tied face's feature is said as the landed document holds it: {text}"
    );
    assert!(
        text.contains(&rendered(&first)) && text.contains(&rendered(&second)),
        "each tied face is said in its words within the landed table: {text}"
    );
    for path in [&first.path, &second.path] {
        assert!(
            !text.contains(&format!("{path:?}")),
            "no role path reaches the status line: {text}"
        );
    }
    assert_ne!(
        rendered(&first),
        rendered(&second),
        "and the two renderings differ, which is the whole point"
    );
    assert!(
        !text.contains("PickHit"),
        "a refusal's message is prose, not a struct dump: {text}"
    );
}

#[test]
fn the_agreement_check_compares_faces_and_ignores_answers_nobody_asked_for() {
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    let index = plate_index(&session);
    let hit = index
        .pick(
            session.evaluation().expect("landed"),
            &common::down_at(0.01, 0.01),
        )
        .expect("no refusal")
        .expect("a hit");
    let face = face_of(&hit);
    let id = *index
        .ids_of_target(&face)
        .first()
        .expect("the picked face is drawn");

    // Agreement: same face, no verdict.
    assert_eq!(
        idpass::compare(
            &index,
            &DisplayView::none(),
            Some(&answer(7, id)),
            Some(7),
            Ok(std::slice::from_ref(&face))
        ),
        None
    );
    // A stale answer is not a verdict at all — nor is one with nothing
    // outstanding, which is the leave case.
    assert_eq!(
        idpass::compare(
            &index,
            &DisplayView::none(),
            Some(&answer(6, id)),
            Some(7),
            Ok(&[])
        ),
        None
    );
    assert_eq!(
        idpass::compare(
            &index,
            &DisplayView::none(),
            Some(&answer(7, id)),
            None,
            Ok(&[])
        ),
        None
    );
    // Nothing under the cursor on both sides is agreement.
    assert_eq!(
        idpass::compare(
            &index,
            &DisplayView::none(),
            Some(&answer(7, IdMap::NOTHING)),
            Some(7),
            Ok(&[])
        ),
        None
    );
    // A real disagreement reports both sides.
    let Some(idpass::IdNews::Disagreement(report)) = idpass::compare(
        &index,
        &DisplayView::none(),
        Some(&answer(7, IdMap::NOTHING)),
        Some(7),
        Ok(std::slice::from_ref(&face)),
    ) else {
        panic!("nothing vs a face is a disagreement");
    };
    assert_eq!(
        report.from_gpu,
        idpass::IdAnswer::Refused(PatchNameFault::Nothing)
    );
    assert_eq!(report.from_ray, vec![face.clone()]);
    assert!(report.to_string().contains("disagree"));

    // **A tie the id pass chose inside is NOT a disagreement.** The
    // kernel said the band does not order these two faces; the rasterizer picking one of them is depth rounding,
    // not a contradiction. A name from OUTSIDE the tie still is one,
    // and the sentence says the ray path was tied.
    let others: Vec<_> = index
        .ids()
        .ids()
        .filter_map(|any| index.face_of(any).ok())
        .filter(|other| *other != face)
        .collect();
    let second = others
        .first()
        .expect("the plate draws a second face")
        .clone();
    let outside = others
        .iter()
        .find(|other| **other != second)
        .expect("the plate draws a third face")
        .clone();
    let tied = [face.clone(), second];
    assert_eq!(
        idpass::compare(
            &index,
            &DisplayView::none(),
            Some(&answer(7, id)),
            Some(7),
            Ok(&tied)
        ),
        None,
        "the id pass named one of the tied faces, which is agreement"
    );
    let outside_id = *index
        .ids_of_target(&outside)
        .first()
        .expect("that face is drawn");
    let Some(idpass::IdNews::Disagreement(report)) = idpass::compare(
        &index,
        &DisplayView::none(),
        Some(&answer(7, outside_id)),
        Some(7),
        Ok(&tied),
    ) else {
        panic!("a face outside the tie is a disagreement");
    };
    assert_eq!(report.from_ray, tied.to_vec());
    assert!(
        report.to_string().contains("tied between"),
        "the sentence says the ray path was tied: {report}"
    );
}

/// **An id the index draws but cannot name is said as that id, in the
/// naming layer's own words.** No document plants the naming layer's
/// bug arm, so the state is built directly: the id side of a
/// disagreement, holding the refusal the index would have stored.
/// The sentence is fixed here, and the refusal rides through its own
/// `Display` once, unaltered — and that `Display` names the lookup
/// that built the index, not a hit test, because none ran.
#[test]
fn an_unnamed_patch_is_said_as_its_id_and_its_own_refusal() {
    let error = UnnamedEntity {
        node: RecipeNodeId::new(0, tagged(2)),
        entity: editor_core::names::EntityRef {
            body: 0,
            key: editor_core::names::EntityKey::Body,
        },
    };
    let report = idpass::Disagreement {
        from_gpu: idpass::IdAnswer::Refused(PatchNameFault::Unnamed { id: 9, error }),
        from_ray: Vec::new(),
    };
    let sentence = report.to_string();
    assert_eq!(
        sentence,
        format!(
            "picking paths disagree at the cursor: id buffer id 9, a drawn patch: {}, ray nothing",
            viewer::nodes::said(
                &pncad::document::Said(&error, pncad::document::Speaker::TAG).sentence()
            )
        )
    );
    assert!(!sentence.contains("hit test"), "{sentence}");
}

/// **The diagnostic's subject is the PATCH under the cursor, and the
/// hover stopped being that answer when edges became pickable.**
///
/// The id buffer can only ever name a patch. With the cursor inside
/// the edge radius the hover names an EDGE, so feeding the hover
/// compares two different questions and reports a disagreement on
/// every such frame — which is what the first half below pins, as the
/// defect rather than as the behaviour. The second half is the fix:
/// `face_under_cursor` answers the id buffer's own question, and there
/// is no verdict.
#[test]
fn an_edge_hover_is_not_a_disagreement_because_the_face_is_what_is_compared() {
    let tol = Tol::witness();
    let (session, extrude) = plate_session(tol);
    let index = plate_index(&session);
    let eval = session.evaluation().expect("landed");
    let pane = ViewportSize {
        width_px: 1280.0,
        height_px: 720.0,
    };
    let aspect = pane.aspect().expect("a positive aspect");
    let camera = common::framed(aspect);

    // A cursor ON a drawn edge of the plate: the priority rule answers
    // with the edge, and the GPU would answer with the patch behind it.
    let (edge, faces) = index
        .edges_in(common::copy_of(session.committed_doc(), extrude), 0)
        .iter()
        .find_map(|&id| {
            let points = index.edge_polyline_for(id, &DisplayView::none());
            if points.len() < 2 {
                return None;
            }
            let at = (points.len() - 1) / 2;
            let mid = Point3::new(
                (points[at].x + points[at + 1].x) * 0.5,
                (points[at].y + points[at + 1].y) * 0.5,
                (points[at].z + points[at + 1].z) * 0.5,
            );
            let ndc = camera.project(mid, aspect).ok()??;
            let cursor = pane.cursor_of([ndc[0], ndc[1]])?;
            let hovered = index.hovered_at(eval, &camera, pane, cursor).ok()?;
            // An edge with a face under its cursor: at a silhouette the
            // ray through the edge's own midpoint can pass just outside
            // the body, as its rounding puts it, and then no face is
            // under it — the edge is hovered all the same (an outline is
            // in the contest), and the comparison below has no face to
            // read.
            let faces = index
                .faces_under_cursor(eval, &camera, pane, cursor, &DisplayView::none())
                .ok()?;
            match hovered {
                Some(Hovered::Edge(edge)) if !faces.is_empty() => Some((edge, faces)),
                _ => None,
            }
        })
        .expect("some drawn edge of the plate is hoverable from its own midpoint, over a face");

    // One face under an ordinary edge cursor, the two faces the edge
    // divides where the cursor is on their shared pixels — the ray
    // path's whole answer either way, which is what the id buffer's
    // cross-check is compared against.
    let face = faces.first().expect("the edge was chosen over a face");
    let id = *index
        .ids_of_target(face)
        .first()
        .expect("the face under the cursor is drawn");
    let hover = FaceSelection {
        name: edge.name.clone(),
        node: edge.node,
        body: edge.body,
    };

    // The defect, pinned: the hover's name against the patch's.
    assert!(
        idpass::compare(
            &index,
            &DisplayView::none(),
            Some(&answer(7, id)),
            Some(7),
            Ok(std::slice::from_ref(&hover))
        )
        .is_some(),
        "an edge name against a patch name is two questions, and the check cannot know it"
    );
    // The fix: the ray side answers the question the id buffer asked.
    assert_eq!(
        idpass::compare(
            &index,
            &DisplayView::none(),
            Some(&answer(7, id)),
            Some(7),
            Ok(&faces)
        ),
        None,
        "the face under the cursor is what the id buffer named"
    );
}

/// **A twin copy's face wears the same name, and the cross-check
/// tells the copies apart** (D′3: a copy carries its source's names as
/// they are): an id on the left copy beside a ray on the right one is
/// two faces of the world under one name, so it is a disagreement, and
/// its sentence says which copy each side is on.
#[test]
fn a_twin_copys_face_wears_the_same_name_and_the_cross_check_tells_the_copies_apart() {
    let tol = Tol::witness();
    let (doc, left, right) = two_placements(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = plate_index(&session);
    let hit = index
        .pick(
            session.evaluation().expect("landed"),
            &common::down_at(0.115, 0.01),
        )
        .expect("no refusal")
        .expect("the right placement is hit");
    assert_eq!(hit.node, right);
    assert_eq!(
        index.ids_of(&hit.name).len(),
        2,
        "both copies wear the body's name"
    );
    let left_hit = index
        .pick(
            session.evaluation().expect("landed"),
            &common::down_at(0.015, 0.01),
        )
        .expect("no refusal")
        .expect("the left placement is hit");
    assert_eq!(left_hit.node, left);
    assert_eq!(
        left_hit.name, hit.name,
        "the same face of the body, on the left copy"
    );
    let (on_right, on_left) = (face_of(&hit), face_of(&left_hit));
    let [right_id] = index.ids_of_target(&on_right)[..] else {
        panic!("the right copy draws the face once");
    };
    let [left_id] = index.ids_of_target(&on_left)[..] else {
        panic!("the left copy draws the face once");
    };
    let ray = std::slice::from_ref(&on_right);
    assert_eq!(
        idpass::compare(
            &index,
            &DisplayView::none(),
            Some(&answer(3, right_id)),
            Some(3),
            Ok(ray)
        ),
        None,
        "an id on the copy the ray hit agrees"
    );
    let Some(idpass::IdNews::Disagreement(report)) = idpass::compare(
        &index,
        &DisplayView::none(),
        Some(&answer(3, left_id)),
        Some(3),
        Ok(ray),
    ) else {
        panic!("an id on the other copy is a disagreement");
    };
    let (left_node, right_node) = (on_left.node, on_right.node);
    assert_eq!(report.from_gpu, idpass::IdAnswer::Named(on_left));
    assert_eq!(report.from_ray, vec![on_right]);
    // Said with no document, each copy is words, the two told apart
    // by the tag each carries to its hover (G4).
    let sentence = pncad::document::Said(&report, pncad::document::Speaker::TAG).sentence();
    let copies: Vec<RecipeNodeId> = sentence
        .runs()
        .iter()
        .filter_map(|run| match run {
            pncad::document::Run::ByTag(pncad::document::ByTag::Absent(_, id)) => Some(*id),
            _ => None,
        })
        .collect();
    assert_ne!(left_node, right_node, "premise: two copies");
    assert!(
        copies.contains(&left_node) && copies.contains(&right_node),
        "the two sides are said apart, by their copies: {sentence:?}"
    );
    // Each run hovers its own copy: the hovers tell apart what the words
    // say alike.
    let hovers: Vec<String> = sentence
        .runs()
        .iter()
        .filter_map(|run| match run {
            pncad::document::Run::ByTag(tagged) => Some(viewer::nodes::by_tag_hover(tagged)),
            _ => None,
        })
        .collect();
    for node in [left_node, right_node] {
        let tag = test_utils::refusal::tag(node.0.digest());
        assert!(
            hovers.iter().any(|hover| hover.contains(&tag)),
            "a run's hover names the copy {tag}: {hovers:?}"
        );
    }
}

fn face_of(hit: &pncad::select::PickHit) -> FaceSelection {
    FaceSelection {
        name: hit.name.clone(),
        node: hit.node,
        body: hit.body,
    }
}

/// One extrude placed twice in the world: both copies carry the
/// extrude's names as they are. Answers the document and the two
/// placements, left then right.
fn two_placements(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("frame-two-placements", tol);
    let (doc, profile) = common::square_profile(&doc, 0.02, tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, left) = common::placed_at(&doc, extrude, [0.0; 3], tol);
    let (doc, right) = common::placed_at(&doc, extrude, [0.1, 0.0, 0.0], tol);
    (doc, left, right)
}

// --- the highlight, scoped ------------------------------------------

#[test]
fn the_highlight_narrows_a_copys_name_to_exactly_one_id() {
    let tol = Tol::witness();
    let (doc, left, right) = two_placements(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = plate_index(&session);
    let hit = index
        .pick(
            session.evaluation().expect("landed"),
            &common::down_at(0.115, 0.01),
        )
        .expect("no refusal")
        .expect("a hit on the right placement");
    let face = face_of(&hit);
    // The narrowing is to ONE id, not merely to a smaller set: a node's
    // name table is a bijection, so a name denotes at most one entity of
    // one body. A wider answer here would be a naming-emission bug, and
    // this row is where it would show.
    assert_eq!(
        index.ids_of_target(&face).len(),
        1,
        "the name table's bijection makes the scoped answer unique"
    );
    assert_eq!(
        index.ids_of(&face.name).len(),
        2,
        "both copies wear the body's name, which the narrowing tells apart"
    );
    let marked = viewer::marks::highlight(&index, &Selection::Face(face.clone()), None);
    let key = index
        .ids()
        .key_of(marked.selected)
        .expect("the mark names a patch");
    assert_eq!((key.node, key.body), (right, hit.body));
    assert_ne!(key.node, left);

    // And every id in the right placement belongs to it.
    for id in index.ids_in(right, hit.body) {
        let key = index.ids().key_of(*id).expect("a drawn id");
        assert_eq!(key.node, right);
    }
    assert!(!index.ids_in(right, hit.body).is_empty());
    assert!(
        index
            .ids_in(RecipeNodeId::new(0, tagged(9999)), 0)
            .is_empty()
    );
}

// --- the rebuild loop, across the index seam -------------------------

/// An [`InlineIndexer`] that counts what reaches it.
///
/// The receipt for *at most one attempt per (generation, δ)*: with the
/// build behind a seam, a cache that submits on every frame and a
/// cache that submits once are indistinguishable from the outside —
/// both end with one index — unless something counts the submits.
///
/// Over [`viewer::test_support::RefusingIndexer`], switched off until a
/// row turns it on.
struct CountingIndexer {
    inner: viewer::test_support::RefusingIndexer<InlineIndexer>,
    submits: Arc<AtomicUsize>,
}

impl CountingIndexer {
    fn new() -> (Box<Self>, Arc<AtomicUsize>) {
        let (seam, submits, _) = Self::refusable();
        (seam, submits)
    }

    fn refusable() -> (Box<Self>, Arc<AtomicUsize>, Arc<AtomicBool>) {
        let submits = Arc::new(AtomicUsize::new(0));
        let (inner, refusing) = viewer::test_support::RefusingIndexer::new(InlineIndexer::new());
        refusing.store(false, Ordering::Relaxed);
        (
            Box::new(Self {
                inner,
                submits: Arc::clone(&submits),
            }),
            submits,
            refusing,
        )
    }
}

impl IndexService for CountingIndexer {
    fn submit(&mut self, request: IndexRequest) {
        self.submits.fetch_add(1, Ordering::Relaxed);
        self.inner.submit(request);
    }

    fn builds(&self, run: viewer::generation::Generation) -> bool {
        self.inner.builds(run)
    }

    fn poll(&mut self) -> Option<IndexDone> {
        self.inner.poll()
    }

    fn busy(&self) -> bool {
        self.inner.busy()
    }
}

/// **An unsettled δ submits nothing, and drops the index it held.**
///
/// The window between a document landing and the display budget's
/// answer for it: there is a run to index and no number to index it
/// at. Submitting at the δ still in force would build the very picture
/// the budget exists to avoid paying for — the whole un-budgeted
/// tessellation — so the cache is told `None` and takes the
/// nothing-to-index way out.
///
/// The second half is the one a reader would doubt: the index of the
/// PREVIOUS document must go, on the frame this one lands, and not
/// survive the fit answering picks about a document nobody is looking
/// at. "Current or absent, never behind" is the same rule here as on a
/// submit, and `PickCache::forget` is where both get it.
#[test]
fn an_unsettled_delta_submits_nothing_and_drops_the_index_it_held() {
    let tol = Tol::witness();
    let (doc, _extrude) = scene::plate_with_hole(tol).expect("the plate authors");
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let (seam, submits) = CountingIndexer::new();
    let mut cache = PickCache::new(seam);
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert_eq!(cache.pump(), vec![IndexLanding::Built]);
    assert!(cache.index().is_some());
    assert_eq!(submits.load(Ordering::Relaxed), 1);

    assert_eq!(
        cache.sync(session.index_inputs(), None),
        CacheStep::Nothing,
        "a landing with no δ settled for it is nothing to index",
    );
    assert!(
        cache.index().is_none(),
        "and the index held for the previous picture is gone, not left \
         answering picks while the budget decides",
    );
    assert!(!cache.indexing(), "nothing is outstanding either");
    assert_eq!(
        submits.load(Ordering::Relaxed),
        1,
        "no build was put on the worker at a δ nobody has chosen",
    );

    // And the δ arriving is an ordinary submit: the attempt the forget
    // cleared is not held against it.
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert_eq!(submits.load(Ordering::Relaxed), 2);
}

#[test]
fn a_refused_index_is_attempted_once_per_generation_and_not_once_per_frame() {
    // The defect: a refused build was retried on every repainted frame,
    // re-tessellating every copy behind a picture already stale.
    //
    // The policy now has a seam under it, so the row counts SUBMITS:
    // the frames a stalled cache would have spent are frames it must
    // not put work on the worker for either.
    let tol = Tol::witness();
    let (doc, extrude) = scene::plate_with_hole(tol).expect("the plate authors");
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let (seam, submits, refusing) = CountingIndexer::refusable();
    let mut cache = PickCache::new(seam);
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert_eq!(cache.pump(), vec![IndexLanding::Built]);
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Current
    );
    assert!(cache.index().is_some());
    assert!(cache.error().is_none());
    assert_eq!(submits.load(Ordering::Relaxed), 1);

    // Break the document so the placed body refuses to evaluate. That
    // is an editing state, not a refusal of the index: the index builds
    // and holds the copy undrawn.
    let outcome = session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(0.0),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert_eq!(
        cache.pump(),
        vec![IndexLanding::Built],
        "a failed placed body does not refuse the index"
    );
    assert_eq!(
        cache.index().map(|index| index.undrawn().len()),
        Some(2),
        "it holds the failed body and its copy undrawn"
    );

    // A refusal of the index as a whole, for a new picture.
    refusing.store(true, Ordering::Relaxed);
    let coarser = common::plate_delta().scaled(2.0).expect("a positive delta");
    assert_eq!(
        cache.sync(session.index_inputs(), Some(coarser)),
        CacheStep::Submitted
    );
    assert_eq!(cache.pump(), vec![IndexLanding::Refused]);
    assert!(cache.error().is_some(), "the refusal is readable");
    assert!(
        cache.index().is_none(),
        "and the index built for the picture before it is gone"
    );
    // **A refusal is an ANSWER.** The attempt keeps the picture it was
    // made for — which is what the two `Held` steps below read — and
    // stops being outstanding, which is what this reads. The two facts
    // are one value's key and one value's state, and a chrome that
    // promised an answer here would spin `indexing…` until the
    // document moved.
    assert!(
        !cache.indexing(),
        "a refusal answers the attempt; nothing is owed and nothing is \
         being built"
    );
    // The frame after, and the frame after that: HELD. This is the
    // whole row — before the fix, both of these were another full
    // rebuild attempt.
    assert_eq!(
        cache.sync(session.index_inputs(), Some(coarser)),
        CacheStep::Held,
        "a refused build is not retried on the next frame"
    );
    assert_eq!(
        cache.sync(session.index_inputs(), Some(coarser)),
        CacheStep::Held
    );
    assert!(cache.pump().is_empty(), "and nothing was sent to answer");
    assert_eq!(
        submits.load(Ordering::Relaxed),
        3,
        "three pictures, three attempts — not one per frame"
    );

    // The failed body is what the gather refuses on, and the graph
    // badges the node.
    assert!(
        session.product_fault().is_some(),
        "a failed placed body is a gather refusal"
    );
    assert!(
        session
            .node_rows()
            .iter()
            .any(|row| matches!(row.status, viewer::nodes::RowStatus::Failed { .. })),
        "and the node itself badges"
    );
}

#[test]
fn a_new_generation_or_a_new_delta_earns_one_fresh_attempt() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    let (seam, submits) = CountingIndexer::new();
    let mut cache = PickCache::new(seam);
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert_eq!(cache.pump(), vec![IndexLanding::Built]);
    // δ is part of the key: the parts are the tessellations the picture
    // is drawn from.
    let coarser = common::plate_delta().scaled(2.0).expect("a positive delta");
    assert_eq!(
        cache.sync(session.index_inputs(), Some(coarser)),
        CacheStep::Submitted
    );
    assert_eq!(cache.pump(), vec![IndexLanding::Built]);
    assert_eq!(
        cache.sync(session.index_inputs(), Some(coarser)),
        CacheStep::Current
    );

    session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(PLATE_EXTENT[2] * 1.5),
    });
    session.pump();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(coarser)),
        CacheStep::Submitted
    );
    assert_eq!(cache.pump(), vec![IndexLanding::Built]);
    assert_eq!(submits.load(Ordering::Relaxed), 3);
}

#[test]
fn a_cache_with_nothing_landed_has_nothing_to_do() {
    let tol = Tol::witness();
    let (doc, _) = scene::plate_with_hole(tol).expect("the plate authors");
    // No `pump`, so nothing has landed.
    let session = DocSession::inline(doc, tol);
    let mut cache = PickCache::inline();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Nothing
    );
    assert!(cache.index().is_none());
    assert!(!cache.indexing());
}

/// **The window the seam creates, and what is in it.** Between the
/// submit and the answer the cache holds NO index — not the previous
/// one — so there is nothing a pick could be answered from, which is
/// the whole reason the answer is allowed to arrive late.
#[test]
fn between_a_submit_and_its_answer_there_is_no_index_to_pick_from() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    let mut cache = PickCache::inline();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert_eq!(cache.pump(), vec![IndexLanding::Built]);
    let first = cache.index().expect("the plate indexes").generation();

    session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(PLATE_EXTENT[2] * 1.5),
    });
    session.pump();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert!(
        cache.index().is_none(),
        "the index for the previous document is dropped at the SUBMIT, \
         not when its replacement lands"
    );
    assert!(cache.indexing(), "and the chrome has something to say");
    // Asked again on the next frame: still waiting, and nothing is
    // resubmitted.
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Indexing
    );

    assert_eq!(cache.pump(), vec![IndexLanding::Built]);
    assert!(!cache.indexing());
    let second = cache
        .index()
        .expect("the edited plate indexes")
        .generation();
    assert_ne!(first, second, "and the index that landed is the new one");
}

/// **The one arm where "current or absent, never behind" could break,
/// and the only one that can produce a CONFIDENTLY WRONG pick.**
///
/// Every other transition swaps one picture's key for another's, so a
/// late answer meets a key it does not match and is discarded. A
/// `New document` (or an `Open`) under a build that is still with the
/// seam leaves NO next key: the session's landed run is gone. Before
/// `PickCache::forget`, the vanished picture's key stayed on the cache
/// and the in-flight build matched it on arrival — installing the
/// index of the document that was just replaced, over the scene of the
/// one before THAT, with nothing running, nothing on the status line
/// and no way to self-correct until the newly-opened document landed.
#[test]
fn a_build_in_flight_when_the_document_is_replaced_installs_nothing() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    let mut cache = PickCache::inline();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert_eq!(cache.pump(), vec![IndexLanding::Built]);

    // An edit lands, and its index build is submitted but not answered
    // — the window this seam creates.
    session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(PLATE_EXTENT[2] * 1.5),
    });
    session.pump();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert!(cache.index().is_none());

    // The document is replaced mid-build. The session's landed run
    // goes with it, so there is no picture for the outstanding build
    // to be the index OF.
    session.perform(SessionOp::NewDocument {
        name: "fresh".to_owned(),
    });
    assert!(session.landed_generation().is_none());
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Nothing
    );
    assert!(
        !cache.indexing(),
        "nothing the chrome should promise an answer for",
    );

    // The build finishes. It must be discarded, not installed.
    assert_eq!(
        cache.pump(),
        vec![IndexLanding::Stale],
        "an index of the replaced document is not an index of anything on screen",
    );
    assert!(
        cache.index().is_none(),
        "and no pick can be answered from it",
    );
    assert!(cache.error().is_none());

    // The new document lands: an ordinary fresh attempt, not a state
    // the cache has to be talked out of.
    session.pump();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
}

/// **The ordinary half of the same replacement**, which the row above
/// cannot reach: a CURRENT index and no build in flight when the
/// document is replaced.
///
/// The two rows constrain different halves of `PickCache::forget`.
/// There, `index` and `error` are already `None` — the submit that
/// opened the window cleared them — so only the attempt's two fields
/// are doing anything. Here nothing is outstanding and the index is
/// the live one, so it is the `index` field alone that decides whether
/// a pick after the replacement is answered from the document that was
/// just replaced.
#[test]
fn replacing_the_document_drops_a_current_index_with_no_build_in_flight() {
    let tol = Tol::witness();
    let (session, _extrude) = plate_session(tol);
    let mut cache = PickCache::inline();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert_eq!(cache.pump(), vec![IndexLanding::Built]);
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Current
    );
    assert!(cache.index().is_some());

    let mut session = session;
    session.perform(SessionOp::NewDocument {
        name: "fresh".to_owned(),
    });
    assert!(session.landed_generation().is_none());
    assert!(!cache.indexing(), "nothing was outstanding to begin with");

    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Nothing
    );
    assert!(
        cache.index().is_none(),
        "the picture is the replaced document's, and a pick answered from \
         it would name entities of a document nobody can see",
    );
}

/// **The confidently-wrong answer this seam makes possible**, refused.
/// A build finishing for a generation the session has moved past is
/// exactly what restart-without-cancel produces, and installing it
/// would answer picks against a document that is gone.
#[test]
fn an_answer_for_a_superseded_generation_is_discarded_not_installed() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    let stale = plate_index(&session);
    assert_eq!(
        stale.generation(),
        session.landed_generation().expect("a generation")
    );

    let mut cache = PickCache::inline();
    session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(PLATE_EXTENT[2] * 1.5),
    });
    session.pump();
    assert_eq!(
        cache.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );

    let landing = cache.land(IndexDone {
        key: PictureKey::of(
            stale.generation(),
            common::plate_delta(),
            viewer::world::Shown::none(),
        ),
        memo: MemoReport::default(),
        index: Ok(stale),
    });
    assert_eq!(landing, IndexLanding::Stale);
    assert!(
        cache.index().is_none(),
        "a pick answered from that index would name entities of a document \
         nobody is looking at"
    );
    assert!(
        cache.indexing(),
        "and the build actually asked for is still owed"
    );
}

/// **An index overtaken by a later run is handed out once, to be drawn**: it answers no pick, and one
/// from before a document was replaced is handed out nowhere.
#[test]
fn an_overtaken_index_is_handed_out_once_and_answers_no_pick() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    let delta = Some(common::plate_delta());
    let mut cache = PickCache::inline();
    let mut overtaken = |cache: &mut PickCache, thickness: f64| {
        let first = session.landed_generation().expect("a generation");
        cache.sync(session.index_inputs(), delta);
        assert_eq!(cache.pump(), vec![IndexLanding::Built]);
        session.perform(SessionOp::SetSlot {
            node: extrude,
            slot: SlotId::Distance,
            value: SlotValue::Continuous(PLATE_EXTENT[2] * thickness),
        });
        session.pump();
        assert_eq!(
            cache.sync(session.index_inputs(), delta),
            CacheStep::Submitted
        );
        assert!(cache.index().is_none(), "no pick reads it");
        first
    };

    let first = overtaken(&mut cache, 1.5);
    let handed = cache.take_arrived().expect("nothing is drawn yet");
    assert_eq!(handed.generation(), first);
    assert!(cache.take_arrived().is_none(), "once");

    overtaken(&mut cache, 1.7);
    cache.sync(None, delta);
    assert!(
        cache.take_arrived().is_none(),
        "the document it is of is gone"
    );
}

/// **The cache says that an index of a run may still come only while one
/// may** (second look at PR 10425): what waits for one holds the run, and
/// with it its evaluation. A δ moved away and back while its build runs is
/// one answer to two requests.
#[cfg(not(target_family = "wasm"))]
#[test]
fn review_no_index_is_expected_once_the_seam_is_at_rest() {
    let tol = Tol::witness();
    let (session, _extrude) = plate_session(tol);
    let run = session.landed_generation().expect("a generation");
    let (one, other) = (
        common::plate_delta(),
        common::plate_delta().scaled(2.0).expect("a positive delta"),
    );
    // Whether the worker is still at the first build when the third request
    // comes is a race, so it is run until it was.
    for _ in 0..50 {
        let seam = viewer::evalseam::ThreadIndexer::spawn().expect("the worker starts");
        let mut cache = PickCache::new(Box::new(seam));
        for delta in [one, other, one] {
            cache.sync(session.index_inputs(), Some(delta));
        }
        let begun = std::time::Instant::now();
        while cache.index().is_none() || cache.indexing() {
            cache.pump();
            assert!(begun.elapsed().as_secs() < 60, "the index comes");
            std::thread::yield_now();
        }
        // Whatever else the seam still has is in by now, or is not coming.
        std::thread::sleep(std::time::Duration::from_millis(20));
        cache.pump();
        assert!(!cache.builds(run), "nothing is being built");
    }
}

/// The same refusal on the sharper half of the key: the document is
/// RIGHT and only the δ is wrong, so a check that compared generations
/// alone would install this one without complaint.
#[test]
fn an_answer_built_at_another_delta_is_discarded_too() {
    let tol = Tol::witness();
    let (session, _extrude) = plate_session(tol);
    let coarse = plate_index(&session);
    let generation = session.landed_generation().expect("a generation");

    let mut cache = PickCache::inline();
    let finer = common::plate_delta().scaled(0.5).expect("a positive delta");
    assert_eq!(
        cache.sync(session.index_inputs(), Some(finer)),
        CacheStep::Submitted
    );
    let landing = cache.land(IndexDone {
        key: PictureKey::of(
            generation,
            common::plate_delta(),
            viewer::world::Shown::none(),
        ),
        memo: MemoReport::default(),
        index: Ok(coarse),
    });
    assert_eq!(
        landing,
        IndexLanding::Stale,
        "same generation, other δ — the picture asked for is not this one"
    );
    assert!(cache.index().is_none());
}

/// **Not indexed yet is not nothing under the cursor.** A click during
/// the window is news; the hover pushed on every frame the pointer is
/// inside the pane is not.
#[test]
fn a_click_with_no_index_refuses_typed_and_a_hover_stays_quiet() {
    let click = [input::PickAction::Select([10.0, 10.0])];
    assert_eq!(
        pickcache::unindexed(&click, None, IndexSeam::Building),
        Some(pickcache::NotIndexed::Building),
    );
    assert_eq!(
        pickcache::unindexed(&click, None, IndexSeam::Idle),
        Some(pickcache::NotIndexed::Absent),
        "a refused build is not a build that is still running, and the \
         sentence must not promise an answer that is not coming",
    );
    for seam in [IndexSeam::Building, IndexSeam::Idle] {
        assert_eq!(
            pickcache::unindexed(
                &[
                    input::PickAction::Hover([10.0, 10.0]),
                    input::PickAction::ClearHover,
                ],
                None,
                seam,
            ),
            None,
            "an observation asked every frame is not a refusal to report",
        );
        assert_eq!(pickcache::unindexed(&[], None, seam), None);
    }
    assert_ne!(
        pickcache::NotIndexed::Building.to_string(),
        pickcache::NotIndexed::Absent.to_string(),
    );
    for refusal in [
        pickcache::NotIndexed::Building,
        pickcache::NotIndexed::Absent,
    ] {
        assert!(
            refusal.to_string().contains("index"),
            "and each sentence says which of the two answers it is",
        );
    }
}

/// **An index in hand for a picture nobody has seen is refused as
/// itself**, not as an absence — Ev's ruling, 2026-09-15.
///
/// `ViewerApp::sync_scene` keys the scene to an index only on a
/// successful rebuild, so a landing over a refused one leaves an index
/// beside a picture it did not mint. Answering from it selects geometry
/// the screen is not showing; the ruling is that the click says so
/// instead.
///
/// The sentence is asserted against the other two rather than quoted:
/// what a reader needs from it is that it does not promise an arriving
/// answer (`Building`) and does not claim there is nothing to ask
/// (`Absent`), and a copy of the string here would go stale the first
/// time anyone improves the wording.
#[test]
fn a_click_over_a_picture_the_index_did_not_draw_says_which_of_the_three() {
    let tol = Tol::witness();
    let (session, _extrude) = plate_session(tol);
    let held = plate_index(&session);
    let click = [input::PickAction::Select([10.0, 10.0])];

    assert_eq!(
        pickcache::unindexed(&click, Some(&held), IndexSeam::Idle),
        Some(pickcache::NotIndexed::AnotherPicture),
        "an index is in hand, so the refusal is not about an absence",
    );
    assert_eq!(
        pickcache::unindexed(
            &[
                input::PickAction::Hover([10.0, 10.0]),
                input::PickAction::ClearHover,
            ],
            Some(&held),
            IndexSeam::Idle,
        ),
        None,
        "and the act filter is the same one: a hover is not news here \
         either",
    );

    let stale = pickcache::NotIndexed::AnotherPicture.to_string();
    for other in [
        pickcache::NotIndexed::Building,
        pickcache::NotIndexed::Absent,
    ] {
        assert_ne!(stale, other.to_string());
    }
    assert!(
        stale.contains("older"),
        "the sentence names what is wrong with the picture, which is \
         that it is behind the document the cursor is over",
    );
}

/// One indicator for one wait, and the ranking that decides which.
///
/// The six points are the whole domain: the three states a session can
/// owe, times the index seam's two.
#[test]
fn the_chrome_has_one_progress_state_and_evaluation_outranks_indexing() {
    assert_eq!(frame::progress(Outstanding::Current, IndexSeam::Idle), None);
    assert_eq!(
        frame::progress(Outstanding::Evaluating(None), IndexSeam::Idle),
        Some(frame::Progress::Evaluating(None))
    );
    assert_eq!(
        frame::progress(Outstanding::Canceled, IndexSeam::Idle),
        Some(frame::Progress::Canceled {
            index: IndexSeam::Idle
        }),
        "a spinner over no running work would be a lie",
    );
    assert_eq!(
        frame::progress(Outstanding::Canceled, IndexSeam::Building),
        Some(frame::Progress::Canceled {
            index: IndexSeam::Building
        }),
        "a cancel with an index build still running is one state that \
         carries the work, not a second indicator beside it",
    );
    assert_eq!(
        frame::progress(Outstanding::Current, IndexSeam::Building),
        Some(frame::Progress::Indexing)
    );
    assert_eq!(
        frame::progress(Outstanding::Evaluating(None), IndexSeam::Building),
        Some(frame::Progress::Evaluating(None)),
        "an index for a superseded generation is about to be discarded",
    );
}

/// **How far a run has come is said in the document's own names**: the
/// count alone where the node is not to be named or none runs, and how many
/// more run beside the one named.
#[test]
fn how_far_a_run_has_come_names_the_node_it_is_in() {
    let (doc, extrude) = scene::plate_with_hole(Tol::witness()).expect("the plate authors");
    let far = |settled, of, at, beside| viewer::session::RunFar {
        count: pncad::document::HowFar { settled, of },
        at,
        beside,
    };
    let said = |far, named| frame::how_far_line(&doc, far, named);
    let name = viewer::nodes::name_of(&doc, extrude);
    let (one, three) = (far(1, 4, Some(extrude), 0), far(1, 4, Some(extrude), 2));
    assert_eq!(said(one, false), "1 of 4 features done");
    assert_eq!(said(far(1, 4, None, 0), true), "1 of 4 features done");
    assert_eq!(said(far(0, 1, None, 0), true), "0 of 1 feature done");
    assert_eq!(
        said(one, true),
        format!("1 of 4 features done, working out {name}")
    );
    assert_eq!(
        said(three, true),
        format!("1 of 4 features done, working out {name} and 2 more")
    );
}

/// **The index seam is building while EITHER record says so**: the
/// cache's outstanding attempt, or the fit its first build waits on.
///
/// The last row is the state a document opens into. The fit is pricing
/// the δ, so the cache is handed none and holds no attempt — its own
/// record reads idle — and a click there is still owed the sentence
/// that says an index is coming, the one the toolbar's `indexing…`
/// carries as its hover.
#[test]
fn the_index_seam_is_building_through_the_fit_its_first_build_waits_on() {
    let tol = Tol::witness();
    let (session, _extrude) = plate_session(tol);
    let idle_fit = InlineFitter::new();
    let mut busy_fit = InlineFitter::new();
    busy_fit.submit(
        session
            .fit_request(common::plate_delta())
            .expect("a landed plate has a body to fit"),
    );
    assert!(busy_fit.busy(), "the fixture holds a fit in flight");

    let mut idle = PickCache::inline();
    assert!(!idle.indexing());
    assert_eq!(idle.index_seam(&idle_fit), IndexSeam::Idle);

    let mut asked = PickCache::inline();
    assert_eq!(
        asked.sync(session.index_inputs(), Some(common::plate_delta())),
        CacheStep::Submitted
    );
    assert_eq!(
        asked.index_seam(&idle_fit),
        IndexSeam::Building,
        "an outstanding build is building with no fit behind it",
    );

    assert_eq!(idle.sync(session.index_inputs(), None), CacheStep::Nothing);
    assert!(
        !idle.indexing() && idle.index().is_none(),
        "while the δ is being priced the cache holds nothing at all",
    );
    assert_eq!(
        idle.index_seam(&busy_fit),
        IndexSeam::Building,
        "and the seam is building anyway: the fit is the build's first step",
    );
    let click = [input::PickAction::Select([10.0, 10.0])];
    assert_eq!(
        pickcache::unindexed(&click, idle.index(), idle.index_seam(&busy_fit)),
        Some(pickcache::NotIndexed::Building),
        "so a click in that window is told an index is coming, not that \
         none is being built",
    );
}

// --- the pairing sweep ----------------------------------------------

#[test]
fn the_feature_tree_reads_the_landed_pair_not_the_shown_document() {
    // The sibling the landed-pair fix missed: a row's badge is a
    // statement about what a run said, so reading it off a document
    // that run never saw describes a run that never happened.
    let tol = Tol::witness();
    let (doc, extrude) = scene::plate_with_hole(tol).expect("the plate authors");
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let before = session.node_rows().len();
    assert!(before >= 2);

    // Hold the seam: submit an edit and do NOT pump, so the document
    // has moved past the landed evaluation.
    session.perform(SessionOp::DeleteNode { node: extrude });
    assert!(session.busy(), "a run is outstanding");
    let rows = session.node_rows();
    let (landed_doc, _) = session.landed_pair().expect("a landed pair");
    assert_eq!(
        rows.len(),
        landed_doc.len(),
        "the graph describes the landed document, which is what is drawn"
    );
    session.pump();
    assert_eq!(
        session.node_rows().len(),
        before - 2,
        "and then it catches up: the extrude and its placement are gone"
    );
}

#[test]
fn opening_a_document_drops_the_previous_ones_landed_run() {
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    assert!(session.landed_pair().is_some());

    let dir = std::env::temp_dir().join("gui2-frame-open");
    std::fs::create_dir_all(&dir).expect("a scratch dir");
    let path = dir.join("plate.pncad");
    let mut session = session;
    let saved = session.perform(SessionOp::Save(path.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);

    let opened = session.perform(SessionOp::Open(path.clone()));
    assert!(opened.refusal.is_none(), "{:?}", opened.refusal);
    // Before the new run lands there is NO pair: the old one answered
    // the previous document and would have rendered its graph and
    // resolved the new document's names against it.
    assert!(
        session.landed_pair().is_none(),
        "the previous document's run does not describe this one"
    );
    assert!(session.product_fault().is_none());
    assert!(
        session
            .node_rows()
            .iter()
            .all(|row| matches!(row.status, viewer::nodes::RowStatus::Unevaluated))
    );
    session.pump();
    assert!(session.landed_pair().is_some(), "and the fresh run lands");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_well_formed_product_reports_no_fault_and_the_verdict_is_computed_once() {
    // The gather's verdict (which channel reports which class is
    // `frame::badge_site`'s). Nothing in the gallery refuses, so the
    // row asserts the honest half: the verdict exists, is `None` for a
    // good document, and is `None` before anything lands (which is not
    // the same as "well formed").
    let tol = Tol::witness();
    let (doc, _) = scene::plate_with_hole(tol).expect("the plate authors");
    let mut session = DocSession::inline(doc, tol);
    assert!(session.landed_pair().is_none());
    assert!(session.product_fault().is_none());
    session.pump();
    assert!(session.landed_pair().is_some());
    assert!(
        session.product_fault().is_none(),
        "the plate's product gathers: {:?}",
        session.product_fault()
    );
}

// --- the conversion's one home --------------------------------------

#[test]
fn the_pixel_to_ndc_conversion_round_trips_and_flips_y_once() {
    let viewport = ViewportSize {
        width_px: 800.0,
        height_px: 600.0,
    };
    // The corners, named: top-left is (−1, +1) because pixels count
    // down and normalized device coordinates count up.
    assert_eq!(viewport.ndc_of([0.0, 0.0]), Some([-1.0, 1.0]));
    assert_eq!(viewport.ndc_of([800.0, 600.0]), Some([1.0, -1.0]));
    assert_eq!(viewport.ndc_of([400.0, 300.0]), Some([0.0, 0.0]));
    for px in [[0.0, 0.0], [123.0, 45.0], [800.0, 600.0]] {
        let ndc = viewport.ndc_of(px).expect("a positive area");
        let back = viewport.cursor_of(ndc).expect("a positive area");
        assert!((back[0] - px[0]).abs() < 1e-9 && (back[1] - px[1]).abs() < 1e-9);
    }
    let empty = ViewportSize {
        width_px: 0.0,
        height_px: 600.0,
    };
    assert_eq!(empty.ndc_of([1.0, 1.0]), None);
    assert_eq!(empty.cursor_of([0.0, 0.0]), None);

    // And the camera's un-projection agrees with it, because it goes
    // through it: the pane centre is the view axis.
    let camera: Camera = common::framed(4.0 / 3.0);
    let ray = camera
        .ray_through([400.0, 300.0], viewport)
        .expect("the centre un-projects");
    let forward = camera.forward();
    assert!((ray.dir.x - forward.x).abs() < 1e-12);
    assert!((ray.dir.y - forward.y).abs() < 1e-12);
    assert!((ray.dir.z - forward.z).abs() < 1e-12);
}

// --- the refuse-then-offer pair for an unknown variable ------------

/// **The unknown-variable refusal carries its offer, and the frame
/// policies hand both to the chrome.** An expression naming an
/// undeclared variable refuses at the parse door (typo-safety — text
/// never creates a variable); its offer is the lead that prefills
/// the add-variable affordance, and `Refusal::keeps_text` leaves the
/// refused text in its field so acting on the offer does not cost the
/// very expression that raised it.
#[test]
fn an_unknown_parameter_refusal_offers_creation_and_keeps_the_text() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("frame-offer", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.008),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);

    // The frame loop's exact shape: perform the batch, collect the
    // preferred refusal, then ask the policies.
    let batch = vec![SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        text: "margin * 2.0".to_owned(),
    }];
    let mut refusal = None;
    for op in batch.clone() {
        if let Some(next) = session.perform(op).refusal {
            refusal = Refusal::preferred(refusal, next);
        }
    }
    assert_eq!(
        refusal_offers(refusal.as_ref()),
        viewer::recourse::Offers {
            drawn: Vec::new(),
            heard: vec![viewer::recourse::Heard::CreateVariable {
                name: VarName::from_static("margin")
            }],
        },
        "the offer is the heard lead to create the undeclared name"
    );
    assert!(
        refusal.as_ref().is_some_and(Refusal::keeps_text),
        "and the field keeps the text"
    );

    // A parse refusal that names NO variable restores the draft but
    // offers nothing to create.
    let batch = vec![SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        text: "0.008 *".to_owned(),
    }];
    let mut refusal = None;
    for op in batch.clone() {
        if let Some(next) = session.perform(op).refusal {
            refusal = Refusal::preferred(refusal, next);
        }
    }
    assert!(refusal.is_some(), "the malformed text refuses");
    assert_eq!(
        refusal_offers(refusal.as_ref()),
        viewer::recourse::Offers::default()
    );
    assert!(refusal.as_ref().is_some_and(Refusal::keeps_text));

    // And a clean batch offers and restores nothing.
    let batch = vec![SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        text: "8 mm * 2.0".to_owned(),
    }];
    let mut refusal = None;
    for op in batch.clone() {
        if let Some(next) = session.perform(op).refusal {
            refusal = Refusal::preferred(refusal, next);
        }
    }
    assert!(refusal.is_none(), "{refusal:?}");
    assert_eq!(
        refusal_offers(refusal.as_ref()),
        viewer::recourse::Offers::default()
    );
}

/// The offers a refused batch makes, or none for a clean one.
fn refusal_offers(refusal: Option<&Refusal>) -> viewer::recourse::Offers {
    refusal.map_or_else(viewer::recourse::Offers::default, |refused| {
        viewer::recourse::offers(viewer::recourse::Failure::Refused(refused))
    })
}

/// The XDG rules for where preferences live, held as a table.
///
/// Pure like the chooser probe beside it, and for the same reason:
/// the ambient read is one line, and everything that can be WRONG
/// here is the resolution. These rows hold whatever the CI box has in
/// its environment.
#[test]
fn the_preferences_path_follows_the_xdg_rules() {
    use std::ffi::OsStr;
    use std::path::PathBuf;

    let xdg = |c: Option<&str>, h: Option<&str>| {
        platform::prefs_path_in(c.map(OsStr::new), h.map(OsStr::new))
    };
    let tail = PathBuf::from("pncad").join("viewer.toml");

    // Set and non-empty wins outright — $HOME is not consulted.
    assert_eq!(
        xdg(Some("/cfg"), Some("/home/someone")),
        Some(PathBuf::from("/cfg").join(&tail)),
    );
    assert_eq!(
        xdg(Some("/cfg"), None),
        Some(PathBuf::from("/cfg").join(&tail))
    );

    // Unset falls back to $HOME/.config, as the spec says.
    assert_eq!(
        xdg(None, Some("/home/someone")),
        Some(PathBuf::from("/home/someone/.config").join(&tail)),
    );

    // EMPTY counts as unset — the spec says so in as many words, and
    // this is the row that matters: taking `""` as the base would
    // build a RELATIVE path and write preferences into whatever
    // directory the viewer was launched from.
    assert_eq!(
        xdg(Some(""), Some("/home/someone")),
        Some(PathBuf::from("/home/someone/.config").join(&tail)),
        "an empty XDG_CONFIG_HOME is unset, not a relative base",
    );
    // The same trap one variable over.
    assert_eq!(
        xdg(Some(""), Some("")),
        None,
        "an empty HOME is unset too — it would be a relative path as well",
    );

    // With neither, nothing is invented. The caller's store is then
    // unusable and says so, which is how a person learns their
    // preferences are not being kept.
    assert_eq!(xdg(None, None), None);

    // Whatever it resolves to is absolute, which is the property the
    // two empty-string rows above exist to protect.
    for path in [
        xdg(Some("/cfg"), None),
        xdg(None, Some("/home/someone")),
        xdg(Some(""), Some("/home/someone")),
    ]
    .into_iter()
    .flatten()
    {
        assert!(path.is_absolute(), "{} is not absolute", path.display());
    }
}

/// **A superseded free move reaches the line — driven the way the
/// frame loop drives it.**
///
/// The value the session computes here is the one the chrome used to
/// drop. This row fails if it goes silent again, and it is built from
/// a REAL landing — a real mate on a real assembly — because a
/// hand-made report would assert about a shape rather than about the
/// path. Under DI5 a free-move moves a shown space other than the
/// world, so the post is given a space of its own first, and a mate
/// onto the shelf, in the world, places the post into the world: its
/// own space is empty, and the supersession arrives with the edit.
#[test]
fn a_superseded_free_move_is_news_the_ranking_shows() {
    let tol = Tol::witness();
    let bench = asm::bench("framepolicy-supersede", tol);
    let mut session = asm::open_bench(&bench, tol);
    // A copy in a space of its own: the kind the probe moves.
    let own = asm::unpin(&mut session, bench.post_b);

    // The user places the post by hand and COMMITS it — only a
    // committed placement is ever reported superseded.
    for op in [
        SessionOp::BeginFreeMove { node: bench.post_b },
        SessionOp::PreviewFreeMove {
            node: bench.post_b,
            frame: editor_core::test_support::shift([0.04, 0.0, 0.0]).into(),
        },
        SessionOp::CommitFreeMove { node: bench.post_b },
    ] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    }
    assert!(
        crate::common::asm::frame_of(&session, bench.post_b).is_some(),
        "the placement is held, keyed by the post's own space, so there is \
         something to discard"
    );

    // Then they mate it onto the shelf, and that placement is discarded
    // under them by the edit.
    let mate = asm::seat_op(&bench, bench.post_b, asm::middle_seat_values());
    let outcome = common::perform_in_one_change(&mut session, mate.clone());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let report = &outcome.withdrawn;
    let [superseded] = &report.superseded[..] else {
        panic!(
            "exactly one placement is superseded: {:?}",
            report.superseded
        )
    };
    assert_eq!(
        superseded.held,
        viewer::display::Held::Node(bench.post_b),
        "the mate discards the hand placement, named by its instance"
    );
    // The PAYLOAD, not the variant: the variant is what the op this row
    // just performed already implies.
    let AdmissionFault::NotShown {
        node: instance,
        space,
    } = &superseded.cause
    else {
        panic!(
            "a mate emptying the space supersedes with its own fault: {}",
            superseded.cause
        )
    };
    assert_eq!(
        (instance.id(), space.id()),
        (bench.post_b, own),
        "the fault names the same instance, and the space it emptied"
    );
    session.pump();
    assert!(
        session
            .take_landed_withdrawals()
            .iter()
            .all(|report| report.superseded.is_empty()),
        "the landing has nothing to add"
    );

    // What the chrome does with it: the edit's notices, through the one
    // door the frame loop calls.
    let notices: Vec<frame::Message> = frame::withdrawal_notices(report).collect();
    assert_eq!(
        notices.len(),
        1,
        "a mate emptying a probed space withdraws a placement and neither of the \
         other two kinds, so they are silent here rather than absent"
    );
    let verdict = frame::frame_status_untargeted(
        &notices,
        core::slice::from_ref(&mate),
        outcome.refusal.as_ref(),
    );
    let RankedVerdict::Show(message) = verdict else {
        panic!("a discarded placement is news, not silence: {verdict:?}");
    };
    assert!(
        message.text().contains("Instance's free-move moves"),
        "the line names the user's placement that went, by its kind: {message}"
    );
    assert_eq!(
        message.subject(),
        frame::Subject::Document,
        "and it is about the document that superseded it"
    );

    // The counterfactual, so this row is not asserting about a frame
    // where nothing had to survive anything: the SAME frame, with the
    // supersession dropped on the floor as it used to be, clears the
    // line instead of saying any of that.
    assert_eq!(
        frame::frame_status_untargeted(&[], core::slice::from_ref(&mate), outcome.refusal.as_ref()),
        RankedVerdict::Clear,
    );

    // **A refusing sibling op does not take the sentence.** The same
    // frame also carries a drag the user started on the post — which
    // the mate that just landed has put in the world, so it refuses.
    // The refusal is about an op that did nothing, and the same drag
    // says it again; nothing will ever again say that the mate took the
    // placement. Both are on the line, the refusal first. The text is
    // written out, so a rule that drops the supersession, or reorders
    // the two, cannot pass by comparing the line with another
    // rendering of itself.
    let drag = SessionOp::BeginFreeMove { node: bench.post_b };
    let refused = session.perform(drag.clone());
    let refusal = refused
        .refusal
        .as_ref()
        .expect("the premise: a copy in the world refuses a free move");
    let notices: Vec<frame::Message> = notices
        .into_iter()
        .chain(frame::outcome_notices(&refused))
        .collect();
    let RankedVerdict::Show(line) =
        frame::frame_status_untargeted(&notices, &[mate, drag], Some(refusal))
    else {
        panic!("a refusing frame shows its refusal");
    };
    // Two faults, once as why the drag refused and once as why the
    // placement went: two typed values, each rendering itself, which
    // is the join's rule.
    // The space is named by its kind, never its tag (GUI-DESIGN G4).
    let in_the_world = "Instance is in the world, so the free-move \
         probe refuses. Free-move moves another shown space";
    let not_shown = "Instance's free-move moves Space, which is not shown — every body \
         in it is read by an operation and drawn there — so there is no picture of it to move";
    assert_eq!(
        line.text(),
        format!(
            "{in_the_world} \u{2022} free move: a committed placement was discarded — \
             {not_shown}"
        )
    );
}

/// **What rides beside a refusal is news nothing will say again** —
/// the rule `frame::frame_status`'s ranking states, pinned in both
/// directions through the doors the frame loop uses.
///
/// A tool's survival drop and its declined pick arrive through ONE
/// door (`frame::tool_notice`), and the event's arm decides: nothing
/// but the drop's sentence says a held pick was taken and why, so it
/// rides beside the refusal; the declined pick and a panel's refusal
/// are said again by the same pick or click, so they stay under it.
/// The frame and its notices are the same in both halves of the row —
/// only the refusal differs — so what moves is the rule and nothing
/// else.
#[test]
fn a_survival_drop_rides_beside_a_refusal_and_a_declined_pick_does_not() {
    use viewer::blend::BlendEvent;
    use viewer::nodes::DrawnBody;
    use viewer::seats::{Seat, SeatEvent};
    use viewer::tools::{ToolKind, ToolNotice};

    let declined = frame::tool_notice(
        &ToolNotice::Blend(BlendEvent::OtherTarget {
            held: DrawnBody::new(RecipeNodeId::new(0, tagged(3)), 0),
            picked: an_edge_of(RecipeNodeId::new(0, tagged(5))),
        }),
        None,
    );
    let dropped = frame::tool_notice(
        &ToolNotice::Seated {
            tool: ToolKind::Split,
            event: SeatEvent::PickLost {
                seat: Seat::SplitTarget,
                node: viewer::test_support::spoken(RecipeNodeId::new(0, tagged(4)), None),
            },
        },
        None,
    );
    let panel =
        frame::tool_news(&ToolKind::Place.refuses(&"no landed evaluation to derive frames from"));
    let notices = [declined, dropped, panel];
    let acted = [SessionOp::Select(Selection::None)];

    // No refusal: rank 2, every notice, as before.
    let RankedVerdict::Show(all) = frame::frame_status_untargeted(&notices, &acted, None) else {
        panic!("three notices are news");
    };
    assert_eq!(
        all.text(),
        "blend tool: the held edges are on a node not in this document, so the edge of a node \
         not in this document was not taken; cancel to start on another body \u{2022} split \
         tool: the split target pick (a node not in this document) is no longer in the document; \
         the tool dropped it \u{2022} Place: no landed evaluation to derive frames from"
    );

    // A refusal: it, then the drop, and neither of the other two.
    let refusal = Refusal::NothingToDo {
        direction: Step::Undo,
    };
    let RankedVerdict::Show(line) =
        frame::frame_status_untargeted(&notices, &acted, Some(&refusal))
    else {
        panic!("a refusing frame shows its refusal");
    };
    assert_eq!(
        line.text(),
        "nothing to undo \u{2022} split tool: the split target pick (a node not in this document) \
         is no longer in the document; the tool dropped it"
    );
}

/// **Every typed refusal door says whether anything will say it
/// again**, read off each door, then driven through the ranking beside
/// a batch refusal: the ones the same act says again stay under it,
/// and the store's, which nothing is sure to write again, rides.
#[test]
fn every_typed_refusal_door_says_whether_anything_will_say_it_again() {
    let (cursor, pick) = (empty_landed("cursor"), empty_landed("pick"));
    let camera = Camera::framing(Some(scene::plate_bounds()), 16.0 / 9.0).expect("a plate frames");
    let StatusUpdate::Show(fold) = frame::fold_status(&viewer::camera::Folded {
        camera,
        applied: Vec::new(),
        refused: Some((
            CameraOp::Dolly { factor: 0.0 },
            viewer::camera::CameraOpError::NonPositiveDolly { factor: 0.0 },
        )),
    }) else {
        panic!("a refused fold is news");
    };
    let delta = DisplayTolerance::new(0.0).expect_err("zero is not a δ");
    let store = viewer::prefs::StoreError {
        doing: "write the preferences",
        because: "the disk is full".to_owned(),
    };
    let tied = |t: f64| pncad::select::PickHit {
        name: StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, tagged(3)),
            path: vec![],
        },
        node: RecipeNodeId::new(0, tagged(3)),
        body: 0,
        t,
        point: Point3::new(0.0, 0.0, t),
    };
    let cases = [
        ("a refused camera move", fold, frame::Retold::Again),
        (
            "a pick tied between faces",
            frame::pick_refusal(
                &pickindex::PickError::HitTest(HitTestError::Ambiguous {
                    hits: vec![tied(1.0), tied(1.0)],
                }),
                (&pick.0, &pick.1),
            ),
            frame::Retold::Again,
        ),
        (
            "a pick the camera could not un-project",
            frame::pick_refusal(
                &pickindex::PickError::Camera(viewer::camera::CameraError::NotFinite {
                    what: "x",
                    value: f64::NAN,
                }),
                (&pick.0, &pick.1),
            ),
            frame::Retold::Again,
        ),
        (
            "a pick against an index still building",
            frame::unindexed_refusal(&pickcache::NotIndexed::Building),
            frame::Retold::Again,
        ),
        (
            "a δ the display refused",
            frame::delta_refusal(&delta),
            frame::Retold::Again,
        ),
        (
            "a δ field holding something that is not a number",
            frame::delta_not_a_number("2,5", &"2,5".parse::<f64>().expect_err("not a number")),
            frame::Retold::Again,
        ),
        (
            "the picking paths disagreeing",
            idpass::Disagreement {
                from_gpu: idpass::IdAnswer::Refused(PatchNameFault::Nothing),
                from_ray: Vec::new(),
            }
            .notice((&cursor.0, &cursor.1)),
            frame::Retold::Again,
        ),
        (
            "a refusal among the notices",
            frame::refusal_message_untargeted(&Refusal::NothingToDo {
                direction: Step::Redo,
            }),
            frame::Retold::Again,
        ),
        (
            "a preferences store that could not write",
            frame::store_refusal(&store),
            frame::Retold::Never,
        ),
    ];
    for (what, message, retold) in &cases {
        assert_eq!(message.retold(), *retold, "{what}");
    }

    let notices: Vec<frame::Message> = cases.into_iter().map(|(_, message, _)| message).collect();
    let refusal = Refusal::NothingToDo {
        direction: Step::Undo,
    };
    let RankedVerdict::Show(line) =
        frame::frame_status_untargeted(&notices, &[SessionOp::Undo], Some(&refusal))
    else {
        panic!("a refusing frame shows its refusal");
    };
    assert_eq!(
        line.text(),
        "nothing to undo \u{2022} preferences: could not write the preferences (the disk is \
         full)"
    );
}

/// **A refusal that arrives as a NOTICE stays under a batch refusal.**
/// `frame::refusal_message` is the one door for a refusal by either
/// route, and a refusal is news the same act says again — so a typed
/// value the chrome refused before any op could carry it does not
/// ride beside the refusal an op in the same frame met. The frame
/// shows one refusal, as `Refusal::preferred` keeps one of an op
/// batch's.
#[test]
fn a_refusal_among_the_notices_stays_under_the_batch_refusal() {
    let noticed = frame::refusal_message_untargeted(&Refusal::NothingToDo {
        direction: Step::Redo,
    });
    assert_eq!(noticed.retold(), frame::Retold::Again);
    let refusal = Refusal::NothingToDo {
        direction: Step::Undo,
    };
    let RankedVerdict::Show(line) = frame::frame_status_untargeted(
        core::slice::from_ref(&noticed),
        &[SessionOp::Undo],
        Some(&refusal),
    ) else {
        panic!("a refusing frame shows its refusal");
    };
    assert_eq!(line.text(), "nothing to undo");
}

/// **Every arm of every tool's event vocabulary answers for itself.**
/// `a_survival_drop_rides_beside_a_refusal_and_a_declined_pick_does_not`
/// drives two of them through the ranking; this one
/// reads the answer off each of them, so an arm that flips sides
/// goes red by name rather than waiting for a frame that happens to
/// carry it beside a refusal.
#[test]
fn every_tool_event_says_whether_anything_will_say_it_again() {
    use editor_core::{Resolution, ResolveIndeterminate};
    use pncad::document::MateSide;
    use viewer::blend::BlendEvent;
    use viewer::nodes::DrawnBody;
    use viewer::placement::PlacementEvent;
    use viewer::seats::{Seat, SeatEvent};
    use viewer::session::FaceSelection;
    use viewer::tools::{ToolKind, ToolNotice};

    let target = DrawnBody::new(RecipeNodeId::new(0, tagged(3)), 0);
    let face = StableName {
        kind: EntityKind::Face,
        node: RecipeNodeId::new(0, tagged(3)),
        path: vec![],
    };
    let cases = [
        (
            "mate: a held pick lost",
            ToolNotice::Place(PlacementEvent::PickLost {
                row: viewer::placement::RowAt {
                    row: 0,
                    mate: 1,
                    pair: None,
                },
                side: MateSide::To,
                seat: viewer::placement::MateSeat::One,
                pick: viewer::nodes::HeldPick::new(
                    &pncad::document::Doc::empty_derived("cases", Tol::witness()),
                    viewer::placement::MatePick::Face(FaceSelection {
                        name: face.clone(),
                        node: RecipeNodeId::new(0, tagged(3)),
                        body: 0,
                    }),
                ),
                resolution: Box::new(Resolution::Indeterminate(ResolveIndeterminate {
                    standing: NodeStanding::NotInDocument {
                        node: RecipeNodeId::new(0, tagged(3)),
                    },
                })),
            }),
            frame::Retold::Never,
        ),
        (
            "seated: a held pick lost",
            ToolNotice::Seated {
                tool: ToolKind::Boolean,
                event: SeatEvent::PickLost {
                    seat: Seat::Member,
                    node: viewer::test_support::spoken(RecipeNodeId::new(0, tagged(3)), None),
                },
            },
            frame::Retold::Never,
        ),
        (
            "blend: the target lost",
            ToolNotice::Blend(BlendEvent::TargetLost {
                target,
                node: pncad::document::SpokenNode::absent(target.node()),
                edges: 4,
            }),
            frame::Retold::Never,
        ),
        (
            "blend: held edges lost",
            ToolNotice::Blend(BlendEvent::EdgesLost {
                target,
                names: vec![face.clone()],
                picks: 1,
                kept: 2,
            }),
            frame::Retold::Never,
        ),
        (
            "blend: a pick on another body declined",
            ToolNotice::Blend(BlendEvent::OtherTarget {
                held: target,
                picked: an_edge_of(RecipeNodeId::new(0, tagged(5))),
            }),
            frame::Retold::Again,
        ),
        (
            "blend: the all-edges door found none",
            ToolNotice::Blend(BlendEvent::NoEdgesOnTarget { target }),
            frame::Retold::Again,
        ),
        (
            "blend: the all-edges door's target draws edges the index cannot name",
            ToolNotice::Blend(BlendEvent::EdgesUnnamed {
                refused: unnamed_on(target),
            }),
            frame::Retold::Again,
        ),
        (
            "blend: an edge pick with no index declined",
            ToolNotice::Blend(BlendEvent::Unindexed {
                picked: an_edge_of(target.node()),
                why: viewer::pickcache::NotIndexed::Absent,
            }),
            frame::Retold::Again,
        ),
        (
            "blend: an edge pick whose rim the index could not answer declined",
            ToolNotice::Blend(BlendEvent::RimUnanswered {
                fault: editor_core::resolve::RimNameFault::Stale {
                    node: target.node(),
                    body: 0,
                },
            }),
            frame::Retold::Again,
        ),
        (
            "blend: the all-edges door's target has no value",
            ToolNotice::Blend(BlendEvent::TargetHasNoValue {
                target,
                standing: NodeStanding::Failed {
                    node: target.node(),
                },
            }),
            frame::Retold::Again,
        ),
    ];
    for (what, notice, retold) in cases {
        assert_eq!(frame::tool_notice(&notice, None).retold(), retold, "{what}");
    }
}

/// **A panel's refusal is document news in its panel's words**, and
/// the same click says it again. One seated tool and every form: the
/// form's name is the sentence's opening, so a form worded as another
/// goes red by name, and a form added without a row here goes red on
/// the count.
#[test]
fn a_panel_refusal_opens_with_its_panels_name_and_is_said_again() {
    use viewer::tools::{FormKind, ToolKind};

    let why = "the distance is not a number";
    let forms = [
        (FormKind::Extrude, "extrude: the distance is not a number"),
        (FormKind::Revolve, "revolve: the distance is not a number"),
        (FormKind::Tube, "tube: the distance is not a number"),
        (
            FormKind::EditSteps,
            "edit profile: the distance is not a number",
        ),
        (FormKind::Label, "label: the distance is not a number"),
    ];
    assert_eq!(forms.len(), FormKind::ALL.len(), "every form has a row");
    let cases = forms
        .into_iter()
        .map(|(form, text)| (format!("{form:?}"), form.refuses(&why), text))
        .chain([(
            "a seated tool".to_owned(),
            ToolKind::Split.refuses(&why),
            "split tool: the distance is not a number",
        )]);
    for (what, refusal, text) in cases {
        let message = frame::tool_news(&refusal);
        assert_eq!(message.text(), text, "{what}: the panel's words");
        assert_eq!(
            message.subject(),
            frame::Subject::Document,
            "{what}: a refusal at a panel's button answers an act aimed at the document"
        );
        assert_eq!(
            message.retold(),
            frame::Retold::Again,
            "{what}: the same click says it again"
        );
    }
}

/// **Every kind of withdrawal rides beside a refusal**, each by its own
/// arm: a superseded placement, a dropped hide and a killed drag are
/// each worded once, here, and a refusal in the same frame does not
/// take the sentence. `a_superseded_free_move_is_news_the_ranking_shows`
/// drives one of the three on a real assembly; this one holds all
/// three, so a kind that stopped riding goes red by name.
#[test]
fn every_withdrawal_kind_rides_beside_a_refusal() {
    let gone = |node: u64| Withdrawn {
        held: viewer::display::Held::Node(RecipeNodeId::new(0, tagged(node))),
        cause: AdmissionFault::NoSuchNode {
            node: SpokenNode::absent(RecipeNodeId::new(0, tagged(node))).into(),
        },
    };
    let report = PruneReport {
        superseded: vec![gone(4)],
        dropped_hides: vec![gone(5)],
        dropped_shows: vec![gone(7)],
        killed_gesture: Some(gone(6)),
    };
    let notices: Vec<frame::Message> = frame::Withdrawal::all(&report)
        .map(|withdrawal| {
            assert_eq!(
                withdrawal.notice().retold(),
                frame::Retold::Never,
                "{:?}",
                withdrawal.kind
            );
            withdrawal.notice()
        })
        .collect();
    assert_eq!(notices.len(), 4, "one notice per kind");

    let refusal = Refusal::NothingToDo {
        direction: Step::Undo,
    };
    let RankedVerdict::Show(line) =
        frame::frame_status_untargeted(&notices, &[SessionOp::Undo], Some(&refusal))
    else {
        panic!("a refusing frame shows its refusal");
    };
    assert_eq!(
        line.text(),
        "nothing to undo \u{2022} free move: a committed placement was discarded — node is not \
         in the document \u{2022} hide: a hide was dropped with what it was on — node is not in \
         the document \u{2022} show: a show was dropped with what it was on — node is not in the \
         document \u{2022} free move: the drag in flight was ended — node is not in the document"
    );
}

/// **The δ badge reads in the working notation's length unit**, the
/// label and the sentence behind it both: the same budget δ is
/// `1 mm` in a millimetre notation and `0.001 m` in a metre one, so a
/// badge that kept a fixed unit reds on one of the two.
#[test]
fn the_delta_badge_reads_in_the_working_length_unit() {
    let budget = FittedDelta {
        delta: DisplayTolerance::new(1.0e-3).expect("a positive δ"),
        requested: DisplayTolerance::new(1.0e-6).expect("a positive δ"),
        requested_cost: Some(9.0e6),
        probe_triangles: 137_000,
        largest_probe: 125_000,
        stop: scene::ProbeStop::Converged,
    };
    let in_mm = frame::delta_badge(Some(&budget), MM).expect("this state badges");
    assert_eq!(in_mm.label(), "δ 1 mm chosen");
    assert!(
        in_mm
            .detail()
            .is_some_and(|detail| detail.starts_with("opened at δ = 1 mm: 0.001 mm needs")),
        "{:?}",
        in_mm.detail()
    );
    let in_m = frame::delta_badge(Some(&budget), M).expect("this state badges");
    assert_eq!(in_m.label(), "δ 0.001 m chosen");
    assert!(
        in_m.detail()
            .is_some_and(|detail| detail.starts_with("opened at δ = 0.001 m: 1e-6 m needs")),
        "{:?}",
        in_m.detail()
    );
}

/// An edge pick on `node` whose name says nothing past its kind: `the
/// edge of <node>`.
fn an_edge_of(node: RecipeNodeId) -> viewer::session::EdgeSelection {
    viewer::session::EdgeSelection {
        name: StableName {
            kind: EntityKind::Edge,
            node,
            path: vec![],
        },
        node,
        body: 0,
    }
}
