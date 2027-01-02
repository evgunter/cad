//! **What a failure offers, through the session** (`viewer::recourse`):
//! a check's Commit is one click and one undo and quiets its finding; a
//! Lead seats the assertion tool with what the finding determines; a
//! run that is not the committed document's offers no document edit;
//! and every offer is filled from what the kernel minted, never from a
//! finding's raw cell names.
//!
//! The scenes are two 20 × 20 × 10 mm blocks along `x`, each placed into
//! the world once: touching, an at-rest coincidence of the two walls the
//! lint reports until an assertion says it; or overlapping, an
//! interference.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{
    AssertionRelation, CarriedAssertion, CheckEvidence, CheckFinding, Doc, Node, PairMeasure,
    ProfileProgram, ProgramArcData, RecipeNodeId, Speaker,
};
use pncad::geom_core::Tol;
use viewer::combine::AssertionTool;
use viewer::recourse::{Failure, Lead, Offer, REEVALUATE, offers};
use viewer::session::{AssertedClaim, AssertedSeat, DocSession, SessionOp};
use viewer::test_support::{
    CLEARANCE_SIDE as SIDE, finding_offers, inserted, len, placed, rectangle,
};

/// **Two blocks along `x`, the second's left wall at `x = at`**, each
/// placed into the world once: the session, landed.
pub(crate) fn blocks(tol: Tol, at: f64) -> DocSession {
    let mut doc = Doc::<ProfileProgram>::empty_derived("two-blocks", tol);
    for x in [0.0, at] {
        let (with, profile) = inserted(&doc, rectangle([x, 0.0], SIDE, SIDE), tol);
        let (with, block) = inserted(
            &with,
            Node::Extrude {
                profile: profile.into(),
                distance: len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let (with, _) = placed(&with, block, tol);
        doc = with;
    }
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    session
}

/// The landed report's findings, with what each offers, while the run
/// is the committed document's.
fn offered(session: &mut DocSession) -> Vec<(CheckFinding, Vec<Offer>)> {
    let offers = session
        .tried_out(|session| finding_offers(session.whole_run()))
        .expect("the landed run is the committed one");
    let report = session.checks().expect("the registry ran");
    assert!(report.pending.is_empty(), "the inline door settled");
    report.findings.iter().cloned().zip(offers).collect()
}

/// The Checks window's rows, each offer tried.
fn check_rows(session: &mut DocSession) -> Vec<viewer::frame::CheckRow> {
    session.tried_out(|session| {
        let landed = session.landed_pair().expect("landed");
        let report = session.checks().expect("the registry ran");
        viewer::frame::check_rows(report, landed, session.whole_run())
    })
}

/// Perform `op`, landing it: its outcome's node.
fn performed(session: &mut DocSession, op: SessionOp) -> RecipeNodeId {
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    outcome.made.expect("an assertion is a node")
}

/// The loud findings of `session` that `matches` picks, by the subject
/// and evidence kind they are about.
fn loud(session: &DocSession, matches: impl Fn(&CheckFinding) -> bool) -> Vec<CheckFinding> {
    session
        .checks()
        .expect("the registry ran")
        .findings
        .iter()
        .filter(|f| matches(f) && f.quiet.is_none())
        .cloned()
        .collect()
}

fn is_coincidence(f: &CheckFinding) -> bool {
    matches!(f.evidence, CheckEvidence::UnprovenCoincidence { .. })
}

fn is_interference(f: &CheckFinding) -> bool {
    matches!(f.evidence, CheckEvidence::Interference { .. })
}

/// **Every Commit a coincidence offers is the kernel's own assertion,
/// one click and one undo, and the finding goes quiet** — the shape of
/// the kernel's law (`every_offered_assertion_quiets`), run through the
/// viewer's door. For each loud coincidence that offers a Commit:
/// - the op is `AssertQuieting` over exactly the value the finding
///   carries, so no seat is built from its raw cell names (which are
///   keyed by the `⊔` that gathered them and would not resolve);
/// - performed, it is one history step, and the checks run again report
///   the row quiet under the assertion it made;
/// - one undo is the document it started from, and the row loud again.
///
/// The touching walls carry such a claim, so the loop is not vacuous.
///
/// Red if a Commit is filled from anything but the carried value, if it
/// takes two undos, or if it does not quiet its row.
#[test]
fn a_coincidences_commit_is_the_kernels_assertion_one_undo_and_quiets_it() {
    let tol = Tol::witness();
    let mut session = blocks(tol, SIDE);
    let mut checked = 0;
    for (finding, offers) in offered(&mut session) {
        let CheckEvidence::UnprovenCoincidence { quieting, .. } = &finding.evidence else {
            continue;
        };
        let commits: Vec<_> = offers
            .iter()
            .filter_map(|offer| match offer {
                Offer::Commit(commit) => Some(commit.op.clone()),
                Offer::Lead(_) | Offer::Checking(_) | Offer::Unoffered(_) | Offer::LastSaid(_) => {
                    None
                }
            })
            .collect();
        let Some(carried) = quieting.as_ref().filter(|_| finding.quiet.is_none()) else {
            assert!(
                commits.is_empty(),
                "a finding with no claim commits nothing"
            );
            continue;
        };
        assert_eq!(
            commits,
            [SessionOp::AssertQuieting {
                quieting: carried.clone()
            }],
            "the one Commit is the finding's own value"
        );
        let before = session.committed_doc().clone();
        let steps = session.history().len();
        let loud_before = loud(&session, is_coincidence).len();
        let made = performed(&mut session, commits[0].clone());
        assert_eq!(session.history().len(), steps + 1, "one action");
        assert!(
            session
                .checks()
                .expect("checked")
                .findings
                .iter()
                .any(|f| is_coincidence(f) && f.quiet == Some(made)),
            "the row is quiet under the assertion the Commit made"
        );
        assert_eq!(
            loud(&session, is_coincidence).len(),
            loud_before - 1,
            "and it alone went quiet"
        );
        let undone = session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
        session.pump();
        assert!(session.committed_doc().bit_eq(&before), "one undo");
        assert_eq!(
            loud(&session, is_coincidence).len(),
            loud_before,
            "undone, the row is loud again"
        );
        checked += 1;
    }
    assert!(checked >= 1, "the walls' contact offers its claim");
}

/// **A fused pattern whose copies stand apart is a caution that offers
/// its own answer**: the Checks row is about the union, with no Rust name
/// in it, and its one Commit asserts the two pieces. Taken,
/// it is one step, the row is a note naming the assertion and offers
/// nothing more.
///
/// Red if the finding reads as a warning, offers no Commit, or the
/// assertion the Commit makes does not quiet it.
#[test]
fn a_body_in_pieces_is_a_caution_whose_commit_says_the_pieces_are_meant() {
    fn row(session: &mut DocSession) -> viewer::frame::CheckRow {
        let mut rows = check_rows(session);
        assert_eq!(rows.len(), 1, "one finding: {rows:?}");
        rows.remove(0)
    }
    let (mut session, fused) = in_pieces();
    let found = row(&mut session);
    assert_eq!(
        (found.severity, &found.select),
        (
            viewer::frame::CheckSeverity::Caution,
            &viewer::session::Selection::Node(fused)
        )
    );
    let said = found.headline.to_string();
    assert!(
        said.starts_with("Union ") && said.contains("comes out in 2 separate pieces"),
        "{said}"
    );
    assert!(!said.contains("::"), "no Rust name: {said}");
    let [Offer::Commit(commit)] = &found.offers[..] else {
        panic!("one Commit: {:?}", found.offers)
    };
    assert!(
        commit.label.starts_with("Assert solids(") && commit.label.ends_with(") = 2"),
        "{}",
        commit.label
    );
    assert!(!said.contains("assert solids"), "not said twice: {said}");
    let steps = session.history().len();
    let assertion = performed(&mut session, commit.op.clone());
    assert_eq!(session.history().len(), steps + 1, "one action");
    let report = session.checks().expect("checked");
    assert_eq!(report.findings.len(), 1, "{report}");
    assert_eq!(report.findings[0].quiet, Some(assertion), "{report}");
    let quieted = row(&mut session);
    assert_eq!(quieted.severity, viewer::frame::CheckSeverity::Note);
    assert!(quieted.offers.is_empty(), "{:?}", quieted.offers);
}

/// Two blocks apart, fused into one union the product reads.
fn in_pieces() -> (DocSession, RecipeNodeId) {
    let tol = Tol::witness();
    let mut session = DocSession::inline(Doc::empty_derived("in-pieces", tol), tol);
    let block = common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    let fused = common::session_insert(
        &mut session,
        SessionOp::AddFusedPattern {
            input: block.into(),
            count: 2,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.05),
            },
        },
    );
    session.pump();
    let shipped = session.perform(SessionOp::AddToProduct {
        node: fused,
        body: None,
    });
    assert!(shipped.refusal.is_none(), "{:?}", shipped.refusal);
    session.pump();
    (session, fused)
}

