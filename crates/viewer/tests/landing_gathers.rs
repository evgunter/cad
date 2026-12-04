//! **One gather per landing**, and the landing's observables around it.
//!
//! `DocSession::land` has four consumers of the document's product —
//! the product's own verdict, the advisory registry, the at-rest badge, and
//! the session itself, which KEEPS the body for the display fit — and
//! each of the first three used to derive it for itself. What replaced
//! that is an ORDER (fault, registry, badge) in which one gather is
//! enough, because only the badge consumes the product; the fourth
//! consumer takes what the badge did not eat. An order is not a thing
//! a reader can see holding, so it is counted: the gather carries a
//! debug-only counter and these rows read the DIFFERENCE across one
//! `land`, or across a read that must not gather at all.
//!
//! The counter is `cfg(debug_assertions)` and so is this suite, so
//! these rows are evidence only where assertions are on. That is every
//! build this repo produces, not only its test builds: the workspace's
//! `[profile.release]` keeps `debug-assertions` ON until publish. What
//! the gate buys is that cargo's own release defaults strip the counter
//! — for a consumer building the crate normally, and for this repo the
//! day that stanza comes out.
#![cfg(debug_assertions)]
// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use std::sync::Arc;

use pncad::document::{
    Doc, DocumentId, Formula, MeasurePrimitive, Node, NodeStanding, ProductError, ProfileDoc,
    ProfileProgram, SitedRef, gathers_on_this_thread,
};
use pncad::geom_core::Tol;
use pncad::workspace::Workspace;
use viewer::evalseam::EvalDone;
use viewer::session::{AtRestBadge, DocSession, Landing, SessionOp};
use viewer::tree::RowStatus;

/// Re-land the result a session already holds, and answer how many
/// times the gather ran while it did.
///
/// Landing a result the session has already landed is the same call on
/// the same inputs — `land` is a pure fold of a finished evaluation
/// into the session — so the count is `land`'s alone. Counting across
/// `pump` instead would fold in the EVALUATION's gathers, and an
/// assembly's evaluation gathers each instantiated part's own product
/// at the seam, which is a different document's and not this claim.
fn gathers_of_one_landing(session: &mut DocSession) -> u64 {
    let evaluation = Arc::clone(
        session
            .evaluation_arc()
            .expect("a result has already landed"),
    );
    let generation = session
        .landed_generation()
        .expect("and the session knows its generation");
    let before = gathers_on_this_thread();
    assert_eq!(
        session.land(EvalDone {
            generation,
            evaluation,
        }),
        Landing::Landed,
        "the re-land is a landing"
    );
    gathers_on_this_thread() - before
}

/// **A1 — a part document lands on one gather**, and carries all three
/// of the landing's results from it: no fault, a report, and the
/// at-rest badge, which reads one body's census as clear.
#[test]
fn a_part_document_lands_on_one_gather() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    assert_eq!(session.pump(), vec![Landing::Landed]);

    assert_eq!(gathers_of_one_landing(&mut session), 1);
    assert!(session.product_fault().is_none(), "the product gathers");
    assert!(session.checks().is_some(), "and the registry reports");
    assert_eq!(
        session.at_rest(),
        Some(&AtRestBadge {
            loud: 0,
            quiet: 0,
            could_not_look: 0
        }),
        "and the at-rest badge reads its census"
    );
}

/// **A1 — a document of instances lands on one gather too**: the
/// registry reads the product, and the at-rest badge reads the
/// registry's report.
#[test]
fn a_document_of_instances_lands_on_one_gather() {
    let tol = Tol::witness();
    let bench = common::asm::bench("docm5-one-gather", tol);
    let mut session = common::asm::open_bench(&bench, tol);

    assert_eq!(gathers_of_one_landing(&mut session), 1);
    assert!(session.product_fault().is_none(), "the product gathers");
    assert!(session.checks().is_some(), "the registry reports");
    assert!(
        matches!(session.at_rest(), Some(AtRestBadge { .. })),
        "and the at-rest badge is taken: {:?}",
        session.at_rest()
    );
}

