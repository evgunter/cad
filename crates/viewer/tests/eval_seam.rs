//! **The evaluation seam, without a thread in the assertions.**
//!
//! What the seam owes the layer above it is four things, and each has
//! a row here: a busy state the chrome can read as a value, a
//! cancelation that reaches the shipped `CancelToken`, results that
//! land by generation with stale ones discarded, and a memo that makes
//! the second evaluation of an edited document cheaper than the first.
//!
//! Every row drives [`InlineEvaluator`], which runs the evaluation
//! inside `poll`. That is not a weaker test of the seam — it is the
//! seam's other implementation, the one the browser will use, and the
//! fact that these assertions hold against it is the evidence that
//! nothing above the boundary assumes a thread.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use std::sync::Arc;

use editor_core::test_support::evaluate;
use pncad::document::{CancelToken, EvalOptions, Halted, KeptResults, RunOf, SlotId};
use pncad::geom_core::Tol;
use viewer::evalseam::{
    EvalRequest, EvalSeen, EvalService, FitDone, FitKey, FitRequest, FitService, FitSubject,
    IndexDone, IndexRequest, IndexService, InlineEvaluator, InlineFitter, InlineIndexer, Word,
};
use viewer::generation::{Generation, Landed};
use viewer::pickindex::PictureKey;
use viewer::props::SlotValue;
use viewer::scene::DisplayTolerance;
use viewer::session::{DocSession, Landing, Outstanding, SessionOp};

/// The two doors every threaded row below needs, and the only two the
/// three seam traits share.
///
/// [`EvalService`], [`IndexService`] and [`FitService`] have no common
/// supertrait on purpose — each offers only the doors its own seam can
/// honestly answer, which is why the index and fit seams have no
/// `cancel` — so a harness that drives all three names the two doors
/// they do share and nothing else.
#[cfg(not(target_family = "wasm"))]
trait Drainable {
    /// What one answer is.
    type Done;
    /// [`EvalService::poll`] and its two siblings.
    fn take(&mut self) -> Option<Self::Done>;
    /// [`EvalService::busy`] and its two siblings.
    fn working(&self) -> bool;
}

#[cfg(not(target_family = "wasm"))]
macro_rules! drainable {
    ($seam:ty, $done:ty) => {
        impl Drainable for $seam {
            type Done = $done;
            fn take(&mut self) -> Option<$done> {
                self.poll()
            }
            fn working(&self) -> bool {
                self.busy()
            }
        }
    };
}

#[cfg(not(target_family = "wasm"))]
impl Drainable for viewer::evalseam::ThreadEvaluator {
    type Done = EvalSeen;
    /// A run's last word is its answer; what it said on the way is not
    /// one.
    fn take(&mut self) -> Option<EvalSeen> {
        std::iter::from_fn(|| self.poll()).find(EvalSeen::is_last)
    }
    fn working(&self) -> bool {
        self.busy()
    }
}
#[cfg(not(target_family = "wasm"))]
drainable!(viewer::evalseam::ThreadIndexer, IndexDone);
#[cfg(not(target_family = "wasm"))]
drainable!(viewer::evalseam::ThreadFitter, FitDone);

/// Poll `seam` to a standstill: drain every answer it has, and stop
/// once it is idle holding at least `at_least` of them.
///
/// **Written once for every threaded row in this file**, because a
/// per-row copy of a spin loop is a per-row chance to spin on the
/// wrong condition — and because what the loop is FOR is one sentence
/// that belongs in one place: a threaded seam answers when its worker
/// does, so a row either waits or asserts about a race.
///
/// Ten thousand millisecond naps is a ceiling and not a schedule. It is
/// long enough that a loaded box does not fail the row, and finite so
/// that a seam which never answers fails the row instead of hanging the
/// suite. `at_least` is what separates a row that must see an answer
/// from one whose seam is allowed to have none: a cancel can leave a
/// seam idle with nothing to hand back, and `0` says so.
#[cfg(not(target_family = "wasm"))]
fn drained<S: Drainable>(seam: &mut S, at_least: usize) -> Vec<S::Done> {
    let mut results = Vec::new();
    for _ in 0..10_000 {
        while let Some(done) = seam.take() {
            results.push(done);
        }
        if !seam.working() && results.len() >= at_least {
            return results;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    results
}

#[test]
fn busy_is_a_value_the_chrome_reads_and_it_clears_when_the_result_lands() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);

    assert!(session.busy(), "the first evaluation is outstanding");
    assert!(session.evaluation().is_none());
    assert_eq!(session.pump(), vec![Landing::Landed]);
    assert!(!session.busy());
    assert!(session.evaluation().is_some());

    // An edit makes it busy again, and only the pump clears it.
    session.perform(SessionOp::SetVariable {
        var: common::thickness_var(session.committed_doc()),
        value: SlotValue::Continuous(0.010),
    });
    assert!(session.busy());
    session.pump();
    assert!(!session.busy());
}

#[test]
fn a_stale_result_is_discarded_by_generation() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let landed = Arc::clone(session.evaluation_arc().expect("the first result landed"));

    // Move the session two documents on, then hand it a result for
    // the generation it started at. The seam cannot produce this
    // ordering by itself; the rule that rejects it is a comparison of
    // two integers, and this is that rule under test.
    session.perform(SessionOp::SetVariable {
        var: common::thickness_var(session.committed_doc()),
        value: SlotValue::Continuous(0.010),
    });
    let current = session.generation();
    assert_eq!(
        session.land(EvalSeen::last(
            Generation::FIRST,
            Arc::new(session.committed_doc().clone()),
            Ok(Arc::clone(&landed))
        )),
        Landing::Stale
    );
    assert!(session.busy(), "a discarded result does not clear busy");
    assert_eq!(
        session.land(EvalSeen::last(
            current,
            Arc::new(session.committed_doc().clone()),
            Ok(landed)
        )),
        Landing::Landed
    );
    assert!(!session.busy());
}

