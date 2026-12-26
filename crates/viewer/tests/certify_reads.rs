//! **A certified clearance costs what the clearance reads**: the certify
//! job evaluates the clearance assertions and what they read and nothing
//! else, takes from the last finished job whatever an edit did not touch,
//! and answers what a job from nothing answers.
//!
//! Counted in nodes evaluated
//! ([`EvalCounters::nodes_run`]), so every bound is exact and no row
//! reads a clock.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::sync::Arc;

use pncad::analysis::{ClearanceAnswer, ClearanceMemo, ClearanceOutcome, clearances_at_nominal};
use pncad::document::{
    CancelToken, ClearanceBounds, Coord, DocEdit, EvalCounters, Node, Operand, PartResolver,
    ProfileDoc, RecipeNodeId, SlotId, Stop, Stopped, TargetAxis,
};
use pncad::geom_core::Tol;
use viewer::nodes::{Certified, Readout};
use viewer::session::{AssertedClaim, AssertedSeat, DocSession, SessionOp};
use viewer::test_support::{edited, inserted, len, two_blocks_apart};

use crate::common::{self, asm};
use crate::fixture::resolver::{PartStore, with_resolver};

/// The nodes evaluated on this thread while `act` ran.
fn nodes_run<R>(act: impl FnOnce() -> R) -> (R, u64) {
    let before = EvalCounters::on_this_thread();
    let done = act();
    (done, EvalCounters::on_this_thread().since(before).nodes_run)
}

/// Performs `op` and pumps its landing, answering how many nodes were
/// evaluated beyond the landing's own `f64` run: the certify job's, at
/// the certifying scalar and on the rebuild beside it.
fn certified_after(session: &mut DocSession, op: SessionOp) -> u64 {
    let ((), run) = nodes_run(|| {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
    });
    let landing = session.evaluation().expect("landed").recomputed;
    run - u64::try_from(landing).expect("a count")
}

/// The answer the one clearance row reads.
fn answer(session: &DocSession) -> Certified {
    session
        .node_rows()
        .into_iter()
        .find_map(|row| match row.readout {
            Some(Readout::Clearance(cleared)) => Some(cleared.answer),
            _ => None,
        })
        .expect("the requirement has a row")
}

fn deeper(node: RecipeNodeId, depth: f64) -> SessionOp {
    SessionOp::SetSlot {
        node,
        slot: SlotId::Distance,
        value: viewer::props::SlotValue::of(pncad::document::Dimension::Length, depth)
            .expect("a length"),
    }
}

/// **An edit nothing the assertion reads costs the certify job no node**,
/// through the session, as a person makes it: two blocks and a
/// requirement on them, and a third block no assertion reads.
///
/// Red where the job evaluates the whole document (the first count is
/// then the document's nodes twice over), or starts from nothing (every
/// later count is the first one's), or keeps an answer over an edit the
/// assertion does read (the last answer is then `Holds`).
#[test]
fn an_edit_costs_the_certify_job_what_the_assertion_reads_of_it() {
    let tol = Tol::witness();
    let (doc, [left, right], _) = two_blocks_apart(tol);
    let mut session = DocSession::inline(doc, tol);
    let stray = common::xy_box_in(&mut session, [0.01, 0.01, 0.01]);
    session.pump();

    let first = certified_after(
        &mut session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Body(left.into()),
            b: AssertedSeat::Body(right.into()),
            claim: AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.005))),
        },
    );
    // Each block's profile, extrude and placement, and the assertion:
    // seven nodes, at the certifying scalar and on the rebuild.
    assert_eq!(first, 14, "the job runs what the assertion reads, twice");
    assert_eq!(
        answer(&session),
        Certified::Answered(ClearanceOutcome::Holds)
    );

    let unread = certified_after(&mut session, deeper(stray, 0.02));
    assert_eq!(unread, 0, "an edit to a block it does not read");
    assert_eq!(
        answer(&session),
        Certified::Answered(ClearanceOutcome::Holds)
    );
    let undone = certified_after(&mut session, SessionOp::Undo);
    assert_eq!(undone, 0, "and its undo");

    // The left block's extrude, its placement and the assertion again.
    let read = certified_after(&mut session, deeper(left, 0.02));
    assert_eq!(read, 6, "an edit to a block it reads, twice");
    assert_eq!(
        answer(&session),
        Certified::Answered(ClearanceOutcome::Holds)
    );
}

/// **What a job keeps goes with the last clearance**: the requirement
/// undone, a landing with none, and the requirement again costs the job
/// what it cost first.
///
/// Red where the kept run outlives the clearances (the count is then 0).
#[test]
fn a_document_with_no_clearance_left_keeps_no_run() {
    let tol = Tol::witness();
    let (doc, [left, right], _) = two_blocks_apart(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let first = certified_after(
        &mut session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Body(left.into()),
            b: AssertedSeat::Body(right.into()),
            claim: AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.005))),
        },
    );
    assert_eq!(
        first, 14,
        "each block's three nodes and the requirement, twice"
    );
    assert_eq!(certified_after(&mut session, SessionOp::Undo), 0, "no job");
    assert_eq!(
        certified_after(&mut session, SessionOp::Redo),
        first,
        "from nothing again"
    );
}