/// **A plate and a bolt through it, both the document's own bodies**,
/// each placed into the world, so the product is their `⊔` and nothing
/// in the document instantiates a part. The bolt stands inside the
/// plate's footprint and through its thickness, with no face of either
/// on a carrier of the other's: one overlap of their material.
fn plate_and_bolt(tol: Tol) -> Doc<ProfileProgram> {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("plate-and-bolt", tol);
    let (doc, plate_profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, plate) = common::inserted(
        &doc,
        Node::Extrude {
            profile: plate_profile.into(),
            distance: common::len(0.01),
        },
        tol,
    );
    let (doc, bolt_profile) = common::square_profile(&doc, 0.01, tol);
    let (doc, bolt) = common::inserted(
        &doc,
        Node::Extrude {
            profile: bolt_profile.into(),
            distance: common::len(0.04),
        },
        tol,
    );
    let (doc, _) = common::placed_at(&doc, plate, [0.0; 3], tol);
    let (doc, _) = common::placed_at(&doc, bolt, [0.01, 0.01, -0.01], tol);
    assert!(
        !doc.ids()
            .iter()
            .any(|&id| matches!(doc.node(id), Some(Node::InstantiatePart { .. }))),
        "the premise: the document instantiates no part"
    );
    doc
}

/// **A `⊔` of the document's own bodies takes the at-rest badge**, and
/// its interference is on it: the census is each `⊔`'s, whatever the
/// document instantiates.
#[test]
fn a_union_of_the_documents_own_bodies_takes_the_at_rest_badge() {
    let tol = Tol::witness();
    let mut session = DocSession::inline(plate_and_bolt(tol), tol);
    assert_eq!(session.pump(), vec![Landing::Landed]);

    assert!(
        session.product_fault().is_none(),
        "the premise: the product gathers: {:?}",
        session.product_fault()
    );
    assert!(
        matches!(session.at_rest(), Some(AtRestBadge { loud, .. }) if *loud > 0),
        "the bolt's overlap with the plate is on the badge: {:?}",
        session.at_rest()
    );
}

/// **The at-rest badge counts what the census found**: over the plate
/// and bolt, the landing's badge is the kernel's own at-rest findings,
/// run apart from the session, counted loud, quiet and could-not-look.
#[test]
fn the_at_rest_badge_reads_the_censuss_verdict() {
    use pncad::document::{
        CancelToken, CheckEvidence, CheckId, ChecksConfig, EvalOptions, Stop, evaluate, run_checks,
    };
    let tol = Tol::witness();
    let doc = plate_and_bolt(tol);
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let report = run_checks(&doc, &ev, &ChecksConfig::default(), &Stop::default(), tol)
        .expect("the registry runs");
    let census: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.check == CheckId::AtRest)
        .collect();
    let interference = |loud: bool| {
        census
            .iter()
            .filter(|f| {
                matches!(&f.evidence, CheckEvidence::Interference { finding } if finding.is_loud() == loud)
            })
            .count()
    };
    let kernel = AtRestBadge {
        loud: interference(true),
        quiet: interference(false),
        could_not_look: census
            .iter()
            .filter(|f| f.evidence.could_not_look())
            .count(),
    };
    assert!(
        kernel.loud > 0,
        "the premise: the kernel's census finds the overlap: {report}"
    );

    let mut session = DocSession::inline(doc, tol);
    assert_eq!(session.pump(), vec![Landing::Landed]);
    assert_eq!(
        session.at_rest(),
        Some(&kernel),
        "the badge is the census's verdict"
    );
}

/// **The landing's body is handed on, not gathered again**, on a part
/// document. Make `DocSession::landed_body` gather instead of borrow
/// and it goes red on the count.
#[test]
fn a_part_documents_body_is_borrowed_from_its_landing() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    assert_eq!(session.pump(), vec![Landing::Landed]);

    let before = gathers_on_this_thread();
    let solids = session
        .landed_body()
        .expect("a part document's landing keeps its body")
        .solids()
        .count();
    assert_eq!(
        gathers_on_this_thread() - before,
        0,
        "the landing's own gather is the only one"
    );
    assert!(solids > 0, "and it is the drawable body");
}