/// [`in_pieces`] with its two asserted, then a third block in the row:
/// the count fails, and its finding carries the change.
pub(crate) fn miscounted() -> (DocSession, RecipeNodeId, pncad::document::Recount) {
    fn carried(session: &DocSession) -> CarriedAssertion<'_> {
        let report = session.checks().expect("checked");
        (report.findings.iter())
            .find_map(CheckFinding::carried_assertion)
            .expect("the union carries one")
    }
    let (mut session, _) = in_pieces();
    let CarriedAssertion::Claim(claim) = carried(&session) else {
        panic!("a first count is a new assertion")
    };
    let quieting = claim.clone();
    let assertion = performed(&mut session, SessionOp::AssertQuieting { quieting });
    let doc = session.committed_doc();
    let index = (doc.var_ids().into_iter())
        .find(|&var| doc.var(var).is_some_and(|v| v.def().index().is_some()))
        .expect("the pattern's index");
    let more = session.perform(SessionOp::SetVariable {
        var: index,
        value: viewer::props::SlotValue::Count(3),
    });
    assert!(more.refusal.is_none(), "{:?}", more.refusal);
    session.pump();
    let CarriedAssertion::Recount(recount) = carried(&session) else {
        panic!("a count that fails is changed")
    };
    let recount = recount.clone();
    (session, assertion, recount)
}