/// **A canceled run never becomes the picture.**
///
/// The prefix a cancel returns answers a document nobody asked to see
/// half of: rendered, it is a graph of `Unevaluated` rows and a product
/// that gathers to nothing. So the session keeps the last good
/// evaluation, and `busy()` goes on saying the picture is older than
/// the document — with `running()` false, which is the state
/// `Reevaluate` exists to leave.
///
/// That pair is `Outstanding::Canceled`, and this row is where the fold
/// from the two reads to the one value is covered.
#[test]
fn a_cancel_keeps_the_last_good_picture_and_reevaluate_recovers_it() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let good = Arc::clone(session.evaluation_arc().expect("the first result landed"));

    session.perform(SessionOp::SetVariable {
        var: common::thickness_var(session.committed_doc()),
        value: SlotValue::Continuous(0.010),
    });
    assert_eq!(
        session.outstanding(),
        Outstanding::Evaluating,
        "the edit is submitted and the seam has it",
    );
    session.perform(SessionOp::CancelEvaluation);
    assert_eq!(session.pump(), vec![Landing::Canceled]);

    assert!(session.busy(), "the picture is older than the document");
    assert!(!session.running(), "and nothing is working on it");
    assert_eq!(
        session.outstanding(),
        Outstanding::Canceled,
        "and the one value the chrome reads says so without being told \
         which of the two answers came first",
    );
    assert!(
        Arc::ptr_eq(
            session.evaluation_arc().expect("a picture is still shown"),
            &good
        ),
        "the canceled prefix did not replace the last good evaluation"
    );
    assert!(
        !viewer::nodes::has_faults(&session.node_rows()),
        "the graph still shows the good run, not a blank one"
    );

    // The recovery op: ask again, and the picture comes back.
    session.perform(SessionOp::Reevaluate);
    assert!(session.running());
    assert_eq!(session.outstanding(), Outstanding::Evaluating);
    assert_eq!(session.pump(), vec![Landing::Landed]);
    assert!(!session.busy());
    assert!(!session.running());
    assert_eq!(session.outstanding(), Outstanding::Current);
}

/// **A run out of member budget never becomes the picture, and says so
/// apart from a cancel**: a row of `u32::MAX` copies runs out at the row
/// on landing, the session reports where, and re-evaluating the same
/// document runs out there again. Red if the landing reads as a cancel,
/// whose recourse (re-evaluate) cannot help.
#[test]
fn a_run_out_of_member_budget_lands_as_its_own_state() {
    let tol = Tol::witness();
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    let (doc, row) = common::row_of_copies(
        &doc,
        extrude,
        i64::from(u32::MAX),
        (pncad::document::TargetAxis::X, 0.05),
        tol,
    );
    let out = viewer::session::OutOfBudget {
        at: row,
        held: 0,
        budget: EvalOptions::default().member_budget,
    };
    let mut session = DocSession::inline(doc, tol);
    assert_eq!(
        session.pump(),
        vec![Landing::Exhausted(out)],
        "it lands out of budget"
    );
    assert_eq!(
        session.outstanding(),
        Outstanding::Exhausted(out),
        "and the chrome reads it as its own state, not a cancel"
    );
    session.perform(SessionOp::Reevaluate);
    assert_eq!(
        session.outstanding(),
        Outstanding::Evaluating,
        "a new request clears it"
    );
    assert_eq!(
        session.pump(),
        vec![Landing::Exhausted(out)],
        "and the same document runs out at the same row again"
    );
}

/// An [`InlineEvaluator`] that never reports itself idle.
///
/// `DocSession` holds a `Box<dyn EvalService>`, so a seam is free to
/// say it has work when the session's own generations say the picture
/// is current. Both shipped seams cannot reach that combination, which
/// is exactly why the answer for it needs a seam written to.
struct NeverIdle(InlineEvaluator);

impl EvalService for NeverIdle {
    fn submit(&mut self, request: EvalRequest) {
        self.0.submit(request);
    }

    fn cancel(&mut self) {
        self.0.cancel();
    }

    fn poll(&mut self) -> Option<EvalSeen> {
        self.0.poll()
    }

    fn busy(&self) -> bool {
        true
    }
}

/// **The eighth combination is answered, not merely commented.**
///
/// `!busy() && running()` — the picture current while the seam claims
/// work — is unreachable through both shipped seams, so it is the one
/// point of `outstanding()`'s domain no ordinary session reaches. The
/// mapping is total regardless; what this row buys is that the answer
/// is executed rather than asserted only by a doc comment, which is
/// where the graph's statement about this case used to live before the
/// case moved down here.
#[test]
fn a_current_picture_reads_current_even_when_the_seam_claims_work() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::new(doc, tol, Box::new(NeverIdle(InlineEvaluator::new())));
    session.pump();

    assert!(!session.busy(), "the first result landed");
    assert!(
        session.running(),
        "and this seam reports work outstanding anyway",
    );
    assert_eq!(
        session.outstanding(),
        Outstanding::Current,
        "the picture is what the chrome describes, so a current picture \
         is Current whatever the seam says about itself",
    );
}

#[test]
fn cancel_reaches_the_shipped_token_and_the_prefix_is_typed_canceled() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut seam = InlineEvaluator::new();
    seam.submit(EvalRequest {
        generation: Generation::FIRST,
        doc: Arc::new(doc.clone()),
        tol,
        resolver: None,
        kept: unkept(),
    });
    assert!(seam.busy());
    seam.cancel();
    let done = seam.poll().expect("a canceled run still answers");
    assert!(!seam.busy());
    let run = done
        .ended()
        .expect("its last word")
        .expect_err("it was canceled");
    assert_eq!(
        run.halted(),
        Some(Halted::Canceled),
        "the cancelation is the shipped token's, reported as the shipped halt"
    );
    assert!(
        run.stands().next().is_none(),
        "a run canceled before its first node settled none"
    );

    // And the seam recovers: the next request evaluates normally.
    seam.submit(EvalRequest {
        generation: Generation::FIRST.next(),
        doc: Arc::new(doc),
        tol,
        resolver: None,
        kept: unkept(),
    });
    let done = seam.poll().expect("the next run answers");
    assert!(matches!(done.word, Word::Last(Ok(_))));
}

#[test]
fn an_edit_during_an_evaluation_cancels_and_restarts_rather_than_queueing() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut seam = InlineEvaluator::new();
    seam.submit(EvalRequest {
        generation: Generation::FIRST,
        doc: Arc::new(doc.clone()),
        tol,
        resolver: None,
        kept: unkept(),
    });
    let second = Generation::FIRST.next();
    seam.submit(EvalRequest {
        generation: second,
        doc: Arc::new(doc),
        tol,
        resolver: None,
        kept: unkept(),
    });
    let done = seam.poll().expect("a result");
    assert_eq!(
        done.generation, second,
        "the newer document replaced the older request"
    );
    assert!(
        seam.poll().is_none(),
        "the superseded request produced no second result to discard"
    );
}

