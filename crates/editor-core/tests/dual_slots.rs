//! **A dual's tangent holds a compiled count of slots** (DUAL-DESIGN
//! DL1, DL2): over the Band 4 corpus, slot `i` of a K-slot build is the
//! one-slot build seeded on slot `i`'s parameter, value and tangent bit
//! for bit, node by node; and a memo entry is shared between two
//! seedings only where every slot's bits agree.
//!
//! The scalar-level half — every formula and every kink, ON the kink —
//! is `geom_core::dual`'s `slots` rows; these are the same claim through
//! the whole evaluator.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::{self, CorpusDoc};
use crate::fixture::value_channel::{ValueChannelBits, tangent_digest_nodes};
use editor_core::{
    CancelToken, EvalOptions, Evaluation, FreeVar, ProfileDoc, Seeding, VarId, evaluate,
    evaluate_recorded,
};
use geom_core::{Dual, Dual64, Slots, TangentSlot, Tol};

type Dual2 = Dual<f64, Slots<f64, 2>>;
type Dual4 = Dual<f64, Slots<f64, 4>>;

/// The document's continuous free parameters, in declaration order: the
/// ones a seeding can name.
fn params(doc: &ProfileDoc) -> Vec<VarId> {
    doc.free_vars()
        .filter(|(_, free)| matches!(free, FreeVar::Continuous { .. }))
        .map(|(id, _)| id)
        .collect()
}

/// The build of record every dual run below is bound to.
fn record(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default().of_record(),
        Tol::witness(),
    )
}

/// A dual run of `doc` seeded by `seeding`, bound to `record`, over
/// `prior` as its memo.
fn run<T>(
    doc: &ProfileDoc,
    record: &Evaluation<f64>,
    seeding: Seeding,
    prior: Option<&Evaluation<T>>,
) -> Evaluation<T>
where
    T: editor_core::BoundToRecord<Record = f64>,
{
    evaluate_recorded::<T>(
        doc,
        prior,
        record,
        &CancelToken::new(),
        &EvalOptions {
            seeding,
            ..EvalOptions::default()
        },
        Tol::witness(),
    )
}

/// Slot `slot` of `ev`, node by node, with each node's id: the words a
/// one-slot run's slot 0 is compared with.
fn slot_words<T>(ev: &Evaluation<T>, slot: usize) -> Vec<(editor_core::RecipeNodeId, u64, usize)>
where
    T: topo::AtRestPolicy + geom_core::Decide + ValueChannelBits,
{
    tangent_digest_nodes(ev, TangentSlot(slot))
}

/// The corpus documents with at least `n` continuous parameters.
fn with_params(n: usize) -> Vec<(CorpusDoc, Vec<VarId>)> {
    corpus::documents()
        .into_iter()
        .map(|d| {
            let p = params(&d.doc);
            (d, p)
        })
        .filter(|(_, p)| p.len() >= n)
        .collect()
}

/// Every slot of a K-slot run against the one-slot run seeded on that
/// slot's parameter (or unseeded, for a slot the seeding leaves empty),
/// value and tangent, node by node; the first node that differs named.
fn slots_match_one_slot_runs<T>(doc: &CorpusDoc, ps: &[VarId], k: usize) -> usize
where
    T: editor_core::BoundToRecord<Record = f64> + ValueChannelBits,
{
    let rec = record(&doc.doc);
    let seeded: Vec<VarId> = ps.iter().copied().take(k).collect();
    let many: Evaluation<T> = run(&doc.doc, &rec, Seeding::of(seeded.clone()).unwrap(), None);
    let mut compared = 0;
    for slot in 0..k {
        let one: Evaluation<Dual64> = run(
            &doc.doc,
            &rec,
            seeded
                .get(slot)
                .map_or_else(Seeding::default, |&p| Seeding::one(p)),
            None,
        );
        let (want, got) = (slot_words(&one, 0), slot_words(&many, slot));
        assert_eq!(
            want.len(),
            got.len(),
            "{}: node count, slot {slot}",
            doc.name
        );
        for (w, g) in want.iter().zip(&got) {
            assert!(w.2 > 0, "{}: node {:?} fed nothing", doc.name, w.0);
            assert_eq!(
                w, g,
                "{}: K = {k}, slot {slot} differs from the one-slot run at node {:?}",
                doc.name, w.0
            );
            compared += 1;
        }
    }
    compared
}

/// **Slot `i` of a K-slot build is the one-slot build seeded on
/// parameter `i`, bit for bit, over the corpus** (value and tangent,
/// every node): at K = 2 on every document with two parameters or more,
/// and at K = 4 on every document with any, its unseeded slots against
/// the unseeded one-slot run. Red under a formula that scales one slot
/// by another's coefficient, a kink that chooses per slot, and a seed
/// that lands in the wrong slot.
#[test]
fn slot_i_of_a_k_slot_build_is_the_one_slot_build_seeded_on_parameter_i() {
    let two = with_params(2);
    assert!(!two.is_empty(), "no corpus document has two parameters");
    let mut compared = 0;
    for (doc, ps) in &two {
        compared += slots_match_one_slot_runs::<Dual2>(doc, ps, 2);
    }
    let any = with_params(1);
    for (doc, ps) in &any {
        compared += slots_match_one_slot_runs::<Dual4>(doc, ps, 4);
    }
    assert!(compared > 0, "nothing compared");
}