/// **A count already asserted of the body is changed, not said again**:
/// the row's one Commit is "Change solids(…) = 2 to 3", one undo, the
/// assertion the same node with its label kept; the finding is quiet and
/// the assertion holds. Taken twice it is refused.
///
/// Red if the button writes a second assertion beside the one that fails,
/// or relabels it.
#[test]
fn a_failing_count_is_offered_its_new_number() {
    let (mut session, assertion, recount) = miscounted();
    assert_eq!(recount.assertion(), assertion);
    let rows = check_rows(&mut session);
    let changes: Vec<_> = (rows.iter().flat_map(|row| &row.offers))
        .filter_map(|offer| match offer {
            Offer::Commit(commit) => Some(commit.clone()),
            Offer::Lead(_) | Offer::Checking(_) | Offer::Unoffered(_) | Offer::LastSaid(_) => None,
        })
        .collect();
    let [change] = &changes[..] else {
        panic!("one Commit: {rows:?}")
    };
    assert!(
        change.label.starts_with("Change solids(") && change.label.ends_with(") = 2 to 3"),
        "{}",
        change.label
    );
    assert_eq!(change.op, SessionOp::Recount { recount });

    let before = session.committed_doc().clone();
    let steps = session.history().len();
    let made = session.perform(change.op.clone());
    assert!(made.refusal.is_none(), "{:?}", made.refusal);
    session.pump();
    assert_eq!(session.history().len(), steps + 1, "one action");
    let doc = session.committed_doc();
    assert_eq!(doc.ids(), before.ids(), "nothing is written beside it");
    assert_eq!(doc.label(assertion), before.label(assertion));
    let report = session.checks().expect("checked");
    assert_eq!(report.findings.len(), 1, "{report}");
    assert_eq!(report.findings[0].quiet, Some(assertion), "{report}");
    let again = session.perform(change.op.clone());
    assert!(
        matches!(
            again.refusal,
            Some(viewer::session::Refusal::ClaimHeld { .. })
        ),
        "{:?}",
        again.refusal
    );
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert_eq!(session.committed_doc().ids(), before.ids());
}

/// **The Checks window says the coincidence once**: where its Commit is
/// drawn, the row's sentence leaves the assertion out of its recourse
/// and the control's label is the claim; where the run is not the
/// committed document's, no control is drawn and the sentence says the
/// assertion in words.
///
/// Red if the row prints the recourse it draws as a control, or drops
/// the words when it draws none.
#[test]
fn a_coincidence_drawn_with_its_commit_is_not_said_twice() {
    let tol = Tol::witness();
    let mut session = blocks(tol, SIDE);
    // The session's own report and landed document: a clone of the
    // report is another value, and `Current` offers on its own only.
    fn row(session: &mut DocSession) -> viewer::frame::CheckRow {
        check_rows(session)
            .into_iter()
            .find(|row| row.headline.to_string().contains("rests against"))
            .expect("the walls' contact has a row")
    }
    let drawn = row(&mut session);
    let [Offer::Commit(commit)] = &drawn.offers[..] else {
        panic!("the contact offers its claim: {:?}", drawn.offers)
    };
    assert!(
        commit.label.starts_with("Assert Gap("),
        "the control is the claim: {}",
        commit.label
    );
    assert!(
        !drawn.headline.to_string().contains("assert"),
        "the headline beside the control does not say it again: {}",
        drawn.headline
    );
    // A run outstanding: the row is the landed one's, said whole.
    let again = session.perform(SessionOp::Reevaluate);
    assert!(again.refusal.is_none(), "{:?}", again.refusal);
    assert!(session.whole_run().is_none(), "the run is outstanding");
    let words = row(&mut session);
    assert!(words.offers.is_empty(), "an outstanding run offers nothing");
    assert!(
        words.headline.to_string().ends_with(", or assert it"),
        "with no control, the assertion is said: {}",
        words.headline
    );
    let others = "Recourse: build them as one construction";
    assert!(
        drawn.headline.to_string().contains(others) && words.headline.to_string().contains(others),
        "the acts no control takes are said either way: {}",
        drawn.headline
    );
    for row in [&drawn, &words] {
        assert!(
            row.whole.to_string().contains("assert Gap(")
                && row.whole.to_string().contains("margin"),
            "the fold keeps the whole: {}",
            row.whole
        );
        assert!(
            !row.headline.to_string().contains("margin"),
            "the headline holds none of what it stands on: {}",
            row.headline
        );
    }
}