#[test]
fn the_memo_makes_an_edited_documents_re_evaluation_incremental() {
    let tol = Tol::witness();
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    let kept = KeptResults::default();
    let mut seam = InlineEvaluator::new();
    seam.submit(EvalRequest {
        generation: Generation::FIRST,
        doc: Arc::new(doc.clone()),
        tol,
        resolver: None,
        kept: (kept.clone(), RunOf::Committed),
    });
    let first = seam
        .poll()
        .expect("a result")
        .ended()
        .expect("its last word")
        .expect("nothing stops it");
    assert_eq!(first.reused, 0, "nothing to reuse on a cold run");

    // Edit the LAST node only: the profile below it is unchanged, so
    // its content key matches and the memo reuses it.
    let edited = pncad::document::apply(
        &doc,
        &pncad::document::DocEdit::SetParam {
            node: extrude,
            slot: SlotId::Distance,
            value: common::len(0.02).into(),
            fresh: Vec::new(),
        },
        tol,
    )
    .expect("the edit applies")
    .doc;
    seam.submit(EvalRequest {
        generation: Generation::FIRST.next(),
        doc: Arc::new(edited),
        tol,
        resolver: None,
        kept: (kept.clone(), RunOf::Committed),
    });
    let second = seam
        .poll()
        .expect("a result")
        .ended()
        .expect("its last word")
        .expect("nothing stops it");
    assert!(
        second.reused > 0,
        "the unchanged prefix was reused, not recomputed"
    );
    assert!(
        second.recomputed < second.order.len(),
        "an edit recomputes its downstream cone, not the document"
    );
}

/// **What a run that stopped had built, the next reuses.** The first
/// run of the document runs out of its member budget at a row of copies
/// after it has built the plate, as an edit's cancel stops one between
/// two nodes; the edit that follows makes the row three long. Red if
/// a completed run alone keeps its results: the plate is then built again.
#[test]
fn a_stopped_runs_nodes_prime_the_next() {
    let tol = Tol::witness();
    let (plate, _profile, extrude) = common::parametric_plate(tol);
    let of = |copies: i64| {
        common::row_of_copies(
            &plate,
            extrude,
            copies,
            (pncad::document::TargetAxis::X, 0.05),
            tol,
        )
        .0
    };
    let kept = KeptResults::default();
    let mut seam = InlineEvaluator::new();
    let mut run = |generation, doc| {
        seam.submit(EvalRequest {
            generation,
            doc: Arc::new(doc),
            tol,
            resolver: None,
            kept: (kept.clone(), RunOf::Committed),
        });
        seam.poll().and_then(EvalSeen::ended).expect("a result")
    };
    let stopped = run(Generation::FIRST, of(i64::from(u32::MAX)));
    let stopped = stopped.expect_err("the row passes the member budget");
    assert!(matches!(stopped.halted(), Some(Halted::Exhausted { .. })));
    let built = stopped.stand(extrude).expect("the plate was built");
    let built = built.value().expect("the plate is one body");

    let next = run(Generation::FIRST.next(), of(3)).expect("nothing stops it");
    let served = next.value(extrude).expect("the plate stands");
    assert!(
        Arc::ptr_eq(&built.verdicts, &served.verdicts),
        "the plate is the stopped run's, not another build of it"
    );
}

/// Two parts, and a stop at the second: a run reads each once to price
/// it and again to build it, in order, and the second time the second is
/// asked for, this says so and waits to be let go.
#[cfg(not(target_family = "wasm"))]
#[derive(Debug)]
struct StopsAtTheSecond {
    parts: [(pncad::document::DocRef, pncad::document::ProfileDoc); 2],
    /// How often each was read.
    read: [std::sync::atomic::AtomicUsize; 2],
    reached: std::sync::mpsc::Sender<()>,
    go: std::sync::Mutex<Option<std::sync::mpsc::Receiver<()>>>,
}

#[cfg(not(target_family = "wasm"))]
impl pncad::document::PartResolver for StopsAtTheSecond {
    fn resolve(
        &self,
        doc_ref: &pncad::document::DocRef,
        _: Tol,
    ) -> Result<pncad::document::ProfileDoc, pncad::document::ResolveFailure> {
        let at = usize::from(self.parts[1].0 == *doc_ref);
        let before = self.read[at].fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if (at, before) == (1, 1)
            && let Some(go) = self.go.lock().expect("one reader").take()
        {
            self.reached.send(()).expect("the test listens");
            // A test that failed first has dropped the other end.
            let _ = go.recv();
        }
        Ok(self.parts[at].1.clone())
    }
}

/// A document that places two parts, and a store that holds a run of it
/// at the second.
#[cfg(not(target_family = "wasm"))]
struct TwoParts {
    host: pncad::document::ProfileDoc,
    /// The nodes that place them, in order.
    placing: [pncad::document::RecipeNodeId; 2],
    store: Arc<StopsAtTheSecond>,
    /// Says that a run has come to build the second.
    at_the_second: std::sync::mpsc::Receiver<()>,
    let_go: std::sync::mpsc::Sender<()>,
}

#[cfg(not(target_family = "wasm"))]
fn two_parts(tol: Tol) -> TwoParts {
    two_parts_in("seam-two-parts", tol)
}

/// [`two_parts`], in the document that `name` identifies.
#[cfg(not(target_family = "wasm"))]
fn two_parts_in(name: &str, tol: Tol) -> TwoParts {
    use pncad::document::ProfileDoc;

    let part = |of: &str| {
        let doc = ProfileDoc::empty(pncad::document::DocumentId::derive(of), tol);
        let (doc, profile) = common::inserted(&doc, common::square(0.02), tol);
        let extrude = pncad::document::Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.02),
            slide: pncad::document::straight(),
        };
        let (doc, extrude) = common::inserted(&doc, extrude, tol);
        let doc = common::placed(&doc, extrude, tol).0;
        let pin = editor_core::content_pin(&doc, tol).expect("the pin computes");
        (pncad::document::DocRef { id: doc.id(), pin }, doc)
    };
    let parts = [part("seam-part-first"), part("seam-part-second")];
    let mut host = ProfileDoc::empty(pncad::document::DocumentId::derive(name), tol);
    let placing = [0, 1].map(|at: usize| {
        common::insert_into(&mut host, crate::fixture::mated_instance(parts[at].0), tol)
    });
    let (reached, at_the_second) = std::sync::mpsc::channel();
    let (let_go, go) = std::sync::mpsc::channel();
    let store = Arc::new(StopsAtTheSecond {
        parts,
        read: Default::default(),
        reached,
        go: std::sync::Mutex::new(Some(go)),
    });
    TwoParts {
        host,
        placing,
        store,
        at_the_second,
        let_go,
    }
}

/// The next state of `seam`'s run in which `placed` stands, waited for.
#[cfg(not(target_family = "wasm"))]
fn seen_once_placed(
    seam: &mut viewer::evalseam::ThreadEvaluator,
    placed: pncad::document::RecipeNodeId,
) -> EvalSeen {
    std::iter::repeat_with(|| {
        std::thread::sleep(std::time::Duration::from_millis(1));
        seam.poll()
    })
    .take(10_000)
    .flatten()
    .find(|seen| {
        let Word::OnTheWay(run) = &seen.word else {
            panic!("it goes on");
        };
        run.owed(placed).is_none()
    })
    .expect("what is beside a part that is being built settles")
}

