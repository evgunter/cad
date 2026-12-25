//! **A re-evaluation asks again only what changed.** A value the memo
//! serves brings what was read off it: the gather of a body no door
//! assembled (`product::KeptGather`). A run that stopped short hands
//! the next what it finished, beside what the last completed run left
//! (`eval::Unreached`). None of it changes an answer.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::corpus;
use crate::fixture::{self, len};
use editor_core::test_support::evaluate_to_a_stop;
use editor_core::{
    Advisory, CancelToken, ChecksConfig, Coord, DocEdit, EvalOptions, Evaluation, Formula, Halted,
    Node, Operand, PriorRun, ProfileDoc, RecipeNodeId, Severity, SlotId, Subject, TargetAxis,
    Underway, VarId, evaluate, product_recorded, run_checks_at_rest_on,
};
use geom_core::Tol;
use geom_core::k_stats::Bracket;

fn run(doc: &ProfileDoc, prior: Option<&dyn PriorRun<f64>>) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        prior,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing stops the run")
}

/// A run over `prior`, stopped by a budget of one listing step.
fn out_of_budget(doc: &ProfileDoc, prior: &dyn PriorRun<f64>) -> Underway<f64> {
    let opts = EvalOptions {
        member_budget: 1,
        ..EvalOptions::default()
    };
    let stopped = evaluate_to_a_stop(doc, Some(prior), &CancelToken::new(), &opts, Tol::witness());
    assert!(matches!(
        stopped.halted(),
        Some(Halted::Exhausted { budget: 1, .. })
    ));
    stopped
}

/// Everything a landing says of `doc`: its product, or why it has none,
/// and the at-rest checks.
fn landed(doc: &ProfileDoc, ev: &Evaluation<f64>, cfg: &ChecksConfig) -> String {
    let tol = Tol::witness();
    let product = product_recorded(doc, ev, tol);
    let said = format!("{product:?}");
    let subject = match &product {
        Ok(product) => Subject::Product(product),
        Err(_) => return said,
    };
    let checks = run_checks_at_rest_on(doc, ev, subject, cfg, tol).map(|(report, _)| report);
    format!("{said}\n{checks:?}")
}

/// `doc` with an edit nothing in it reads: another block, in a space of
/// its own.
fn beside(doc: &ProfileDoc) -> ProfileDoc {
    block(doc.clone(), (9.0, 10.0), (9.0, 10.0), 0.5).0
}

fn deepened(doc: &ProfileDoc, body: RecipeNodeId, to: f64) -> ProfileDoc {
    fixture::step(
        doc.clone(),
        DocEdit::SetParam {
            node: body,
            slot: SlotId::Distance,
            value: fixture::len(to).into(),
            fresh: Vec::new(),
        },
    )
    .0
}

/// The connectedness check alone, which decides nothing over a finished
/// body.
fn counting() -> ChecksConfig {
    ChecksConfig {
        connectedness: Advisory::Warn,
        unproven_coincidence: Advisory::Off,
        at_rest: Severity::Off,
        unused: Advisory::Off,
    }
}

/// **The landing after an edit the product does not read gathers nothing
/// again, and logs what the first did**: it is handed the first one's
/// gather, whose decisions are on its log as they were on the first's.
/// Red if it gathers again: the gather kept after it is then another one,
/// with a record of its own. Red if the gather is handed on without its
/// decisions: the second log is then empty.
#[test]
fn a_landing_over_an_unchanged_product_gathers_nothing_again() {
    // A body holding a contact record: the gather confirms it again, and
    // decides nothing of a finished body that holds none.
    let mut r = fixture::Recorder::new();
    let (body, cutter) =
        crate::a_gather_records_its_gate_at_its_door::touching_and_its_cutter(&mut r);
    let (doc, copy) = fixture::insert(
        r.doc,
        Node::place(body, VarId::WORLD, editor_core::stand().bundle()),
    );
    let doc = fixture::step(
        doc,
        DocEdit::SetProduct {
            product: Some(Operand::Node(copy)),
        },
    )
    .0;
    let decided = |doc: &ProfileDoc, ev: &Evaluation<f64>| {
        let bracket = Bracket::open();
        let said = landed(doc, ev, &counting());
        (bracket.finish(), said)
    };
    let first = run(&doc, None);
    let (at_first, _) = decided(&doc, &first);
    assert!(!at_first.verdicts.is_empty(), "the first landing decides");

    let edited = beside(&doc);
    let ev = run(&edited, Some(&first));
    let gather = |doc: &ProfileDoc, ev: &Evaluation<f64>| {
        product_recorded(doc, ev, Tol::witness())
            .expect("it gathers")
            .sym
    };
    let kept = gather(&doc, &first);
    let (again, said) = decided(&edited, &ev);
    assert!(
        std::sync::Arc::ptr_eq(&kept, &gather(&edited, &ev)),
        "the next landing, over the same body, is handed the first one's gather"
    );
    assert_eq!(again, at_first, "and logs what the first did");
    assert_eq!(said, landed(&edited, &run(&edited, None), &counting()));

    // The cut deepens and the touch stays.
    let thicker = deepened(&edited, cutter, 0.011);
    let ev = run(&thicker, Some(&ev));
    let (changed, said) = decided(&thicker, &ev);
    assert_eq!(
        changed.verdicts.len(),
        at_first.verdicts.len(),
        "a changed body is asked as the first was"
    );
    assert_eq!(said, landed(&thicker, &run(&thicker, None), &counting()));
}