/// **A run that is not the committed document's offers no document
/// edit**: after an edit and before its run lands, no finding, product
/// fault or node row offers anything, and the Checks rows draw no
/// control; re-evaluating is offered whatever the run. Once the run
/// lands, the offers are back, read off it.
///
/// Red if any offer is read off the older run.
#[test]
fn a_stale_run_offers_no_document_editing_op() {
    let tol = Tol::witness();
    let mut session = blocks(tol, SIDE);
    assert!(
        offered(&mut session)
            .iter()
            .any(|(_, offers)| !offers.is_empty()),
        "the premise: the landed run offers"
    );
    let commit = offered(&mut session)
        .into_iter()
        .find_map(|(_, offers)| match offers.into_iter().next()? {
            Offer::Commit(commit) => Some(commit.op),
            Offer::Lead(_) | Offer::Checking(_) | Offer::Unoffered(_) | Offer::LastSaid(_) => None,
        })
        .expect("a Commit");
    let outcome = session.perform(commit);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        session.whole_run().is_none(),
        "the edit's run is outstanding"
    );
    assert_eq!(
        session.tried_out(|session| finding_offers(session.whole_run())),
        None,
        "no finding offers"
    );
    assert!(
        session
            .tried_out(|session| viewer::test_support::product_commits(session.whole_run()))
            .is_empty(),
        "no product fault offers"
    );
    assert!(
        session.node_rows().iter().all(|row| row.offers.is_empty()),
        "no node row offers"
    );
    let rows = check_rows(&mut session);
    assert!(
        rows.iter().all(|row| row.offers.is_empty()),
        "the Checks rows draw no control"
    );
    let [Offer::Commit(again)] = &offers(Failure::Canceled).drawn[..] else {
        panic!("a cancel offers re-evaluating")
    };
    assert_eq!(
        (again.label.as_str(), &again.op),
        (REEVALUATE, &SessionOp::Reevaluate)
    );
    session.pump();
    assert!(session.whole_run().is_some(), "landed, the run is current");
    assert!(
        session
            .tried_out(|session| finding_offers(session.whole_run()))
            .is_some(),
        "and offers are read off it"
    );
}

/// **An interference's Lead seats the assertion tool with the pair the
/// kernel minted, and leaves the bound to the person**: the lead carries
/// exactly the finding's opposed pair; the tool it opens holds the
/// pair's two references, outer then inner, and commits a `Gap` over
/// them; with the bound the person types below the overlap's depth it
/// quiets the finding, in one undo.
///
/// Red if the lead is built from anything but the carried pair, the
/// tool seats anything else or in another order, or the authored `Gap`
/// does not quiet the overlap.
#[test]
fn an_interferences_lead_seats_its_pair_and_the_persons_bound_quiets_it() {
    let tol = Tol::witness();
    // The blocks overlap 2 mm along x.
    let mut session = blocks(tol, SIDE - 0.002);
    let leads: Vec<_> = offered(&mut session)
        .into_iter()
        .filter(|(finding, _)| is_interference(finding) && finding.quiet.is_none())
        .map(|(finding, offers)| {
            let CheckEvidence::Interference { finding } = &finding.evidence else {
                unreachable!("filtered to an interference")
            };
            let carried = finding
                .quieting
                .clone()
                .expect("the overlap carries its pair");
            let [Offer::Lead(Lead::AssertGap { pair, label })] = &offers[..] else {
                panic!("the overlap offers its lead alone: {offers:?}")
            };
            assert_eq!(**pair, carried, "the lead is the finding's own pair");
            assert!(
                label.starts_with("Assert a negative Gap between "),
                "{label}"
            );
            carried
        })
        .collect();
    let [pair] = &leads[..] else {
        panic!("one loud overlap: {leads:?}")
    };

    let tool = AssertionTool::led(pair);
    let by = Speaker::of(session.committed_doc());
    let line = viewer::nodes::said(&tool.line(by));
    for reference in &pair.references {
        let name = reference
            .name()
            .unwrap_or_else(|| panic!("a face is a cell's reference: {reference:?}"));
        let said = viewer::nodes::said(&pncad::document::sentence!(by.unread().name(name)));
        assert!(line.contains(&said), "the tool says {said}: {line}");
    }
    let bound = len(-0.001);
    let op = tool
        .op(AssertedClaim::Value {
            measure: PairMeasure::Gap,
            relation: AssertionRelation::AtMost,
            bound: bound.clone(),
        })
        .expect("both seats are held");
    let [outer, inner] = pair.references.clone();
    assert_eq!(
        op,
        SessionOp::AddAssertion {
            a: AssertedSeat::Minted(outer),
            b: AssertedSeat::Minted(inner),
            claim: AssertedClaim::Value {
                measure: PairMeasure::Gap,
                relation: AssertionRelation::AtMost,
                bound,
            },
        },
        "the tool's seats are the pair's references, outer then inner"
    );
    let steps = session.history().len();
    let made = performed(&mut session, op);
    assert_eq!(session.history().len(), steps + 1, "one action");
    assert!(
        session
            .checks()
            .expect("checked")
            .findings
            .iter()
            .any(|f| is_interference(f) && f.quiet == Some(made)),
        "the person's Gap quiets the overlap"
    );
}

/// **The same Commit taken twice authors one assertion**: the door's own
/// check (`DocSession`'s `AssertQuieting` arm, `Quieting::held_in`)
/// refuses the second, naming the assertion that already says it, and
/// records nothing; one undo then takes back the one.
///
/// Red if the second take authors a second assertion, or refuses
/// anything but `ClaimHeld` naming the first.
#[test]
fn the_same_commit_taken_twice_authors_one_assertion() {
    let tol = Tol::witness();
    let mut session = blocks(tol, SIDE);
    let commit = offered(&mut session)
        .into_iter()
        .find_map(|(_, offers)| match offers.into_iter().next()? {
            Offer::Commit(commit) => Some(commit.op),
            Offer::Lead(_) | Offer::Checking(_) | Offer::Unoffered(_) | Offer::LastSaid(_) => None,
        })
        .expect("the walls' contact commits its claim");
    let steps = session.history().len();
    let first = session.perform(commit.clone());
    assert!(first.refusal.is_none(), "{:?}", first.refusal);
    let made = first.made.expect("an assertion");
    for when in ["before its run lands", "after"] {
        let again = session.perform(commit.clone());
        assert!(
            matches!(&again.refusal,
                Some(viewer::Refusal::ClaimHeld { assertion }) if assertion.id() == made),
            "{when}: the second take names the first: {:?}",
            again.refusal
        );
        assert!(again.committed.is_empty(), "{when}: and records nothing");
        session.pump();
    }
    assert_eq!(session.history().len(), steps + 1, "one assertion");
}