/// **A run is seen on its way**: while it builds the second of two parts,
/// the first stands placed and the node that places the second is running,
/// and the seam is busy still; let go, the run's last word is the
/// whole evaluation, and nothing comes after it. Red if a state is handed
/// out only once the run has ended, or after it has.
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_run_is_seen_while_it_goes_on() {
    let tol = Tol::witness();
    // Dropped after `parts`, which lets go of a run still held.
    let mut seam = viewer::evalseam::ThreadEvaluator::new();
    let parts = two_parts(tol);
    let doc = Arc::new(parts.host);
    seam.submit(EvalRequest {
        generation: Generation::FIRST,
        doc: Arc::clone(&doc),
        tol,
        resolver: Some(parts.store),
        kept: unkept(),
    });
    parts
        .at_the_second
        .recv()
        .expect("the run comes to build the second part");

    let [first, second] = parts.placing;
    let seen = seen_once_placed(&mut seam, first);
    assert_eq!(seen.generation, Generation::FIRST);
    assert!(Arc::ptr_eq(&seen.doc, &doc), "it is of the document asked");
    let Word::OnTheWay(run) = seen.word else {
        panic!("it goes on");
    };
    assert_eq!(run.owed(second), Some(pncad::document::Owed::Running));
    assert!(seam.busy(), "its last word is still to come");
    assert!(seam.poll().is_none(), "a state is handed out once");

    parts.let_go.send(()).expect("the run waits");
    let last = drained(&mut seam, 1).pop().expect("the run ends");
    assert!(matches!(last.word, Word::Last(Ok(_))));
    assert!(!seam.busy());
}

/// **An edit that cancels a run part-way loses none of what it had
/// built**: the run is given up, as a person's edit gives it up, while it
/// reads the second of two parts, and the edit's own run begins beside it
/// and does not build the first one again. Red if a run given up keeps nothing.
#[cfg(not(target_family = "wasm"))]
#[test]
fn an_edit_that_cancels_a_run_reuses_the_part_it_had_built() {
    use pncad::document::ProfileDoc;
    use std::sync::atomic::Ordering;

    let tol = Tol::witness();
    let TwoParts {
        host,
        placing,
        store,
        at_the_second,
        let_go,
    } = two_parts(tol);
    let (edited, _) = common::inserted(&host, common::square(0.03), tol);
    let kept = KeptResults::default();
    let request = |generation, doc: &ProfileDoc| EvalRequest {
        generation,
        doc: Arc::new(doc.clone()),
        tol,
        resolver: Some(store.clone()),
        kept: (kept.clone(), RunOf::Committed),
    };
    let mut seam = viewer::evalseam::ThreadEvaluator::new();
    seam.submit(request(Generation::FIRST, &host));
    at_the_second
        .recv()
        .expect("the run comes to build the second part");
    seen_once_placed(&mut seam, placing[0]);
    let next = Generation::FIRST.next();
    seam.submit(request(next, &edited));
    // The edit's run goes on beside the one it gave up, which is held yet.
    let seen = std::iter::repeat_with(|| {
        std::thread::sleep(std::time::Duration::from_millis(1));
        seam.poll()
    })
    .take(10_000)
    .flatten()
    .next()
    .expect("the edit's run is seen while the one before it is held");
    assert_eq!(seen.generation, next);
    let first_read = store.read[0].load(Ordering::SeqCst);
    let_go.send(()).expect("the run waits");

    let done = drained(&mut seam, 1).pop().expect("the edit is answered");
    assert_eq!(done.generation, next);
    let ran = done.ended().expect("its last word").expect("it finished");
    assert_eq!(ran.part_evaluations, 1, "the second part alone is built");
    assert_eq!(
        store.read[0].load(Ordering::SeqCst),
        first_read,
        "and the first is not read again"
    );
}

/// Holds operations of the node `at` as they start: each says so on the
/// first channel, and goes on once it is let go on the second.
#[cfg(not(target_family = "wasm"))]
fn holding(
    at: pncad::document::RecipeNodeId,
) -> (
    KeptResults<f64>,
    std::sync::mpsc::Receiver<()>,
    std::sync::mpsc::Sender<()>,
) {
    let (starts, began) = std::sync::mpsc::channel();
    let (let_go, go) = std::sync::mpsc::channel::<()>();
    let seat = std::sync::Mutex::new((starts, go));
    let kept = KeptResults::rehearsing(move |id| {
        if id == at {
            let (starts, go) = &*seat.lock().expect("one at a time");
            // A test that is over has dropped the other ends.
            let _ = starts.send(());
            let _ = go.recv();
        }
    });
    (kept, began, let_go)
}

/// **A run given up for an edit places the body that it was working out,
/// and one that is canceled does not**, by a person or because another
/// document is open: canceled, it says so, though nothing but that placement
/// was left of it. Red if a canceled edit lands as the picture.
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_canceled_run_does_not_place_what_it_was_working_out() {
    #[derive(Debug, PartialEq)]
    enum By {
        Edit,
        Person,
        PersonAfterAnEdit,
        AnotherDocument,
    }
    let tol = Tol::witness();
    let plate = |name: &str| {
        let doc =
            pncad::document::ProfileDoc::empty(pncad::document::DocumentId::derive(name), tol);
        let (doc, profile) = common::inserted(&doc, common::square(0.02), tol);
        let extrude = pncad::document::Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.02),
            slide: pncad::document::straight(),
        };
        let (doc, extrude) = common::inserted(&doc, extrude, tol);
        let (doc, placed) = common::placed(&doc, extrude, tol);
        (doc, extrude, placed)
    };
    for by in [
        By::Edit,
        By::Person,
        By::PersonAfterAnEdit,
        By::AnotherDocument,
    ] {
        // Dropped after the channels, which let go of a run still held.
        let mut seam = viewer::evalseam::ThreadEvaluator::new();
        let name = match by {
            By::AnotherDocument => "seam-other",
            _ => "seam-one",
        };
        let ((doc, extrude, placed), (next, of_next, _)) = (plate("seam-one"), plate(name));
        let (kept, began, let_go) = holding(extrude);
        let (kept_next, next_began, _next_held) = holding(of_next);
        let mut submit = |generation, doc, kept| {
            seam.submit(EvalRequest {
                generation,
                doc: Arc::new(doc),
                tol,
                resolver: None,
                kept: (kept, RunOf::Committed),
            });
        };
        submit(Generation::FIRST, doc, kept);
        began.recv().expect("the run comes to the body");
        if by != By::Person {
            submit(Generation::FIRST.next(), next, kept_next);
            next_began.recv().expect("so does the one after it");
        }
        if matches!(by, By::Person | By::PersonAfterAnEdit) {
            seam.cancel();
        }
        let_go.send(()).expect("the run waits");
        let last = std::iter::repeat_with(|| {
            std::thread::sleep(std::time::Duration::from_millis(1));
            seam.poll()
        })
        .take(10_000)
        .flatten()
        .find(|seen| seen.generation == Generation::FIRST && seen.is_last())
        .expect("it ends, and what it made is handed out");
        let ran = last.ended().expect("its last word");
        if by == By::Edit {
            assert!(ran.is_ok(), "{by:?}: it placed the body, its last step");
        } else {
            let ran = ran.expect_err("it was canceled");
            assert_eq!(ran.halted(), Some(Halted::Canceled), "{by:?}");
            assert!(ran.owed(placed).is_some(), "{by:?}");
        }
    }
}