/// **What stopped runs leave is let go when one completes**: runs that
/// each build a block the next one's document has deleted, all stopped
/// at the row after it, then one that completes. Until then the deleted
/// blocks' results are held, for an undo to find.
#[test]
fn a_completed_run_lets_go_of_what_stopped_ones_left() {
    let doc = ProfileDoc::empty_derived("deleted-while-stopped", Tol::witness());
    let (doc, i) = fixture::index(doc, "i", 5);
    let (doc, plate) = block(doc, (0.0, 0.5), (0.0, 0.5), 0.5);
    let row = |doc: ProfileDoc| {
        let along = Formula::mul(fixture::scalar_of(i), len(1.0)).unwrap();
        fixture::family_of(doc, plate, vec![(Coord::slide(TargetAxis::X), along)]).0
    };
    let first = run(&row(doc.clone()), None);
    let mut prior: Option<Underway<f64>> = None;
    let mut held = Vec::new();
    for k in 0..4 {
        let (with, body) = block(
            doc.clone(),
            (2.0, 3.0),
            (2.0, 3.0),
            0.5 + 0.125 * f64::from(k),
        );
        let before = prior.as_ref().map(|run| run as &dyn PriorRun<f64>);
        let stopped = out_of_budget(&row(with), before.unwrap_or(&first));
        held.push(std::sync::Arc::downgrade(built(&stopped, body)));
        prior = Some(stopped);
    }
    let alive = || held.iter().filter(|w| w.strong_count() > 0).count();
    assert_eq!(alive(), held.len());
    let prior = prior.expect("four runs stopped");
    let done = run(&row(doc), Some(&prior));
    drop(prior);
    assert_eq!(alive(), 0);
    drop(done);
}

/// **A cylinder split in two, both halves placed in the product, lands
/// again gathering nothing again, and logging what the first landing
/// did**: the halves are read out of one value, and neither's gather
/// replaces the other's at a landing. Red if the product's pieces are
/// gathered at each landing: the second then runs as many gathers as the
/// first. Red if the gather is handed on without its decisions: the
/// second log is then empty.
#[test]
fn two_halves_of_one_split_land_again_gathering_nothing_again() {
    let split = corpus::documents()
        .into_iter()
        .find(|d| d.name == "cut_cylinder")
        .expect("the corpus has a split");
    let first = run(&split.doc, None);
    let landing = |doc: &ProfileDoc, ev: &Evaluation<f64>| {
        let before = editor_core::gathers_on_this_thread();
        let bracket = Bracket::open();
        let said = landed(doc, ev, &counting());
        assert!(said.starts_with("Ok"), "{said}");
        let gathers = editor_core::gathers_on_this_thread() - before;
        (bracket.finish(), gathers)
    };
    let (at_first, gathers) = landing(&split.doc, &first);
    assert!(!at_first.verdicts.is_empty(), "the first landing decides");
    assert_eq!(gathers, 2, "the landing's, and the product's pieces'");
    let edited = beside(&split.doc);
    let ev = run(&edited, Some(&first));
    let (again, gathers) = landing(&edited, &ev);
    assert_eq!(gathers, 1, "the landing's alone");
    assert_eq!(again, at_first, "and it logs what the first did");
}