/// **A gesture's scratch preview offers nothing**: once the preview's
/// own run has landed the session is not busy, but that run is of a
/// document the history does not hold, so no finding offers an op.
///
/// Red if `DocSession::whole_run` reads only the generations.
#[test]
fn a_previews_run_offers_no_document_editing_op() {
    let tol = Tol::witness();
    let mut session = blocks(tol, SIDE);
    let extrude = session
        .committed_doc()
        .ids()
        .into_iter()
        .find(|&id| matches!(session.committed_doc().node(id), Some(Node::Extrude { .. })))
        .expect("a block");
    let slot = pncad::document::SlotId::Distance;
    for op in [
        SessionOp::BeginGesture {
            node: extrude,
            slot,
        },
        SessionOp::PreviewGesture {
            node: extrude,
            slot,
            value: 0.012,
        },
    ] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    }
    session.pump();
    assert!(!session.busy(), "the premise: the preview's run landed");
    assert!(
        session.whole_run().is_none(),
        "a preview's run is not current"
    );
    assert_eq!(
        session.tried_out(|session| finding_offers(session.whole_run())),
        None,
        "and nothing offers"
    );
}

/// **The interference row says its Gap once**: drawn with its Lead, the
/// headline's recourse leaves the "assert a negative Gap" clause out and
/// keeps the other acts; with the run outstanding there is no control
/// and the clause is said.
///
/// Red if the interference row prints the act its Lead draws.
#[test]
fn an_interference_drawn_with_its_lead_is_not_said_twice() {
    let tol = Tol::witness();
    let mut session = blocks(tol, SIDE - 0.002);
    let row = |session: &mut DocSession| {
        check_rows(session)
            .into_iter()
            .find(|row| row.headline.to_string().contains(" overlap"))
            .expect("the overlap has a row")
    };
    let clause = "assert a negative Gap";
    let others = "Recourse: move the two apart";
    let drawn = row(&mut session);
    assert!(
        matches!(&drawn.offers[..], [Offer::Lead(Lead::AssertGap { .. })]),
        "{:?}",
        drawn.offers
    );
    let said = drawn.headline.to_string();
    assert!(!said.contains(clause) && said.contains(others), "{said}");
    // Neither placement has a label, and the window shows no tag: each is
    // told by the body it copies.
    let shown = viewer::nodes::said_in(session.committed_doc(), &drawn.headline);
    assert!(
        shown.starts_with("a copy of one Extrude and a copy of another Extrude overlap "),
        "{shown}"
    );
    let again = session.perform(SessionOp::Reevaluate);
    assert!(again.refusal.is_none(), "{:?}", again.refusal);
    let words = row(&mut session);
    assert!(words.offers.is_empty());
    let said = words.headline.to_string();
    assert!(said.contains(clause) && said.contains(others), "{said}");
}

/// **An unused node offers the product door only where it draws a
/// body**: an unused profile draws none and offers nothing; the unused
/// extrude made from it offers **Add to the product** on itself.
///
/// Red if the door is offered on a node the door would refuse.
#[test]
fn an_unused_node_offers_the_product_door_only_where_it_draws_a_body() {
    let tol = Tol::witness();
    let mut session = blocks(tol, 3.0 * SIDE);
    let profile = session.perform(SessionOp::AddProfile {
        loops: vec![
            pncad::document::LoopProgram::circle(-0.05, 0.0, 0.005)
                .expect("a finite circle")
                .into(),
        ],
    });
    assert!(profile.refusal.is_none(), "{:?}", profile.refusal);
    let profile = profile.made.expect("a profile");
    session.pump();
    let unused_of = |session: &mut DocSession, node: RecipeNodeId| {
        offered(session)
            .into_iter()
            .find(|(f, _)| {
                matches!(f.evidence, CheckEvidence::Unused { .. })
                    && f.subject == pncad::document::FindingSubject::Node(node)
            })
            .map(|(_, offers)| offers)
            .unwrap_or_else(|| panic!("{node:?} is reported unused"))
    };
    assert_eq!(
        unused_of(&mut session, profile),
        [],
        "a profile draws no body"
    );
    let extrude = session.perform(SessionOp::AddExtrude {
        profile,
        distance: len(0.01),
    });
    assert!(extrude.refusal.is_none(), "{:?}", extrude.refusal);
    let extrude = extrude.made.expect("an extrude");
    session.pump();
    assert!(
        matches!(&unused_of(&mut session, extrude)[..], [Offer::Commit(commit)]
            if commit.op == SessionOp::AddToProduct { node: extrude, body: None }),
        "the extrude draws its body and offers the door"
    );
}