/// **An assembly keeps its body, whatever its census found.** Two posts
/// seated side by side under the shelf, three ε apart: inside the sliver
/// band, so the census cannot look at the faces they stand off over.
/// That is a could-not-look finding, which refuses nothing, and the landing keeps
/// the product's body all the same.
#[test]
fn an_assembly_keeps_its_body_whatever_its_census_found() {
    let tol = Tol::witness();
    let bench = common::asm::bench("landed-body-assembly", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    let middle = common::asm::SHELF_LENGTH / 2.0;
    let beside = middle + common::asm::POST_SECTION + 3.0 * tol.eps();
    for (post, at) in [(bench.post_a, middle), (bench.post_b, beside)] {
        common::asm::unpin(&mut session, post);
        common::commit_mate_in_one_change(
            &mut session,
            common::asm::seat_op(&bench, post, common::asm::seat_values(at)),
        );
    }
    assert!(
        matches!(
            session.at_rest(),
            Some(AtRestBadge { could_not_look, .. }) if *could_not_look > 0
        ),
        "this row's premise is a census that could not look in the band: {:?}",
        session.at_rest()
    );
    assert!(session.product_fault().is_none(), "the GATHER succeeded");
    let before = gathers_on_this_thread();
    assert!(session.landed_body().is_some(), "and the aggregate is kept");
    assert_eq!(
        gathers_on_this_thread() - before,
        0,
        "handed on, not gathered again"
    );
}

/// **A gather refusal has no body to hand out, and asking does not
/// re-run the refusal.** `None` here means the pair has no product at
/// all, which is what `product_fault` is already saying.
///
/// Make `landed_body` gather when the field is empty and this row goes
/// red on the count, where every other row in this file stays green.
#[test]
fn a_refused_gather_hands_out_no_body_and_gathers_nothing() {
    let tol = Tol::witness();
    let (doc, _extrude, _transform) = common::broken_document(tol);
    let mut session = DocSession::inline(doc, tol);
    assert_eq!(session.pump(), vec![Landing::Landed]);
    assert!(session.product_fault().is_some(), "the gather refuses");

    let before = gathers_on_this_thread();
    assert!(session.landed_body().is_none());
    assert_eq!(
        gathers_on_this_thread() - before,
        0,
        "a refusal is not re-derived by asking for its body"
    );
}

/// **A4 — a gather refusal lands as it always did**: the fault is the
/// gather's own refusal, the report is ABSENT rather than clean ("not
/// checked" is not "checked and fine"), and the landing still costs one
/// gather.
#[test]
fn a_gather_refusal_lands_with_a_fault_and_no_report() {
    let tol = Tol::witness();
    let (doc, _extrude, _moved) = common::broken_document(tol);
    let mut session = DocSession::inline(doc, tol);
    assert_eq!(session.pump(), vec![Landing::Landed]);

    assert_eq!(gathers_of_one_landing(&mut session), 1);
    assert!(
        session.product_fault().is_some(),
        "a placement that did not evaluate is a gather refusal"
    );
    assert!(
        session.checks().is_none(),
        "and the registry has no subject, so there is no report"
    );
    assert!(
        session.at_rest().is_none(),
        "a gather refusal takes no at-rest badge"
    );
}

/// **A4 — a gather refusal the empty-product reading does not claim
/// lands with no report.**
///
/// The row above uses a document whose placed body FAILED, and the
/// registry refuses that on its own precondition — so it cannot see
/// whether the landing's `EmptyProduct` filter is doing anything at
/// all. This one can: the product's placement is deleted, the delete
/// is accepted and strands the product slot's read (D10), and the
/// gather refuses `StrandedProduct` before it reads any value. Widen
/// the filter to `true` and this row goes red where the other stays
/// green.
#[test]
fn a_stranded_product_lands_with_a_fault_and_no_report() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("docm5-stranded-landing", tol);
    let (doc, profile) = common::inserted(&doc, common::square(0.02), tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.02),
        },
        tol,
    );
    let (doc, placement) = common::placed(&doc, extrude, tol);
    let copy = doc.output(placement, 0).expect("the placement's copy");
    let (doc, _) = common::edited(
        &doc,
        pncad::document::DocEdit::DeleteNode { id: placement },
        tol,
    );

    let mut session = DocSession::inline(doc, tol);
    assert_eq!(session.pump(), vec![Landing::Landed]);

    assert_eq!(gathers_of_one_landing(&mut session), 1);
    assert!(
        matches!(
            session.product_fault(),
            Some(ProductError::StrandedProduct { read }) if *read == copy
        ),
        "the premise: the gather refuses naming the stranded read: {:?}",
        session.product_fault()
    );
    assert!(
        session.checks().is_none(),
        "the registry has no subject and says so by reporting nothing"
    );
    assert!(
        viewer::frame::product_badge(session.product_fault(), session.committed_doc()).is_some(),
        "no row holds the read, so the frame is the channel"
    );
    assert!(
        session.at_rest().is_none(),
        "a gather refusal takes no at-rest badge"
    );
}