/// **Every corpus document lands the same over its memo as from
/// nothing**, after an edit nothing reads and after its own bump, which
/// changes what its product reads. Red if a gather or a count is served
/// for a body it was not made from.
fn the_corpus_lands_as_from_nothing(part: usize, of: usize) {
    let cfg = ChecksConfig {
        at_rest: Severity::Warn,
        ..counting()
    };
    for (_, d) in corpus::documents()
        .into_iter()
        .enumerate()
        .filter(|(i, _)| i % of == part)
    {
        let first = run(&d.doc, None);
        landed(&d.doc, &first, &cfg);
        for (what, edited) in [("beside", beside(&d.doc)), ("bumped", d.bumped())] {
            let memo = run(&edited, Some(&first));
            // Twice: the second reads what the first kept.
            let kept = [landed(&edited, &memo, &cfg), landed(&edited, &memo, &cfg)];
            let fresh = landed(&edited, &run(&edited, None), &cfg);
            for said in kept {
                assert!(said == fresh, "{}, {what}: the landing differs", d.name);
            }
        }
    }
}

#[test]
fn the_corpus_lands_as_from_nothing_part_0() {
    the_corpus_lands_as_from_nothing(0, 4);
}

#[test]
fn the_corpus_lands_as_from_nothing_part_1() {
    the_corpus_lands_as_from_nothing(1, 4);
}

#[test]
fn the_corpus_lands_as_from_nothing_part_2() {
    the_corpus_lands_as_from_nothing(2, 4);
}

#[test]
fn the_corpus_lands_as_from_nothing_part_3() {
    the_corpus_lands_as_from_nothing(3, 4);
}

/// A block, `i` copies of it in a row, and a block after them.
struct Row {
    doc: ProfileDoc,
    before: RecipeNodeId,
    row: RecipeNodeId,
    after: RecipeNodeId,
}

fn row() -> Row {
    let doc = ProfileDoc::empty_derived("rerun-row", Tol::witness());
    let (doc, i) = fixture::index(doc, "i", 5);
    let (doc, before) = block(doc, (0.0, 0.5), (0.0, 0.5), 0.5);
    let along = Formula::mul(fixture::scalar_of(i), fixture::len(1.0)).unwrap();
    let (doc, row) = fixture::family_of(doc, before, vec![(Coord::slide(TargetAxis::X), along)]);
    let (doc, after) = block(doc, (3.0, 3.5), (3.0, 3.5), 0.5);
    Row {
        doc,
        before,
        row,
        after,
    }
}

/// The log of the value `run` built at `id`, or was served.
type Log = std::sync::Arc<Vec<geom_core::k_stats::Verdict>>;

fn built(run: &Underway<f64>, id: RecipeNodeId) -> &Log {
    let stand = run.stand(id).expect("it settled");
    &stand.value().expect("it is one value").verdicts
}

/// Whether `ev` holds at `id` the value that `log` is of: the served one
/// is the prior's.
fn shares(ev: &Evaluation<f64>, log: &Log, id: RecipeNodeId) -> bool {
    std::sync::Arc::ptr_eq(&ev.value(id).expect("it evaluated").verdicts, log)
}

/// **A stopped run's work is the next run's to reuse, and so is what
/// stood before it.** The run in the middle stops at the row, out of a
/// budget of one listing step, as a cancel stops one between two nodes:
/// it has rebuilt the block before the row, and hands out the block after
/// it as the first run made it. Red at the first if only a completed run
/// primes the next, at the second if the stopped one does alone, and at the
/// third if its result stands in the way of the older one with the
/// document's keys.
#[test]
fn a_stopped_run_primes_the_next_beside_the_one_before_it() {
    let Row {
        doc,
        before,
        row,
        after,
    } = row();
    let first = run(&doc, None);
    let deeper = deepened(&doc, before, 0.75);
    let stopped = out_of_budget(&deeper, &first);
    assert!(
        matches!(stopped.halted(), Some(Halted::Exhausted { at, .. }) if at == row),
        "the row passes one step"
    );
    assert!(stopped.stand(before).is_ok());
    let at_first = |id| &first.value(id).expect("it evaluated").verdicts;
    assert!(std::sync::Arc::ptr_eq(
        built(&stopped, after),
        at_first(after)
    ));

    let next = run(&deeper, Some(&stopped));
    assert!(
        shares(&next, built(&stopped, before), before),
        "what it finished"
    );
    assert!(
        shares(&next, at_first(after), after),
        "what stood before it"
    );

    let undone = run(&doc, Some(&stopped));
    assert!(shares(&undone, at_first(before), before), "the edit undone");
    assert_eq!(undone.recomputed, 0, "nothing is built again");

    // Another run stopped over the first: all three are still held.
    let deepest = deepened(&doc, before, 0.875);
    let again = out_of_budget(&deepest, &stopped);
    assert!(shares(
        &run(&deepest, Some(&again)),
        built(&again, before),
        before
    ));
    assert!(shares(&run(&doc, Some(&again)), at_first(before), before));
    assert!(shares(&run(&doc, Some(&again)), at_first(after), after));

    // And one stopped before it reached anything: what the run before it
    // finished is still held.
    let at_once = cancelled(&deeper, &stopped);
    assert!(shares(
        &run(&deeper, Some(&at_once)),
        built(&stopped, before),
        before
    ));
}