/// The shipped seam, its runs of the first document over results that hold
/// one operation, once they are told to.
#[cfg(not(target_family = "wasm"))]
struct Holds {
    inner: viewer::evalseam::ThreadEvaluator,
    of: pncad::document::DocumentId,
    kept: KeptResults<f64>,
}

#[cfg(not(target_family = "wasm"))]
impl EvalService for Holds {
    fn submit(&mut self, mut request: EvalRequest) {
        if request.doc.id() == self.of {
            request.kept.0 = self.kept.clone();
        }
        self.inner.submit(request);
    }

    fn cancel(&mut self) {
        self.inner.cancel();
    }

    fn poll(&mut self) -> Option<EvalSeen> {
        self.inner.poll()
    }

    fn busy(&self) -> bool {
        self.inner.busy()
    }
}

/// **A window that lets go of a run in the middle of an operation** shows
/// what it had, or the document it went to, and nothing of that run: by
/// Cancel and by a new document, which does not wait for it. The operation is
/// finished and no other begins. Quitting waits for it, and leaves no run.
/// Red if a run that was let go lands, or starts what is left of it.
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_run_that_the_window_lets_go_of_never_lands() {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    #[derive(Debug, PartialEq)]
    enum By {
        Cancel,
        NewDocument,
        Quitting,
    }
    let tol = Tol::witness();
    for by in [By::Cancel, By::NewDocument, By::Quitting] {
        let (doc, _, extrude) = common::parametric_plate(tol);
        let (holds, started) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicUsize::new(0)),
        );
        let (starts, began) = std::sync::mpsc::channel();
        let (let_go, go) = std::sync::mpsc::channel::<()>();
        let seat = std::sync::Mutex::new((starts, go));
        let kept = KeptResults::rehearsing({
            let (holds, started) = (Arc::clone(&holds), Arc::clone(&started));
            move |id| {
                started.fetch_add(1, Ordering::SeqCst);
                if id == extrude && holds.load(Ordering::SeqCst) {
                    let (starts, go) = &*seat.lock().expect("one at a time");
                    let _ = starts.send(());
                    let _ = go.recv();
                }
            }
        });
        let seam = Holds {
            inner: viewer::evalseam::ThreadEvaluator::new(),
            of: doc.id(),
            kept,
        };
        let mut session = DocSession::new(doc, tol, Box::new(seam));
        let until = |session: &mut DocSession, landing: Landing| {
            let landings = std::iter::repeat_with(|| {
                std::thread::sleep(std::time::Duration::from_millis(1));
                session.pump()
            });
            landings
                .take(10_000)
                .flatten()
                .find(|&landed| landed == landing)
                .expect("it comes")
        };
        until(&mut session, Landing::Landed);
        let shown = Arc::clone(session.evaluation_arc().expect("landed"));
        holds.store(true, Ordering::SeqCst);
        session.perform(SessionOp::SetVariable {
            var: common::thickness_var(session.committed_doc()),
            value: SlotValue::Continuous(0.010),
        });
        began.recv().expect("the edit's run comes to the body");
        let begun = started.load(Ordering::SeqCst);
        match by {
            By::Cancel => {
                session.perform(SessionOp::CancelEvaluation);
                let_go.send(()).expect("the run waits");
                until(&mut session, Landing::Canceled);
                let now = session.evaluation_arc().expect("a picture is still shown");
                assert!(Arc::ptr_eq(now, &shown), "what stood before the edit");
                assert_eq!(session.outstanding(), Outstanding::Canceled);
            }
            By::NewDocument => {
                let name = "another".to_owned();
                let new = session.perform(SessionOp::NewDocument { name });
                assert!(new.refusal.is_none(), "{:?}", new.refusal);
                until(&mut session, Landing::Landed);
                let new = Arc::clone(session.evaluation_arc().expect("landed"));
                let_go.send(()).expect("the old run goes on beside it");
                for _ in 0..50 {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    assert_eq!(session.pump(), [], "nothing of the old one");
                }
                let now = session.evaluation_arc().expect("landed");
                assert!(Arc::ptr_eq(now, &new), "the new document's");
                assert_eq!(session.outstanding(), Outstanding::Current);
            }
            By::Quitting => let_go.send(()).expect("the run waits"),
        }
        drop(session);
        // The hook goes with the results, which each run holds.
        assert_eq!(Arc::strong_count(&started), 1, "{by:?}: no run is left");
        if by != By::Quitting {
            assert_eq!(started.load(Ordering::SeqCst), begun, "{by:?}");
        }
    }
}

#[test]
fn the_seams_result_agrees_with_a_direct_evaluation() {
    // The seam is plumbing, and plumbing that quietly evaluated
    // something else would pass every row above. This one pins it to
    // the door an ordinary consumer would call.
    let tol = Tol::witness();
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    let mut seam = InlineEvaluator::new();
    seam.submit(EvalRequest {
        generation: Generation::FIRST,
        doc: Arc::new(doc.clone()),
        tol,
        resolver: None,
        kept: unkept(),
    });
    let through_seam = seam.poll().expect("a result");
    let direct = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let through_seam = through_seam
        .ended()
        .expect("its last word")
        .expect("nothing stops it");
    assert_eq!(through_seam.order, direct.order);
    assert!(
        direct.value(extrude).is_some() && through_seam.value(extrude).is_some(),
        "both evaluations produced the extrude's body"
    );
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn the_threaded_seam_answers_the_same_generations() {
    // The native implementation of the same trait. The row is
    // deliberately about the CONTRACT — a result per submitted
    // generation — and not about timing: it polls until the answer
    // arrives rather than asserting when it does.
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut seam = viewer::evalseam::ThreadEvaluator::new();
    seam.submit(EvalRequest {
        generation: Generation::FIRST,
        doc: Arc::new(doc),
        tol,
        resolver: None,
        kept: unkept(),
    });
    let mut results = drained(&mut seam, 1);
    assert_eq!(results.len(), 1, "one submit is answered once");
    let done = results.remove(0);
    assert_eq!(done.generation, Generation::FIRST);
    assert!(matches!(done.word, Word::Last(Ok(_))));
    assert!(!seam.busy());
}

/// The seam never sends anything but values across the boundary — the
/// **Two submits at once: the newer has the last word**, and it is said
/// once. The older may have said its own first, if it made something before
/// it was given up. Red if the older is waited for once the newer has ended,
/// or answers after it.
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_newest_of_two_submits_has_the_last_word() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut seam = viewer::ThreadEvaluator::new();
    seam.submit(EvalRequest {
        generation: Generation::FIRST,
        doc: Arc::new(doc.clone()),
        tol,
        resolver: None,
        kept: unkept(),
    });
    let second = Generation::FIRST.next();
    seam.submit(EvalRequest {
        generation: second,
        doc: Arc::new(doc),
        tol,
        resolver: None,
        kept: unkept(),
    });

    let results: Vec<Generation> = drained(&mut seam, 0)
        .into_iter()
        .map(|done| done.generation)
        .collect();
    assert!(
        results == [second] || results == [Generation::FIRST, second],
        "{results:?}"
    );
    assert!(seam.poll().is_none(), "nothing comes after it");
    assert!(!seam.busy(), "and the seam is idle afterwards");
}