/// **A4 — a document that denotes no body is not a refusal**
/// (`ProductErrorKind::means_no_body` is that reading). The
/// gather says `EmptyProduct`, which the landing reads as a SUBJECT: the
/// registry runs over it and reports clean. The fault field still
/// carries the gather's answer, and the badge channel is the one that
/// keeps quiet about it (`frame::product_badge`).
#[test]
fn a_document_with_no_body_lands_a_clean_report() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("docm5-empty-landing", tol);
    let mut session = DocSession::inline(doc, tol);
    assert_eq!(session.pump(), vec![Landing::Landed]);

    assert_eq!(gathers_of_one_landing(&mut session), 1);
    assert!(
        matches!(session.product_fault(), Some(ProductError::EmptyProduct)),
        "the gather's own answer: {:?}",
        session.product_fault()
    );
    assert!(
        viewer::frame::product_badge(session.product_fault(), session.committed_doc()).is_none(),
        "which the badge channel deliberately stays quiet about"
    );
    let report = session.checks().expect("the registry still reports");
    assert!(report.findings.is_empty(), "cleanly: {report}");
    assert!(session.at_rest().is_none(), "and there is no badge");
}

/// **An ASSEMBLY with nothing in the world takes no at-rest badge
/// either.** An instance placed into a space of its own is not in the
/// world — the measure read at it places nothing — so the gather says
/// `EmptyProduct` while the document still holds an `InstantiatePart`.
/// The landing reads that refusal as an absence for the registry, and
/// takes no at-rest badge: there is no product for the badge to read.
///
/// This is one instance of the rule the row below witnesses for a
/// refusal proper — a gather refusal takes no at-rest badge, whatever
/// its class. `LandedRun`'s shape already keeps a badge off the
/// refusal; what this row adds is the end-to-end reading at the
/// session's door, over the one class the registry treats as an
/// absence.
#[test]
fn a_body_less_assembly_takes_no_at_rest_badge() {
    let tol = Tol::witness();
    let bench = common::asm::bench("body-less-assembly", tol);
    let mut asm = ProfileDoc::empty(DocumentId::derive("body-less-assembly"), tol);
    let post = common::insert_into(&mut asm, crate::fixture::mated_instance(bench.post), tol);
    let mut asm = crate::fixture::into_new_space(asm, post).0;
    let top = bench.post_top.clone();
    common::insert_into(
        &mut asm,
        Node::measure(&MeasurePrimitive::Distance {
            a: SitedRef::new(post, top.clone()),
            b: SitedRef::new(post, top),
        }),
        tol,
    );
    let path = Workspace::open(&bench.dir)
        .expect("the bench's workspace opens")
        .create(&asm, tol)
        .expect("the assembly stores");
    let mut session = DocSession::inline(Doc::empty_derived("body-less-boot", tol), tol);
    let outcome = session.perform(SessionOp::Open(path));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();

    assert!(
        matches!(session.product_fault(), Some(ProductError::EmptyProduct)),
        "the premise: nothing is placed into the world: {:?}",
        session.product_fault()
    );
    assert!(
        session.checks().is_some(),
        "the landing reads it as an absence, so the registry still reports"
    );
    assert_eq!(
        session.at_rest(),
        None,
        "and the at-rest badge agrees: an assembly with nothing in the world is not a refusal"
    );
}