/// A run over `prior`, cancelled before its first node.
fn cancelled(doc: &ProfileDoc, prior: &dyn PriorRun<f64>) -> Underway<f64> {
    let cancel = CancelToken::new();
    cancel.cancel();
    let stopped = evaluate_to_a_stop(
        doc,
        Some(prior),
        &cancel,
        &EvalOptions::default(),
        Tol::witness(),
    );
    assert_eq!(stopped.halted(), Some(Halted::Canceled));
    assert_eq!(stopped.recomputed(), 0, "it worked nothing out");
    stopped
}

/// **Two picks of one copy are two gathers**: the copy's value keeps the
/// last, and it answers for the piece it was made from alone. Red if a
/// kept gather is served by the value that holds it.
#[test]
fn a_kept_gather_answers_for_its_own_sources() {
    let doc = ProfileDoc::empty_derived("rerun-picks", Tol::witness());
    let (doc, small) = block(doc, (0.0, 0.5), (0.0, 0.5), 0.5);
    let (doc, large) = block(doc, (3.0, 4.0), (3.0, 4.0), 1.0);
    let (doc, large) = fixture::slid(doc, small, large, [0.0; 3]);
    let (doc, both) = fixture::insert(
        doc,
        Node::Assemble {
            members: editor_core::Bodies::spelled(vec![small.into(), large.into()]),
        },
    );
    let (doc, copy) = fixture::insert(doc, fixture::stood(both));
    let read = |piece: RecipeNodeId| {
        let piece = doc.output(piece, 0).expect("it has a body");
        fixture::step(
            doc.clone(),
            DocEdit::SetProduct {
                product: Some(Operand::pick(Operand::Node(copy), vec![piece])),
            },
        )
        .0
    };
    let mut last = run(&doc, None);
    let mut said = Vec::new();
    for doc in [read(small), read(large), read(small)] {
        last = run(&doc, Some(&last));
        said.push(landed(&doc, &last, &counting()));
        assert_eq!(
            said.last(),
            Some(&landed(&doc, &run(&doc, None), &counting()))
        );
    }
    assert_ne!(said[0], said[1], "the two pieces are two products");
}

/// **A run cancelled before its first node leaves its prior whole**, where
/// an edit left it something to work out.
#[test]
fn a_run_cancelled_at_once_hands_its_prior_on() {
    let Row { doc, before, .. } = row();
    let first = run(&doc, None);
    let stopped = cancelled(&deepened(&doc, before, 0.75), &first);
    let next = run(&doc, Some(&stopped));
    assert_eq!(next.recomputed, 0);
}

/// **A stopped run that was refused its prior hands on nothing of it**:
/// another document's results answer for none of this one's. Red if a
/// refused prior is carried behind the run that refused it.
#[test]
fn a_refused_prior_is_not_handed_on() {
    let Row { doc, before, .. } = row();
    let other = ProfileDoc::empty_derived("rerun-another", Tol::witness());
    let (other, _) = block(other, (0.0, 0.5), (0.0, 0.5), 0.5);
    let foreign = run(&other, None);
    let stopped = out_of_budget(&doc, &foreign);
    assert!(stopped.prior_refused().is_some());
    let next = run(&doc, Some(&stopped));
    assert!(next.prior_refused.is_none(), "it is of this document");
    assert!(shares(&next, built(&stopped, before), before));
    assert_eq!(next.reused, stopped.recomputed(), "what it finished alone");
}