/// **A cancel reaches the run that goes on**: canceled while it builds the
/// second of two parts, it answers as stopped and never as whole, and the
/// seam owes nothing after. Red if the cancel is lost, or if a run that was
/// stopped leaves the seam busy.
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_cancel_reaches_a_run_on_its_thread() {
    let tol = Tol::witness();
    // Dropped after `parts`, which lets go of a run still held.
    let mut seam = viewer::ThreadEvaluator::new();
    let parts = two_parts(tol);
    seam.submit(EvalRequest {
        generation: Generation::FIRST,
        doc: Arc::new(parts.host),
        tol,
        resolver: Some(parts.store),
        kept: unkept(),
    });
    (parts.at_the_second.recv()).expect("the run comes to build the second part");
    seam.cancel();
    parts.let_go.send(()).expect("the run waits");
    let last = drained(&mut seam, 1)
        .pop()
        .expect("it says that it stopped");
    let run = (last.ended().expect("its last word")).expect_err("it was canceled");
    assert_eq!(run.halted(), Some(Halted::Canceled));
    assert!(!seam.busy());
}

/// property that makes a Worker-backed sibling possible without
/// changing a line above it.
#[test]
fn the_seams_traffic_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<EvalRequest>();
    assert_send::<EvalSeen>();
    assert_send::<Arc<pncad::document::Evaluation<f64>>>();
    assert_send::<pncad::document::ProfileDoc>();
}

// --- the index seam -------------------------------------------------

fn index_request(session: &DocSession, generation: Generation) -> IndexRequest {
    let (doc, _) = session.landed_pair().expect("a landed pair");
    IndexRequest {
        key: PictureKey::of(
            generation,
            common::plate_delta(),
            viewer::world::Shown::none(),
        ),
        doc: doc.clone(),
        evaluation: Arc::clone(session.evaluation_arc().expect("a landed run")),
        tol: session.tol(),
        last: viewer::pickindex::LastDrawn::default(),
        since: None,
    }
}

/// **The index seam answers with the key it was asked with**, and the
/// index it carries was built under that same generation — the pair a
/// consumer matches against its own request.
#[test]
fn the_index_seam_answers_with_the_key_it_was_asked_with() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let generation = session.landed_generation().expect("a landed generation");

    let mut seam = InlineIndexer::new();
    assert!(!seam.busy());
    seam.submit(index_request(&session, generation));
    assert!(seam.busy(), "asked, and not yet answered");
    let done = seam.poll().expect("the inline seam answers inside poll");
    assert!(!seam.busy());
    assert_eq!(
        done.key,
        PictureKey::of(
            generation,
            common::plate_delta(),
            viewer::world::Shown::none()
        )
    );
    let index = done.index.expect("the plate indexes");
    assert_eq!(
        index.generation(),
        generation,
        "the index is stamped with the generation the answer is filed under",
    );
    assert!(index.current_for(Some(PictureKey::of(
        generation,
        common::plate_delta(),
        viewer::world::Shown::none()
    ))));
    assert!(seam.poll().is_none(), "and there is nothing else to take");
}

/// The index seam's traffic is `Send` too — checked here as well as by
/// the compile-time assertion in the module, because the threaded
/// implementation that would otherwise force it is absent on wasm.
#[test]
fn the_index_seams_traffic_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<IndexRequest>();
    assert_send::<IndexDone>();
    assert_send::<viewer::PickIndex>();
}

// --- the display budget's fit seam ----------------------------------

/// The δ this suite's fit rows ask for. Finer than the plate needs, so
/// the ladder has somewhere to descend from rather than answering off
/// its first rung.
fn fit_delta_request() -> DisplayTolerance {
    DisplayTolerance::new(1.0e-5).expect("a positive delta")
}

/// **The fit seam answers with the key it was asked with, and answers
/// what the function it wraps answers.**
///
/// The second half is the one that matters here: moving the ladder
/// behind a seam moved the WORK and must not have moved the NUMBER, so
/// the row prices the same body twice — once through the seam, once
/// through `scene::fit_delta` directly — and compares.
#[test]
fn the_fit_seam_answers_with_the_key_it_was_asked_with() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let generation = session.landed_generation().expect("a landed generation");
    let body = session.landed_body().expect("the plate gathers");
    let direct = viewer::scene::fit_delta(body, fit_delta_request(), tol).expect("the plate fits");

    let mut seam = InlineFitter::new();
    assert!(!seam.busy());
    seam.submit(
        session
            .fit_request(fit_delta_request())
            .expect("a landing with a body to price"),
    );
    assert!(seam.busy(), "asked, and not yet answered");
    let done = seam.poll().expect("the inline seam answers inside poll");
    assert!(!seam.busy());
    assert_eq!(done.of.landing.run, generation);
    assert_eq!(done.of.requested, fit_delta_request());
    let fitted = done.fit.expect("the plate fits behind the seam too");
    assert_eq!(
        fitted.delta, direct.delta,
        "the seam's answer is the function's answer",
    );
    assert_eq!(fitted.requested_cost, direct.requested_cost);
    assert_eq!(fitted.probe_triangles, direct.probe_triangles);
    assert!(seam.poll().is_none(), "and there is nothing else to take");
}

