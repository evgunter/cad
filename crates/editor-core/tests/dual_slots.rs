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
/// every node): at K = 4 on every document with a parameter, its
/// unseeded slots against the unseeded one-slot run. Red under a formula
/// that scales one slot by another's coefficient, a kink that chooses
/// per slot, and a seed that lands in the wrong slot.
#[test]
fn slot_i_of_a_k_slot_build_is_the_one_slot_build_seeded_on_parameter_i() {
    let any = with_params(1);
    assert!(
        any.iter().any(|(_, ps)| ps.len() >= 2),
        "no corpus document has two parameters, so no two slots differ"
    );
    let mut compared = 0;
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
        let swapped: Evaluation<Dual4> = run(&doc.doc, &rec, Seeding::of([q, p]).unwrap(), None);
        let fresh: Evaluation<Dual4> = run(&doc.doc, &rec, Seeding::of([p, q]).unwrap(), None);
        let over: Evaluation<Dual4> =
            run(&doc.doc, &rec, Seeding::of([p, q]).unwrap(), Some(&swapped));
        for slot in 0..4 {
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
        let first: Evaluation<Dual4> = run(&doc.doc, &rec, Seeding::one(p), None);
        let first_over: Evaluation<Dual4> = run(&doc.doc, &rec, Seeding::one(p), Some(&fresh));
        for slot in 0..4 {
            assert_eq!(
                slot_words(&first, slot),
                slot_words(&first_over, slot),
                "{}: slot {slot} read through a prior that differs only in slot 1",
                doc.name
            );
        }
        let again: Evaluation<Dual4> =
            run(&doc.doc, &rec, Seeding::of([p, q]).unwrap(), Some(&fresh));
        assert_eq!(
            again.reused,
            again.order.len(),
            "{}: a run seeded alike reuses every node",
            doc.name
        );
    }
}

/// **At eight slots too**: the corpus row above at the other compiled
/// count, on the documents with the most parameters (each costs nine
/// builds). Red under a `Slots` whose `zip` or `map` is wrong past
/// slot 3, which four slots cannot see.
#[test]
fn slot_i_of_an_eight_slot_build_is_the_one_slot_build_seeded_on_parameter_i() {
    let mut docs = with_params(2);
    docs.sort_by_key(|(_, ps)| core::cmp::Reverse(ps.len()));
    docs.truncate(6);
    assert!(!docs.is_empty(), "no corpus document has two parameters");
    let mut compared = 0;
    for (doc, ps) in &docs {
        compared += slots_match_one_slot_runs::<Dual<f64, Slots<f64, 8>>>(doc, ps, 8);
    }
    assert!(compared > 0, "nothing compared");
}

/// **The corpus rows compare tangents that move**: in some document a
/// node's word in slot 0 and in slot 1 each differs from its unseeded
/// word and from the other's, so the rows above are not agreeing over
/// zero tangents or refused nodes. Red when no dual run of the corpus
/// carries a derivative to a node the digest reads.
#[test]
fn the_corpus_carries_a_derivative_in_two_slots_of_some_node() {
    let mut live = 0;
    for (doc, ps) in with_params(2).into_iter().take(8) {
        let rec = record(&doc.doc);
        let many: Evaluation<Dual4> =
            run(&doc.doc, &rec, Seeding::of([ps[0], ps[1]]).unwrap(), None);
        let (s0, s1, still) = (
            slot_words(&many, 0),
            slot_words(&many, 1),
            slot_words(&many, 3),
        );
        live += s0
            .iter()
            .zip(&s1)
            .zip(&still)
            .filter(|((a, b), z)| a != b && a != z && b != z)
            .count();
    }
    assert!(
        live > 0,
        "no node carries a derivative in both seeded slots"
    );
}

/// **At `Dual<Interval>` through the evaluator**: slot `i` of a
/// four-slot interval build is the one-slot interval build seeded on
/// parameter `i`, value and tangent enclosure and decoration, node by
/// node, on a closed-form document and one with a spline wall (the
/// budget `m10_di_dual_corpus` runs the interval dual on). The `f64`
/// rows cannot see the interval kinks' hull arms or decoration caps.
#[test]
fn slot_i_of_a_four_slot_interval_build_is_its_one_slot_interval_build() {
    use geom_core::{DualInterval, Interval};
    type DualInterval4 = Dual<Interval, Slots<Interval, 4>>;
    let any = |seeding: Seeding| EvalOptions {
        seeding,
        ..EvalOptions::default()
    };
    let docs = corpus::documents();
    let mut compared = 0;
    for name in ["measured_web", "loft_prism"] {
        let doc = docs
            .iter()
            .find(|d| d.name == name)
            .unwrap_or_else(|| panic!("no corpus document {name}"));
        let ps: Vec<VarId> = params(&doc.doc).into_iter().take(4).collect();
        let many = editor_core::test_support::evaluate_any::<DualInterval4>(
            &doc.doc,
            None,
            &CancelToken::new(),
            &any(Seeding::of(ps.clone()).unwrap()),
            Tol::witness(),
        );
        for slot in 0..4 {
            let one = editor_core::test_support::evaluate_any::<DualInterval>(
                &doc.doc,
                None,
                &CancelToken::new(),
                &any(ps
                    .get(slot)
                    .map_or_else(Seeding::default, |&p| Seeding::one(p))),
                Tol::witness(),
            );
            let (want, got) = (slot_words(&one, 0), slot_words(&many, slot));
            assert_eq!(want.len(), got.len(), "{name}: node count, slot {slot}");
            for (w, g) in want.iter().zip(&got) {
                assert_eq!(w, g, "{name}: slot {slot} at node {:?}", w.0);
                compared += 1;
            }
        }
    }
    assert!(compared > 0, "nothing compared");
}