/// **The threaded certify seam goes quiet after it is told to forget, and
/// answers the next request**: the order to drop the memo is no answer.
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_threaded_certify_seam_answers_after_it_forgets() {
    use viewer::evalseam::{CertifyRequest, CertifyService, ThreadCertifier};
    use viewer::generation::Generation;
    let tol = Tol::witness();
    let (doc, _, [left, right]) = two_blocks_apart(tol);
    let (doc, _) = inserted(
        &doc,
        Node::clearance(
            Operand::Node(left),
            Operand::Node(right),
            ClearanceBounds::AtLeast(len(0.005)),
        ),
        tol,
    );
    let doc = Arc::new(doc);
    let mut seam = ThreadCertifier::spawn().expect("the worker starts");
    let mut settled = |act: &mut dyn FnMut(&mut ThreadCertifier)| {
        act(&mut seam);
        let mut done = Vec::new();
        for _ in 0..60_000 {
            done.extend(seam.poll());
            if !seam.busy() {
                return done;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("the seam settles within a minute");
    };
    let mut ask = |seam: &mut ThreadCertifier| {
        seam.submit(CertifyRequest {
            generation: Generation::FIRST,
            doc: Arc::clone(&doc),
            resolver: None,
            tol,
        });
    };
    let first = settled(&mut ask);
    assert_eq!(first.len(), 1, "the request is answered");
    let forgot = settled(&mut |seam| seam.forget());
    assert!(forgot.is_empty(), "forgetting answers nothing: {forgot:?}");
    let again = settled(&mut ask);
    assert_eq!(again.len(), 1, "and so is the next");
    assert_eq!(again[0].answers, first[0].answers, "alike");
}

/// Two copies of one part, the second's slide along `x` standing it off
/// the first, a requirement of 5 mm between them, and a block neither
/// reads.
struct Bench {
    doc: ProfileDoc,
    store: PartStore,
    copies: [RecipeNodeId; 2],
    stray: RecipeNodeId,
}

/// The part's width along `x`, and where its second copy stands: 10 mm
/// apart.
const WIDTH: f64 = 0.02;
const APART: f64 = 0.03;

fn part(width: f64, tol: Tol) -> ProfileDoc {
    asm::box_part("certify-reads-part", width, 0.02, 0.01, tol)
}

impl Bench {
    fn new(tol: Tol) -> Self {
        let mut store = PartStore::new();
        let held = store.insert(part(WIDTH, tol), tol);
        let opts = with_resolver(store.clone());
        let mut doc = ProfileDoc::empty_derived("certify-reads", tol);
        let copies =
            [0.0, APART].map(|x| asm::instance_at(&mut doc, held, [x, 0.0, 0.0], &opts, tol));
        let (doc, profile) = inserted(&doc, common::rectangle([0.0, 0.2], 0.01, 0.01), tol);
        let (doc, stray) = inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let (doc, _) = inserted(
            &doc,
            Node::clearance(
                Operand::Node(copies[0]),
                Operand::Node(copies[1]),
                ClearanceBounds::AtLeast(len(0.005)),
            ),
            tol,
        );
        Self {
            doc,
            store,
            copies,
            stray,
        }
    }

    /// The second copy's slide along `x`.
    fn slide_along_x(&self) -> SlotId {
        let Some(Node::InstantiatePart { constraints, .. }) = self.doc.node(self.copies[1]) else {
            panic!("the copy is an instance");
        };
        let slide = constraints
            .iter()
            .find(|c| {
                c.value()
                    .is_some_and(|v| v.coord == Coord::slide(TargetAxis::X))
            })
            .expect("the pin slides it along x");
        SlotId::ValueSlide {
            constraint: slide.id,
        }
    }

    fn edit(&mut self, edit: DocEdit<pncad::document::ProfileProgram>, tol: Tol) {
        self.doc = edited(&self.doc, edit, tol).0;
    }

    /// The requirement answered from `memo`, and from nothing, and the
    /// nodes the first evaluated.
    fn answers(
        &self,
        memo: &mut ClearanceMemo,
        tol: Tol,
    ) -> (ClearanceOutcome, ClearanceOutcome, u64) {
        let ask = |memo: &mut ClearanceMemo| {
            let store: Arc<dyn PartResolver> = Arc::new(self.store.clone());
            let answers =
                clearances_at_nominal(&self.doc, memo, Some(store), &Stop::default(), tol)
                    .expect("the run finishes");
            let [ClearanceAnswer { answer, .. }] = &answers[..] else {
                panic!("one requirement: {answers:?}");
            };
            answer.clone()
        };
        let (kept, run) = nodes_run(|| ask(memo));
        (kept, ask(&mut ClearanceMemo::new()), run)
    }
}

/// The distance slot `edit` sets, written as a length.
fn set(node: RecipeNodeId, slot: SlotId, metres: f64) -> DocEdit<pncad::document::ProfileProgram> {
    DocEdit::SetParam {
        node,
        slot,
        value: len(metres).into(),
        fresh: Vec::new(),
    }
}

/// **A run that starts from the last one answers as one from nothing**,
/// after an edit to each thing a node is held to: a value the assertion
/// reads and one it does not, a part's version and the tolerance; and a
/// job canceled between two leaves the finished one to start from.
///
/// Red where a kept node outlives its inputs: the slide and the part's
/// new version each bring the copies to 2 mm, and a stale copy still
/// reads `Holds` at 10 mm.
#[test]
fn a_kept_run_answers_as_a_run_from_nothing() {
    let tol = Tol::witness();
    let mut bench = Bench::new(tol);
    let memo = &mut ClearanceMemo::new();
    let holds = ClearanceOutcome::Holds;
    let violated = |answer: &ClearanceOutcome| matches!(answer, ClearanceOutcome::Violated(_));

    let (kept, fresh, first) = bench.answers(memo, tol);
    assert_eq!((&kept, &fresh), (&holds, &holds), "10 mm apart");
    assert!(first > 0, "the first run evaluates");

    // A value it does not read.
    bench.edit(set(bench.stray, SlotId::Distance, 0.02), tol);
    let (kept, fresh, run) = bench.answers(memo, tol);
    assert_eq!((&kept, &fresh), (&holds, &holds), "an unread value");
    assert_eq!(run, 0, "an unread value evaluates nothing");

    // A value it reads: the second copy slid to 2 mm off the first. The job
    // that is stopped on the way there answers nothing and is nothing to
    // start from; the finished one still is.
    let slide = bench.slide_along_x();
    let apart = bench.doc.clone();
    bench.edit(set(bench.copies[1], slide, WIDTH + 0.002), tol);
    let canceled = CancelToken::new();
    canceled.cancel();
    let stopped = clearances_at_nominal(
        &bench.doc,
        memo,
        Some(Arc::new(bench.store.clone())),
        &Stop::canceled_by(&canceled),
        tol,
    );
    assert_eq!(stopped, Err(Stopped::Canceled));
    let near = std::mem::replace(&mut bench.doc, apart);
    assert_eq!(bench.answers(memo, tol).2, 0, "the finished run is kept");
    bench.doc = near;
    let (kept, fresh, run) = bench.answers(memo, tol);
    assert!(violated(&kept), "2 mm apart: {kept:?}");
    assert_eq!(kept, fresh, "a read value");
    assert_eq!(run, 4, "the moved copy and the assertion, twice");
    assert_eq!(
        bench.answers(memo, tol),
        (kept, fresh, 0),
        "a violated verdict is kept beside its rebuild"
    );
    bench.edit(set(bench.copies[1], slide, APART), tol);
    assert_eq!(bench.answers(memo, tol).0, holds, "slid back");

    // The part's file written over by a wider version, which a store
    // that keeps one version no longer resolves at the old pin. The
    // document still pins the old one, and a kept run answers for the
    // version pinned, as the ordinary run does (IDENTITY DI2); a run
    // from nothing has no such part to read, and refuses.
    let wider = bench.store.insert(part(WIDTH + 0.008, tol), tol);
    let (kept, fresh, run) = bench.answers(memo, tol);
    assert_eq!((kept, run), (holds.clone(), 0), "the version pinned");
    assert!(
        matches!(fresh, ClearanceOutcome::Unanswered { .. }),
        "the store no longer holds it: {fresh:?}"
    );
    // The new version taken by both copies: 2 mm apart.
    for node in bench.copies {
        bench.edit(
            DocEdit::UpdateReference {
                node,
                new_pin: wider.pin,
            },
            tol,
        );
    }
    let (kept, fresh, _) = bench.answers(memo, tol);
    assert!(violated(&kept), "the part's new version: {kept:?}");
    assert_eq!(kept, fresh, "a part's new version");

    // The tolerance: this process decides at one, and a document
    // recorded at another refuses, kept nodes or none.
    let recorded = bench.doc.clone();
    bench.edit(
        DocEdit::SetTolerance {
            eps: tol.eps() * 2.0,
        },
        tol,
    );
    let (refused, fresh, _) = bench.answers(memo, tol);
    assert!(
        matches!(refused, ClearanceOutcome::Unanswered { .. }),
        "another tolerance: {refused:?}"
    );
    assert_eq!(refused, fresh, "another tolerance");
    bench.doc = recorded;
    assert_eq!(bench.answers(memo, tol).0, kept, "the tolerance back");
}