/// **The gathering arm gathers behind the seam, and answers the same
/// δ.**
///
/// [`FitSubject::Ungathered`] is a pair with no body to share, and the
/// point of the arm is that the gather it needs is paid on the
/// worker rather than on the frame. Driven here by handing the seam
/// the pair directly, because what is under test is the arm, not the
/// landing that produces it.
#[test]
fn the_fit_seams_gathering_arm_answers_what_the_shared_body_answers() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let generation = session.landed_generation().expect("a landed generation");
    let shared = session
        .fit_request(fit_delta_request())
        .expect("a landing with a body to price");
    assert!(
        matches!(shared.subject, FitSubject::Landed(_)),
        "a part document's landing keeps its body, or this row's two \
         arms are the same arm",
    );
    let (pair_doc, _) = session.landed_pair().expect("a landed pair");
    let gathering = FitRequest {
        of: FitKey {
            landing: Landed {
                run: generation,
                part: 0,
            },
            requested: fit_delta_request(),
        },
        subject: FitSubject::Ungathered {
            doc: Arc::new(pair_doc.clone()),
            evaluation: Arc::clone(session.evaluation_arc().expect("a landed run")),
        },
        tol,
    };

    let mut seam = InlineFitter::new();
    seam.submit(shared);
    let from_body = seam.poll().expect("the seam answers inside poll");
    seam.submit(gathering);
    let from_pair = seam.poll().expect("the seam answers inside poll");
    assert_eq!(
        from_body.fit.expect("the shared body fits").delta,
        from_pair.fit.expect("the gathered body fits").delta,
        "the arm decides who gathers, not what the answer is",
    );
}

/// **Two submits, one answer, and it is the newer one** — the index
/// seam's row over this seam, for its reason: the fit has no cancel
/// either, so what is left to check is that the caller sees one answer
/// for its latest ask.
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_threaded_fit_seam_answers_only_the_newest_of_two_submits() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let mut seam = viewer::evalseam::ThreadFitter::spawn().expect("the worker starts");
    seam.submit(
        session
            .fit_request(common::plate_delta())
            .expect("a landing to price"),
    );
    seam.submit(
        session
            .fit_request(fit_delta_request())
            .expect("a landing to price"),
    );

    let results: Vec<FitDone> = drained(&mut seam, 1);
    assert!(!seam.busy());
    assert_eq!(results.len(), 1, "one answer for one ask");
    assert_eq!(
        results[0].of.requested,
        fit_delta_request(),
        "and it is the newest ask, not the first",
    );
}

/// **A part of a run and the whole of it are two questions**, at one δ: the
/// price of the part, which the worker has in hand when the whole's comes,
/// is not given for it.
///
/// *Red if* the worker matches an answer to a request by less than all that
/// the request is of.
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_threaded_fit_seam_gives_no_parts_price_for_the_next_part() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let mut seam = viewer::evalseam::ThreadFitter::spawn().expect("the worker starts");
    let first = (session.fit_request(fit_delta_request())).expect("a landing to price");
    let mut next = first.clone();
    next.of.landing.part += 1;
    let asked = next.of;
    seam.submit(first);
    seam.submit(next);
    let results: Vec<FitDone> = drained(&mut seam, 1);
    assert_eq!(results.last().expect("an answer").of, asked);
}

/// The fit seam's traffic is `Send` too — checked here as well as by
/// the compile-time assertion in the module, because the threaded
/// implementation that would otherwise force it is absent on wasm.
#[test]
fn the_fit_seams_traffic_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<FitRequest>();
    assert_send::<FitDone>();
    assert_send::<FitSubject>();
}

/// **A panic raised inside an egui frame is not swallowed** — the fact
/// the crash ruling rests on, executed rather than assumed.
///
/// A crashed worker is announced by panicking on the UI thread, at the
/// point of detection (`evalseam`'s coalescing machine). That site is
/// inside `<ViewerApp as eframe::App>::ui`, which runs inside
/// `egui::Context::run`, which runs inside eframe's winit event loop.
/// **If anything up that stack caught the unwind, the loudest thing
/// this crate does would be a no-op** — strictly worse than the silence
/// it replaced, because the loudness would be a lie.
///
/// This row executes the layer nearest the panic: it plants one inside
/// a panel closure and asserts the unwind leaves `Context::run` rather
/// than being absorbed by egui's own frame bookkeeping. **What it does
/// NOT execute** is eframe and winit, which have no headless door here;
/// those were established by reading, at the pinned versions the
/// manifest names: `egui`, `eframe`, `egui-winit` and `egui-wgpu`
/// 0.36.1 contain no `catch_unwind` at all (eframe's only panic
/// machinery is `web/panic_handler.rs`, a `set_hook` on the wasm
/// build), and `winit` 0.30.13 has none on the linux backends this
/// crate builds against — it catches on macOS and Windows only, and
/// both re-raise (`macos/event_loop.rs`'s two `resume_unwind` sites,
/// `windows/event_loop.rs`'s one).
///
/// So the runtime value that would make this row false is a toolkit
/// UPGRADE that adds a catch, which is exactly the change that would
/// make the crash announcement worthless and exactly what nothing else
/// here would notice.
#[cfg(feature = "app")]
#[test]
fn a_panic_inside_an_egui_frame_is_not_swallowed() {
    // `Context::run_ui` is eframe's own per-frame call, at this
    // version, and its closure argument is where `eframe::App::ui` —
    // and so `ViewerApp::ui`, and so the seam read — is invoked:
    // `eframe-0.36.1/src/native/epi_integration.rs`'s
    // `self.egui_ctx.run_ui(raw_input, |ui| …)`, mirrored in the wgpu
    // and glow integrations and in the web runner. So this is the real
    // door and not a door-shaped stand-in.
    let ctx = egui::Context::default();
    let escaped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = ctx.run_ui(egui::RawInput::default(), |_ui| {
            panic!("the planted panic");
        });
    }));
    let payload = escaped.expect_err("egui must not absorb a panic raised inside a frame");
    assert_eq!(
        payload.downcast_ref::<&str>().copied(),
        Some("the planted panic"),
        "and it must be the SAME panic, not one egui re-raised of its own",
    );
}