/// **A failed node offers no product door**: an extrude the run gives
/// no value is still unused, and the Checks window still says so, but
/// it has no body to add: neither its finding nor a stranded product's
/// recourse offers **Add to the product** on it, and the door itself
/// refuses it (`Refusal::NoValue`).
///
/// Red if the door is offered on, or admits, a node whose evaluation
/// failed.
#[test]
fn a_failed_node_offers_no_product_door() {
    let tol = Tol::witness();
    let mut session = blocks(tol, 3.0 * SIDE);
    let profile = session.perform(SessionOp::AddProfile {
        loops: vec![
            pncad::document::LoopProgram::circle(-0.05, 0.0, 0.005)
                .expect("a finite circle")
                .into(),
        ],
    });
    let profile = profile.made.expect("a profile");
    let extrude = session.perform(SessionOp::AddExtrude {
        profile,
        distance: len(0.0),
    });
    assert!(extrude.refusal.is_none(), "{:?}", extrude.refusal);
    let extrude = extrude.made.expect("an extrude");
    session.pump();
    assert!(
        session.run_standing().lacks(extrude),
        "the premise: an extrude of no distance has no value"
    );
    let findings = offered(&mut session);
    let (_, offers) = findings
        .iter()
        .find(|(f, _)| {
            matches!(f.evidence, CheckEvidence::Unused { .. })
                && f.subject == pncad::document::FindingSubject::Node(extrude)
        })
        .expect("the failed extrude is reported unused");
    assert_eq!(offers, &[], "no body, no door");
    // Strand the product — the node it reads deleted under the slot, as
    // an edit of the document — so its recourse offers the bodies drawn
    // outside it.
    let doc = session.committed_doc().clone();
    let product = doc
        .product()
        .and_then(|var| doc.operation_of(var))
        .expect("the product is a node's output");
    let (doc, _) = viewer::test_support::edited(
        &doc,
        pncad::document::DocEdit::DeleteNode { id: product },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    assert!(
        matches!(
            session.product_fault(),
            Some(pncad::document::ProductError::StrandedProduct { .. })
        ),
        "the premise: the slot reads what is gone: {:?}",
        session.product_fault()
    );
    assert!(
        session.run_standing().lacks(extrude),
        "and the extrude still has no value"
    );
    let commits =
        session.tried_out(|session| viewer::test_support::product_commits(session.whole_run()));
    assert!(
        !commits.is_empty(),
        "the premise: the stranded product's recourse offers the other bodies"
    );
    assert!(
        !commits.iter().any(|commit| commit.op
            == SessionOp::AddToProduct {
                node: extrude,
                body: None
            }),
        "and it does not offer the failed extrude: {commits:?}"
    );
    let door = session.perform(SessionOp::AddToProduct {
        node: extrude,
        body: None,
    });
    assert!(
        matches!(&door.refusal, Some(viewer::session::Refusal::NoValue { node }) if node.id() == extrude),
        "and the door itself refuses it: {:?}",
        door.refusal
    );
}

/// **"Declare a cusp here" is a button only where the press clears the
/// failure.** Two profiles whose outline turns straight back on itself at
/// (10, 0): by a turn of a half turn, which the cusp takes the place of,
/// so the press lands and the profile builds; and by a line to a point,
/// which no cusp may be followed by, so the lever is said in words alone.
///
/// Red if the lever is a button without its edit being tried, or the
/// turn is kept after the cusp.
#[test]
fn a_cusp_is_offered_only_where_declaring_it_clears_the_failure() {
    use pncad::document::{DECLARE_A_CUSP, Formula, LoopProgram, ProgramStep, ProgramTarget};
    let tol = Tol::witness();
    let p = |x: f64, y: f64| [len(x / 1000.0), len(y / 1000.0)];
    let to = |x: f64, y: f64| ProgramStep::LineTo(ProgramTarget::Point(p(x, y).into()));
    let drawn = |rest: Vec<ProgramStep<_>>| {
        let mut steps = vec![ProgramStep::Start(p(0.0, 0.0).into()), to(10.0, 0.0)];
        steps.extend(rest);
        steps.push(ProgramStep::LineTo(ProgramTarget::Start));
        let doc = Doc::<ProfileProgram>::empty_derived("a-cusp", tol);
        let (doc, profile) = inserted(
            &doc,
            Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(steps).into()],
                ids: Vec::new(),
                on: None,
            }),
            tol,
        );
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        assert!(session.run_standing().lacks(profile), "the premise");
        let offers = session.tried_out(|session| {
            let current = session.whole_run().expect("landed");
            let ran = current.node(profile).expect("the profile's own failure");
            offers(Failure::Run(ran)).drawn
        });
        (session, profile, offers)
    };
    let (mut session, profile, offers) = drawn(vec![
        ProgramStep::Turn(Formula::turn_over(2).expect("a half turn")),
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point(p(5.0, 5.0).into()),
        }),
    ]);
    let commit = offers
        .iter()
        .find_map(|offer| match offer {
            Offer::Commit(commit) if commit.label.contains("cusp") => Some(commit.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the cusp clears it: {offers:?}"));
    let pressed = session.perform(commit.op);
    assert!(pressed.refusal.is_none(), "{:?}", pressed.refusal);
    session.pump();
    assert!(!session.run_standing().lacks(profile), "the profile builds");

    let (_, _, offers) = drawn(vec![to(5.0, 0.0), to(5.0, 5.0)]);
    assert!(
        offers.iter().any(|offer| matches!(
            offer,
            Offer::Unoffered(words) if words.words() == DECLARE_A_CUSP
        )),
        "{offers:?}"
    );
    assert!(
        !offers.iter().any(|offer| matches!(offer, Offer::Commit(_))),
        "{offers:?}"
    );
}

/// **A face a coincidence finding names is a link that resolves**: the
/// touching blocks' at-rest coincidence, its cells drawn as the Checks
/// window draws them ([`viewer::frame::check_rows`]); each face cell
/// clicked selects a face on a placed copy whose name the landed run
/// resolves. The finding names each cell as the product's `⊔` keys it
/// (`From { read: <the copy's read>, of }`); the copy's own table holds
/// `of`. Red if the link selects the product's spelling on the copy:
/// Properties then reads it as no longer resolving although nothing was
/// edited.
#[test]
fn a_face_a_coincidence_finding_names_selects_a_resolving_face() {
    each_named_face_resolves(SIDE, |row| row.cells);
}

/// **So does a face bounding an overlap**, which the finding's fold
/// names: each of two overlapping blocks' six, clicked, is a face the
/// landed run resolves on the copy whose it is.
#[test]
fn a_face_an_overlap_finding_names_selects_a_resolving_face() {
    each_named_face_resolves(SIDE - 0.002, |row| row.bounds);
}

/// **An overlap that a fillet's own material makes names its two faces as
/// buttons**: an L and a block that stands clear in its corner, assembled, and
/// the corner filled into the block. The row is over the fillet, says that
/// what it adds overlaps another piece, and each button selects a face that
/// resolves there. Red where such an overlap draws no face, or names one as
/// the pieces had it.
#[test]
fn an_overlap_a_fillet_adds_names_its_two_faces() {
    let tol = Tol::witness();
    let ell = pncad::document::LoopProgram::polygon([
        (0.0, 0.0),
        (2.0 * SIDE, 0.0),
        (2.0 * SIDE, SIDE),
        (SIDE, SIDE),
        (SIDE, 2.0 * SIDE),
        (0.0, 2.0 * SIDE),
    ])
    .expect("finite corners");
    let ell = Node::Profile(ProfileProgram {
        loops: vec![ell.into()],
        ids: Vec::new(),
        on: None,
    });
    let near = SIDE * 1.05;
    let mut doc = Doc::<ProfileProgram>::empty_derived("a-fill-into-a-block", tol);
    for profile in [ell, rectangle([near, near], 0.5 * SIDE, 0.5 * SIDE)] {
        let (with, profile) = inserted(&doc, profile, tol);
        let node = Node::Extrude {
            profile: profile.into(),
            distance: len(0.01),
            slide: pncad::document::straight(),
        };
        let (with, block) = inserted(&with, node, tol);
        doc = placed(&with, block, tol).0;
    }
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let joined = common::product_assemble(&session);
    let evaluation = session.evaluation().expect("landed");
    let corner: Vec<_> = pncad::select::all_edges(evaluation, joined)
        .into_iter()
        .filter(|name| {
            pncad::select::edge_frame(evaluation, joined, name).is_ok_and(|pose| {
                pose.axis.x.abs() + pose.axis.y.abs() < 1e-9
                    && (pose.origin.x - SIDE).abs() + (pose.origin.y - SIDE).abs() < 1e-9
            })
        })
        .collect();
    assert_eq!(corner.len(), 1, "the L's inner corner: {corner:?}");
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: joined,
            radius: len(0.5 * SIDE),
            selection: corner,
        },
    );
    session.pump();
    let row = check_rows(&mut session)
        .into_iter()
        .find(|row| viewer::nodes::said(&row.headline).contains("adds to one piece"))
        .expect("the fillet's own overlap is a row");
    let [added, reached] = &row.bounds[..] else {
        panic!("two faces: {:?}", row.bounds)
    };
    assert_ne!(added.label, reached.label);
    for button in [added, reached] {
        let viewer::session::Selection::Face(face) = &button.select else {
            panic!("a face: {button:?}")
        };
        assert_eq!(face.node, fillet, "a face of the fillet's own output");
        let outcome = session.perform(SessionOp::Select(button.select.clone()));
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        let viewer::session::Standing::Face { resolution, .. } = session.standing() else {
            panic!("a face is selected: {:?}", session.standing())
        };
        assert!(
            matches!(
                resolution.as_deref(),
                Some(pncad::select::Resolution::Resolved(_))
            ),
            "{button:?} resolves: {resolution:?}"
        );
    }
}