/// **Two nodes share a content key only where every slot agrees**, read
/// off the keys themselves: over two four-slot runs of one document
/// seeded `(p, q)` and `(q, p)`, and a third seeded `(p)`, every node
/// whose key is the same in two runs reads the same word in every slot
/// of both, on the first eight documents with two parameters. The row
/// above reads this through a prior; this one cannot pass by the prior
/// going unused. Red under a key that feeds the value and slot 0 alone.
#[test]
fn nodes_of_two_seedings_with_one_content_key_agree_in_every_slot() {
    let mut two = with_params(2);
    two.truncate(8);
    assert!(!two.is_empty(), "no corpus document has two parameters");
    let (mut shared, mut apart) = (0, 0);
    for (doc, ps) in &two {
        let rec = record(&doc.doc);
        let (p, q) = (ps[0], ps[1]);
        let runs: Vec<Evaluation<Dual4>> = [
            Seeding::of([p, q]).unwrap(),
            Seeding::of([q, p]).unwrap(),
            Seeding::one(p),
            Seeding::one(q),
        ]
        .into_iter()
        .map(|s| run(&doc.doc, &rec, s, None))
        .collect();
        let words: Vec<Vec<_>> = runs
            .iter()
            .map(|ev| (0..4).map(|slot| slot_words(ev, slot)).collect())
            .collect();
        for a in 0..runs.len() {
            for b in a + 1..runs.len() {
                for (i, &id) in runs[a].order.iter().enumerate() {
                    let key = |ev: &Evaluation<Dual4>| {
                        ev.result(id).and_then(editor_core::NodeResult::content_key)
                    };
                    let (Some(ka), Some(kb)) = (key(&runs[a]), key(&runs[b])) else {
                        continue;
                    };
                    if ka != kb {
                        apart += 1;
                        continue;
                    }
                    shared += 1;
                    for (slot, (wa, wb)) in words[a].iter().zip(&words[b]).enumerate() {
                        assert_eq!(
                            wa[i], wb[i],
                            "{}: node {id:?} has one key in runs {a} and {b} and differs in slot {slot}",
                            doc.name
                        );
                    }
                }
            }
        }
    }
    assert!(shared > 0 && apart > 0, "shared {shared}, apart {apart}");
}

/// **A solve's zero test and its angle read every slot**: a dual zero
/// in value is zero everywhere only with every slot zero, whichever
/// slot moves, and the solve's angle carries in slot `i` what the
/// one-slot solve seeded there carries. Red under a zero test that
/// reads the first slot alone.
#[test]
fn a_solves_zero_test_and_angle_read_every_slot() {
    use editor_core::mate::SolveScalar;
    assert!(Dual4::still(0.0).zero_everywhere());
    for slot in (0..4).map(TangentSlot) {
        let moved = Dual4::seeded(0.0, slot).unwrap();
        assert!(!moved.zero_everywhere(), "slot {} moves", slot.0);
        // y = 3·s, x = 2 − s, with s the parameter seeded in `slot`.
        let s4 = Dual4::seeded(0.25, slot).unwrap();
        let s1 = Dual64::variable(0.25);
        let (three, two) = (Dual4::still(3.0), Dual4::still(2.0));
        let got = SolveScalar::solve_atan2(three * s4, two - s4);
        let want = SolveScalar::solve_atan2(Dual64::constant(3.0) * s1, Dual64::constant(2.0) - s1);
        assert_eq!(got.value.to_bits(), want.value.to_bits());
        for other in (0..4).map(TangentSlot) {
            let expect = if other == slot { want.deriv } else { 0.0 };
            assert_eq!(
                got.slot(other).unwrap().to_bits(),
                expect.to_bits(),
                "seeded in {}, read in {}",
                slot.0,
                other.0
            );
        }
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
    println!("doc n f64_ms dual1_ms k4_ms k8_ms");
    let mut sums = [0.0; 4];
    for (doc, ps) in with_params(1) {
        let rec = record(&doc.doc);
        let d = &doc.doc;
        let seed = |k: usize| Seeding::of(ps.iter().copied().take(k)).unwrap();
        let row = [
            time(&|| drop(record(d))),
            time(&|| drop(run::<Dual64>(d, &rec, seed(1), None))),
            time(&|| drop(run::<Dual4>(d, &rec, seed(4), None))),
            time(&|| drop(run::<Dual<f64, Slots<f64, 8>>>(d, &rec, seed(8), None))),
        ];
        for (s, r) in sums.iter_mut().zip(row) {
            *s += r;
        }
        println!(
            "{} {} {:.3} {:.3} {:.3} {:.3}",
            doc.name,
            ps.len(),
            row[0],
            row[1],
            row[2],
            row[3]
        );
    }
    println!(
        "SUM - {:.3} {:.3} {:.3} {:.3}",
        sums[0], sums[1], sums[2], sums[3]
    );
    println!("doc n nodes reused_1slot_q_over_p reused_4slot_qp_over_pq");
    for (doc, ps) in with_params(2) {
        let rec = record(&doc.doc);
        let d = &doc.doc;
        let p1: Evaluation<Dual64> = run(d, &rec, Seeding::one(ps[0]), None);
        let q1: Evaluation<Dual64> = run(d, &rec, Seeding::one(ps[1]), Some(&p1));
        let pq: Evaluation<Dual4> = run(d, &rec, Seeding::of([ps[0], ps[1]]).unwrap(), None);
        let qp: Evaluation<Dual4> = run(d, &rec, Seeding::of([ps[1], ps[0]]).unwrap(), Some(&pq));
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