/// **A run is served what was evaluated of its document beside the seam**
/// ([`EvalRequest::kept`]): a takeover's door evaluates one before it writes
/// its rebinds. Red if the seam holds results of its own instead.
#[test]
fn a_run_is_served_what_was_evaluated_beside_the_seam() {
    let tol = Tol::witness();
    let (doc, _profile, _extrude) = common::parametric_plate(tol);
    let kept = KeptResults::default();
    let beside = pncad::document::Answered::evaluate(
        Arc::new(doc.clone()),
        Some(&kept),
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
    .expect("nothing stops the run");
    assert!(beside.evaluation().recomputed > 0);
    let mut seam = InlineEvaluator::new();
    seam.submit(EvalRequest {
        generation: Generation::FIRST,
        doc: Arc::new(doc),
        tol,
        resolver: None,
        kept: (kept, RunOf::Committed),
    });
    let done = seam.poll().expect("the run answers");
    let run = (done.ended())
        .expect("its last word")
        .expect("nothing stops the run");
    assert_eq!(run.recomputed, 0, "every node read off the run beside it");
}

/// Results that nothing was kept in yet, for a run of its own.
fn unkept() -> (KeptResults<f64>, RunOf) {
    (KeptResults::default(), RunOf::Committed)
}

/// Two parts, and a run held inside each at once.
#[cfg(not(target_family = "wasm"))]
#[derive(Debug)]
struct HoldsBoth {
    parts: [(pncad::document::DocRef, pncad::document::ProfileDoc); 2],
    read: [std::sync::atomic::AtomicUsize; 2],
    reached: std::sync::Mutex<std::sync::mpsc::Sender<usize>>,
    go: [std::sync::Mutex<Option<std::sync::mpsc::Receiver<()>>>; 2],
}

#[cfg(not(target_family = "wasm"))]
impl pncad::document::PartResolver for HoldsBoth {
    fn resolve(
        &self,
        doc_ref: &pncad::document::DocRef,
        _: Tol,
    ) -> Result<pncad::document::ProfileDoc, pncad::document::ResolveFailure> {
        let at = usize::from(self.parts[1].0 == *doc_ref);
        if self.read[at].fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1 {
            let go = self.go[at].lock().expect("one reader").take();
            self.reached.lock().expect("held").send(at).expect("heard");
            let _ = go
                .expect("once")
                .recv_timeout(std::time::Duration::from_secs(20));
        }
        Ok(self.parts[at].1.clone())
    }
}

/// **A state seen on the way is no last word, whatever it says.** Two steps
/// run at once and the run is canceled: the first to end stops the run,
/// and the second then settles in a run that says it has halted. A session
/// that lands such a state goes on waiting, and is told of the cancel by
/// the last word alone. Red if `land` reads the last word off
/// [`pncad::document::Underway::halted`].
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_state_on_the_way_is_no_last_word_though_the_run_has_halted() {
    use pncad::document::RunWatch;
    let tol = Tol::witness();
    let two = two_parts(tol);
    let (reached, hears) = std::sync::mpsc::channel();
    let (go_a, a) = std::sync::mpsc::channel();
    let (go_b, b) = std::sync::mpsc::channel();
    let store = Arc::new(HoldsBoth {
        parts: two.store.parts.clone(),
        read: Default::default(),
        reached: std::sync::Mutex::new(reached),
        go: [a, b].map(|go| std::sync::Mutex::new(Some(go))),
    });
    let doc = Arc::new(two.host);
    let cancel = CancelToken::new();
    let (tells, told) = std::sync::mpsc::channel();
    let tells = std::sync::Mutex::new(tells);
    let wait = std::time::Duration::from_secs(20);
    let (state, ran) = std::thread::scope(|scope| {
        let run = scope.spawn(|| {
            let tell = |run: &pncad::document::Underway<f64>| {
                if run.halted().is_some() {
                    tells
                        .lock()
                        .expect("held")
                        .send(run.clone())
                        .expect("heard");
                }
            };
            pncad::document::evaluate_seen::<f64>(
                &doc,
                None,
                &cancel,
                &EvalOptions {
                    parallel: true,
                    resolver: Some(store.clone()),
                    ..EvalOptions::default()
                },
                &RunWatch::telling(&tell),
                tol,
            )
        });
        hears.recv_timeout(wait).expect("one part is being built");
        hears.recv_timeout(wait).expect("and the other beside it");
        cancel.cancel();
        go_a.send(()).expect("held");
        // The first seat comes free, looks at the token and stops the run,
        // while the second still builds.
        let state = told.recv_timeout(wait).expect("the run halts");
        go_b.send(()).expect("held");
        (state, run.join().expect("no panic"))
    });
    let stopped = ran.expect_err("it was canceled");
    let mut session = DocSession::inline(doc.as_ref().clone(), tol);
    let generation = session.generation();
    let on_the_way = EvalSeen {
        generation,
        doc: Arc::clone(&doc),
        word: Word::OnTheWay(state),
    };
    assert!(!on_the_way.is_last());
    assert_eq!(session.land(on_the_way), Landing::Underway);
    let last = EvalSeen::last(generation, doc, Err(stopped));
    assert_eq!(session.land(last), Landing::Canceled);
}

/// **What `poll` hands out, over 100 drawn orders of submit, cancel, wait
/// and poll**: of a run that a later submit replaced its last word alone, at
/// most once and of its own document; nothing after a run's last word; and
/// the last word of the newest always.
#[cfg(not(target_family = "wasm"))]
#[test]
fn every_order_of_submit_cancel_and_poll_keeps_the_last_word_last() {
    let tol = Tol::witness();
    let mut doc = common::parametric_plate(tol).0;
    for _ in 0..12 {
        doc = common::inserted(&doc, common::square(0.03), tol).0;
    }
    let doc = Arc::new(doc);
    let (mut on_the_way, mut lasts) = (0, 0);
    for seed in 1..=100_u64 {
        let kept = KeptResults::default();
        let mut seam = viewer::evalseam::ThreadEvaluator::new();
        let mut draw = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut generation = Generation::FIRST;
        let (mut asked, mut ended) = (None, false);
        let mut replaced = std::collections::BTreeSet::new();
        let mut take = |seam: &mut viewer::evalseam::ThreadEvaluator, asked, ended: &mut bool| {
            let Some(seen) = seam.poll() else { return };
            assert!(!*ended, "seed {seed}: something after the last word");
            if Some(seen.generation) != asked {
                assert!(seen.is_last(), "seed {seed}: a replaced run on its way");
                assert!(replaced.insert(seen.generation), "seed {seed}: twice");
                assert!(seam.busy(), "seed {seed}");
                return;
            }
            *ended = seen.is_last();
            assert_eq!(seam.busy(), !*ended, "seed {seed}");
            if *ended {
                lasts += 1;
            } else {
                on_the_way += 1;
            }
        };
        for _ in 0..24 {
            draw ^= draw << 13;
            draw ^= draw >> 7;
            draw ^= draw << 17;
            match draw % 8 {
                0 | 1 => {
                    generation = generation.next();
                    seam.submit(EvalRequest {
                        generation,
                        doc: Arc::clone(&doc),
                        tol,
                        resolver: None,
                        kept: (kept.clone(), RunOf::Committed),
                    });
                    (asked, ended) = (Some(generation), false);
                }
                2 => seam.cancel(),
                3 => std::thread::sleep(std::time::Duration::from_micros(draw >> 54)),
                _ => take(&mut seam, asked, &mut ended),
            }
        }
        let started = std::time::Instant::now();
        while asked.is_some() && !ended {
            take(&mut seam, asked, &mut ended);
            assert!(
                started.elapsed().as_secs() < 20,
                "seed {seed}: no last word"
            );
        }
        assert!(seam.poll().is_none(), "seed {seed}");
        assert!(!seam.busy(), "seed {seed}");
    }
    assert!(
        on_the_way > 0 && lasts > 0,
        "{on_the_way} on the way, {lasts} last"
    );
}