/// **An assembly whose gather REALLY refuses takes no at-rest badge
/// either.** Beside an instance, an extrude whose distance divides by
/// zero fails at evaluation, so the gather refuses with a class
/// `ProductErrorKind::means_no_body` does not claim, in a document that
/// is assembly-shaped. The at-rest check never ran, so it gave no verdict:
/// the refusal is `DocSession::product_fault`'s, and
/// `frame::badge_site` routes it (a placement whose body failed to the
/// feature tree).
///
/// The badge's absence is the type's doing, so the row witnesses the
/// whole path rather than guarding one arm: the gather refuses, the
/// session says nothing at rest, and the refusal is still loud where
/// it belongs — the extrude's tree row reads `Failed`.
#[test]
fn an_assembly_whose_gather_refuses_takes_no_at_rest_badge() {
    let tol = Tol::witness();
    let bench = common::asm::bench("refused-gather-assembly", tol);
    let asm = ProfileDoc::empty(DocumentId::derive("refused-gather-assembly"), tol);
    let (mut asm, profile) = common::square_profile(&asm, 0.04, tol);
    // The instance stands on the world by its own pin.
    common::insert_into(&mut asm, crate::fixture::mated_instance(bench.post), tol);
    let extrude = common::insert_into(
        &mut asm,
        Node::Extrude {
            profile: profile.into(),
            distance: Formula::div(common::len(0.008), common::scl(0.0))
                .expect("length / scalar is a length"),
        },
        tol,
    );
    let asm = common::placed(&asm, extrude, tol).0;
    let path = Workspace::open(&bench.dir)
        .expect("the bench's workspace opens")
        .create(&asm, tol)
        .expect("the assembly stores");
    let mut session = DocSession::inline(Doc::empty_derived("refused-gather-boot", tol), tol);
    let outcome = session.perform(SessionOp::Open(path));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();

    assert!(
        matches!(
            session.product_fault(),
            Some(ProductError::Read(NodeStanding::Poisoned { through, .. })) if *through == extrude
        ),
        "the premise: a placement poisoned by its failed body, which is a refusal and not \
         an absence: {:?}",
        session.product_fault()
    );
    assert_eq!(
        session.at_rest(),
        None,
        "and the at-rest badge takes no verdict on a product the check never saw"
    );
    let rows = session.tree_rows();
    assert!(
        matches!(common::status_of(&rows, extrude), RowStatus::Failed { .. }),
        "not silent everywhere: the failed extrude reads Failed at its tree row, got {:?}",
        common::status_of(&rows, extrude)
    );
}

/// **Every site of the counter carries the gate attribute.**
///
/// WHAT THIS PINS AND WHAT IT DOES NOT, stated because the row's first
/// spelling claimed the second: it reads SOURCE, so it pins that the
/// cell, the increment and the reader each sit behind
/// `#[cfg(debug_assertions)]` and that there is no fourth site without
/// one. It says NOTHING about any built artifact — and it must not,
/// because this workspace's `[profile.release]` keeps
/// `debug-assertions` ON until publish (`Cargo.toml`, and `demos/tour`
/// the same), so the counter IS in every binary this repo produces.
/// The gate's payoff is cargo's own release defaults, and the day the
/// stanza comes out.
///
/// The behavioural half — that the counter counts what it claims to —
/// is the rows above, which read it across a real landing.
///
/// The read goes through the shared reader's CODE view
/// ([`test_utils::source::code_only`]): every anchor below is a code
/// fragment — an attribute above the item it gates — and the count
/// beside them is a count of SITES, so a mention of the cell in a
/// comment must not answer for one and must not inflate the total.
/// The view keeps every code byte at its own offset, so the three
/// anchors and the count are exactly what the raw text offered.
#[test]
fn every_site_of_the_gather_counter_carries_the_debug_gate() {
    let source = test_utils::source::code_only(include_str!("../../editor-core/src/product.rs"));
    let gated = [
        "#[cfg(debug_assertions)]\nthread_local! {\n    static GATHERS",
        "#[cfg(debug_assertions)]\n#[must_use]\npub fn gathers_on_this_thread",
    ];
    for anchor in gated {
        assert!(
            source.contains(anchor),
            "the cell and the reader are each behind the gate; missing: {anchor}"
        );
    }
    // The increments: the gather's own, a door's census (each `⊔`'s,
    // run once where it is first asked for), and the product door's
    // where the slot reads nothing and no gather runs. Each at its own
    // indentation, so counted line by line.
    let lines: Vec<&str> = source.lines().collect();
    let increments = lines
        .windows(2)
        .filter(|pair| {
            pair[0].trim() == "#[cfg(debug_assertions)]"
                && pair[1].trim_start().starts_with("GATHERS.with(")
        })
        .count();
    assert_eq!(
        increments, 3,
        "the three increments are each behind the gate"
    );
    assert_eq!(
        source.matches("GATHERS").count(),
        gated.len() + increments,
        "and there is no site the gate does not cover"
    );
}