/// **Two seedings share a memo entry only where every slot's bits
/// agree** (DL2), through the evaluator: a run seeded `(p, q)` over a
/// prior seeded `(q, p)` reads, node for node and slot for slot, what
/// the same run reads with no prior; a run seeded `(p)` over a prior
/// seeded `(p, q)`, alike in slot 0 everywhere, reads what it reads
/// fresh — a key that fed only the first slot would serve the prior's
/// slot 1 there; and a run over a prior seeded alike reuses every node.
#[test]
fn two_seedings_share_a_memo_entry_only_where_every_slot_agrees() {
    let two = with_params(2);
    assert!(!two.is_empty(), "no corpus document has two parameters");
    for (doc, ps) in &two {
        let rec = record(&doc.doc);
        let (p, q) = (ps[0], ps[1]);
        let swapped: Evaluation<Dual2> = run(&doc.doc, &rec, Seeding::of([q, p]).unwrap(), None);
        let fresh: Evaluation<Dual2> = run(&doc.doc, &rec, Seeding::of([p, q]).unwrap(), None);
        let over: Evaluation<Dual2> =
            run(&doc.doc, &rec, Seeding::of([p, q]).unwrap(), Some(&swapped));
        for slot in 0..2 {
            assert_eq!(
                slot_words(&fresh, slot),
                slot_words(&over, slot),
                "{}: slot {slot} read through the swapped prior differs from a fresh run",
                doc.name
            );
        }
        // Slot 0 alike, slot 1 not: a node downstream of `q` alone
        // agrees with the prior in its value and slot 0, so only slot
        // 1's bits keep the prior's tangent out of this run.
        let first: Evaluation<Dual2> = run(&doc.doc, &rec, Seeding::one(p), None);
        let first_over: Evaluation<Dual2> = run(&doc.doc, &rec, Seeding::one(p), Some(&fresh));
        for slot in 0..2 {
            assert_eq!(
                slot_words(&first, slot),
                slot_words(&first_over, slot),
                "{}: slot {slot} read through a prior that differs only in slot 1",
                doc.name
            );
        }
        let again: Evaluation<Dual2> =
            run(&doc.doc, &rec, Seeding::of([p, q]).unwrap(), Some(&fresh));
        assert_eq!(
            again.reused,
            again.order.len(),
            "{}: a run seeded alike reuses every node",
            doc.name
        );
    }
}

/// **The build time of each compiled count** against the plain `f64`
/// build and the one-slot dual, per document with parameters (the
/// figure the counts are chosen by), and the memo's hit rate on one
/// document seeded on different parameters. A measurement, not a gate:
/// `CAD_SLOT_REPS` repetitions (default 5), median printed.
///
/// `cargo nextest run -p editor-core --test all dual_slots::timing
/// --run-ignored only --no-capture` (release profile for the figures).
#[test]
#[ignore = "a measurement: run by hand, see the doc comment"]
fn timing() {
    let reps: usize = std::env::var("CAD_SLOT_REPS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let time = |f: &dyn Fn()| {
        median(
            (0..reps)
                .map(|_| {
                    let t = std::time::Instant::now();
                    f();
                    t.elapsed().as_secs_f64() * 1e3
                })
                .collect(),
        )
    };
    println!("doc n f64_ms dual1_ms k2_ms k4_ms k8_ms");
    let mut sums = [0.0; 5];
    for (doc, ps) in with_params(1) {
        let rec = record(&doc.doc);
        let d = &doc.doc;
        let seed = |k: usize| Seeding::of(ps.iter().copied().take(k)).unwrap();
        let row = [
            time(&|| drop(record(d))),
            time(&|| drop(run::<Dual64>(d, &rec, seed(1), None))),
            time(&|| drop(run::<Dual2>(d, &rec, seed(2), None))),
            time(&|| drop(run::<Dual4>(d, &rec, seed(4), None))),
            time(&|| drop(run::<Dual<f64, Slots<f64, 8>>>(d, &rec, seed(8), None))),
        ];
        for (s, r) in sums.iter_mut().zip(row) {
            *s += r;
        }
        println!(
            "{} {} {:.3} {:.3} {:.3} {:.3} {:.3}",
            doc.name,
            ps.len(),
            row[0],
            row[1],
            row[2],
            row[3],
            row[4]
        );
    }
    println!(
        "SUM - {:.3} {:.3} {:.3} {:.3} {:.3}",
        sums[0], sums[1], sums[2], sums[3], sums[4]
    );
    println!("doc n nodes reused_1slot_q_over_p reused_2slot_qr_over_pq");
    for (doc, ps) in with_params(2) {
        let rec = record(&doc.doc);
        let d = &doc.doc;
        let p1: Evaluation<Dual64> = run(d, &rec, Seeding::one(ps[0]), None);
        let q1: Evaluation<Dual64> = run(d, &rec, Seeding::one(ps[1]), Some(&p1));
        let pq: Evaluation<Dual2> = run(d, &rec, Seeding::of([ps[0], ps[1]]).unwrap(), None);
        let qp: Evaluation<Dual2> = run(d, &rec, Seeding::of([ps[1], ps[0]]).unwrap(), Some(&pq));
        println!(
            "{} {} {} {} {}",
            doc.name,
            ps.len(),
            q1.order.len(),
            q1.reused,
            qp.reused
        );
    }
}