/// One block placed into the world twice, the second copy slid by `by`
/// along `x`: the session, landed.
fn one_block_twice(tol: Tol, by: f64) -> DocSession {
    let doc = Doc::<ProfileProgram>::empty_derived("one-block-twice", tol);
    let (doc, profile) = inserted(&doc, rectangle([0.0, 0.0], SIDE, SIDE), tol);
    let (doc, block) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, _) = placed(&doc, block, tol);
    let (doc, second) = placed(&doc, block, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    common::moved_to(&mut session, second, [by, 0.0, 0.0]);
    session.pump();
    session
}

/// **Two copies of one body are said as two wherever a row says them**:
/// one block placed twice, overlapping and then flush. Neither placement
/// has a name and the window shows no id, so the headline says two copies,
/// each button is unlike the others, and the assertion's control is
/// labelled by its act alone, since the row has just said the faces.
///
/// Red if a row reads as one body against itself, two buttons read alike,
/// or an overlap's fold says in words the faces its buttons are.
#[test]
fn two_copies_of_one_body_are_said_as_two() {
    let tol = Tol::witness();
    let shown = |session: &DocSession, sentence: &pncad::document::Sentence| {
        viewer::nodes::said_in(session.committed_doc(), sentence)
    };
    let row = |session: &mut DocSession, says: &str| {
        check_rows(session)
            .into_iter()
            .find(|row| viewer::nodes::said(&row.headline).contains(says))
            .unwrap_or_else(|| panic!("a row says {says:?}"))
    };
    let unlike = |buttons: &[viewer::frame::NamedButton]| {
        let labels: std::collections::BTreeSet<&str> =
            buttons.iter().map(|b| b.label.as_str()).collect();
        assert_eq!(labels.len(), buttons.len(), "{buttons:?}");
    };
    let mut session = one_block_twice(tol, SIDE - 0.002);
    let overlap = row(&mut session, " overlap ");
    let said = shown(&session, &overlap.headline);
    assert!(said.starts_with("two copies of Extrude overlap "), "{said}");
    assert_eq!(overlap.bounds.len(), 6, "{:?}", overlap.bounds);
    unlike(&overlap.bounds);
    let whole = shown(&session, &overlap.whole);
    assert!(
        whole.contains("copy 1 of Extrude and copy 2 of Extrude overlap"),
        "{whole}"
    );
    for button in &overlap.bounds {
        assert!(!whole.contains(&button.label), "{whole}");
    }
    assert_eq!(overlap.offers[0].act(), Some("Assert a negative Gap…"));

    let mut session = one_block_twice(tol, SIDE);
    let flush = row(&mut session, " rests against ");
    let said = shown(&session, &flush.headline);
    let [first, second] = &flush.cells[..] else {
        panic!("two faces: {:?}", flush.cells)
    };
    assert!(
        said.starts_with(&format!("{} rests against {} ", first.label, second.label)),
        "{said}"
    );
    assert!(
        first.label.contains("one copy of Extrude")
            && second.label.contains("another copy of Extrude"),
        "{said}"
    );
    assert_eq!(flush.offers[0].act(), Some("Assert that this holds"));
}

/// Every face `named` reads off the rows of two blocks, the
/// second at `at`, selected, resolves.
fn each_named_face_resolves(
    at: f64,
    named: fn(viewer::frame::CheckRow) -> Vec<viewer::frame::NamedButton>,
) {
    let mut session = blocks(Tol::witness(), at);
    let landed = session.landed_pair().expect("landed");
    let faces: Vec<viewer::session::Selection> = viewer::frame::check_rows(
        session.checks().expect("the registry ran"),
        landed,
        session.whole_run(),
    )
    .into_iter()
    .flat_map(named)
    .map(|button| button.select)
    .filter(|select| matches!(select, viewer::session::Selection::Face(_)))
    .collect();
    assert!(!faces.is_empty(), "the finding names faces");
    for face in faces {
        let outcome = session.perform(SessionOp::Select(face.clone()));
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        let viewer::session::Standing::Face { resolution, .. } = session.standing() else {
            panic!("a face is selected: {:?}", session.standing())
        };
        assert!(
            matches!(
                resolution.as_deref(),
                Some(pncad::select::Resolution::Resolved(_))
            ),
            "{face:?} resolves: {resolution:?}"
        );
    }
}

/// **The Checks window lists the most severe finding first**
/// (`frame::check_rows`): two overlapping blocks and a profile nothing
/// reads report an overlap and an unused feature, and the window's rows
/// put the overlap above the note whatever order the report holds them
/// in. Red if the rows follow the report's order where it differs.
#[test]
fn the_checks_window_lists_the_most_severe_finding_first() {
    let tol = Tol::witness();
    let mut session = blocks(tol, 0.5 * SIDE);
    let profile = session.perform(SessionOp::AddProfile {
        loops: vec![
            pncad::document::LoopProgram::circle(-0.05, 0.0, 0.005)
                .expect("a finite circle")
                .into(),
        ],
    });
    assert!(profile.refusal.is_none(), "{:?}", profile.refusal);
    session.pump();
    let report = session.checks().expect("the registry ran");
    let landed = session.landed_pair().expect("landed");
    let in_report: Vec<_> = report
        .findings
        .iter()
        .map(viewer::frame::check_severity)
        .collect();
    let rows: Vec<_> = viewer::frame::check_rows(report, landed, session.whole_run())
        .into_iter()
        .map(|row| row.severity)
        .collect();
    assert!(
        in_report.windows(2).any(|pair| pair[0] < pair[1]),
        "the premise: the report lists a lesser finding before a greater one: {in_report:?}"
    );
    assert!(
        rows.windows(2).all(|pair| pair[0] >= pair[1]),
        "the window lists the most severe first: {rows:?}"
    );
    assert_eq!(rows.len(), in_report.len(), "and every finding once");
}
