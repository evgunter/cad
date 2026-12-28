//! **The compiled slot counts through the evaluator** (DUAL-DESIGN DL1,
//! DL2), beside `dual_slots`: what its rows leave out. Eight slots, with
//! a seeding that fills more than four of them; the interval base; a
//! prior taken under another seeding order and another length; and the
//! seeding's refusals at a count above one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::{self, CorpusDoc};
use crate::dual_slots::params;
use crate::fixture::value_channel::{ValueChannelBits, tangent_digest_nodes};
use editor_core::test_support::{AnyEvaluate, evaluate_any};
use editor_core::{
    CancelToken, EvalOptions, Evaluation, NodeErrorKind, NodeStanding, NotCarried, ProfileDoc,
    RecipeNodeId, SeedError, Seeding, VarId,
};
use geom_core::{Dual, Dual64, Dual64x4, DualInterval, Interval, Slots, TangentSlot, Tol};

type F8 = Dual<f64, Slots<f64, 8>>;
type I4 = Dual<Interval, Slots<Interval, 4>>;

/// A scalar these rows evaluate at and digest.
trait Lane: AnyEvaluate + ValueChannelBits + topo::AtRestPolicy + geom_core::Decide {}
impl<T: AnyEvaluate + ValueChannelBits + topo::AtRestPolicy + geom_core::Decide> Lane for T {}

/// `doc` evaluated at `T` under `seeding`, over `prior` as its memo.
fn run<T: Lane>(
    doc: &ProfileDoc,
    seeding: Seeding,
    prior: Option<&Evaluation<T>>,
) -> Evaluation<T> {
    evaluate_any::<T>(
        doc,
        prior,
        &CancelToken::new(),
        &EvalOptions {
            seeding,
            ..EvalOptions::default()
        },
        Tol::witness(),
    )
}

/// Every node's value with `slot` of its tangent beside it.
fn words<T: Lane>(ev: &Evaluation<T>, slot: usize) -> Vec<(RecipeNodeId, u64, usize)> {
    tangent_digest_nodes(ev, TangentSlot(slot))
}

/// `docs` with their continuous parameters, each holding at least `n`.
fn with_params(docs: Vec<CorpusDoc>, n: usize) -> Vec<(CorpusDoc, Vec<VarId>)> {
    docs.into_iter()
        .map(|d| {
            let p = params(&d.doc);
            assert!(p.len() >= n, "{}: fewer than {n} parameters", d.name);
            (d, p)
        })
        .collect()
}

/// Three documents of few nodes whose memo serves a part of a run seeded
/// otherwise: a plate, a sink and a mated pair.
fn small_documents() -> Vec<CorpusDoc> {
    vec![
        corpus::table::document(),
        corpus::heatsink::document(),
        corpus::pin_in_bore::document(),
    ]
}

/// Every slot of a `k`-slot run at `Many` seeded on the first `k`
/// parameters against the one-slot run at `One` seeded on that slot's
/// parameter, or the unseeded one for a slot the seeding leaves empty.
/// The count of nodes compared in the slots that carry a parameter.
fn slots_match<Many: Lane, One: Lane>(doc: &CorpusDoc, ps: &[VarId], k: usize) -> usize {
    let seeded: Vec<VarId> = ps.iter().copied().take(k).collect();
    let many: Evaluation<Many> = run(&doc.doc, Seeding::of(seeded.clone()).unwrap(), None);
    let unseeded: Evaluation<One> = run(&doc.doc, Seeding::default(), None);
    let mut compared = 0;
    for slot in 0..k {
        let one = seeded
            .get(slot)
            .map(|&p| run::<One>(&doc.doc, Seeding::one(p), None));
        let want = words(one.as_ref().unwrap_or(&unseeded), 0);
        let got = words(&many, slot);
        assert_eq!(want.len(), got.len(), "{}: node count", doc.name);
        for (w, g) in want.iter().zip(&got) {
            assert!(w.2 > 0, "{}: node {:?} fed nothing", doc.name, w.0);
            assert_eq!(
                w, g,
                "{}: slot {slot} of {k} differs from its one-slot run at node {:?}",
                doc.name, w.0
            );
        }
        if one.is_some() {
            compared += want.len();
        }
    }
    compared
}

/// **At eight slots, slots four to seven carry parameters too**: every
/// corpus document with more than four parameters, its first eight
/// seeded, each slot against its one-slot run. Red under a tangent that
/// drops or repeats a slot past the fourth.
#[test]
fn slot_i_of_an_eight_slot_build_is_its_one_slot_build_past_the_fourth_slot() {
    let docs: Vec<(CorpusDoc, Vec<VarId>)> = corpus::documents()
        .into_iter()
        .map(|d| {
            let p = params(&d.doc);
            (d, p)
        })
        .filter(|(_, p)| p.len() > 4)
        .collect();
    assert!(
        !docs.is_empty(),
        "no corpus document has five parameters: no slot past the fourth is seeded"
    );
    for (doc, ps) in &docs {
        let compared = slots_match::<F8, Dual64>(doc, ps, 8);
        assert!(compared > 0, "{}: nothing compared", doc.name);
    }
}

/// **Over the interval base**, four slots: each slot's enclosure and
/// decoration is its one-slot `Dual<Interval>` run's, node by node, on
/// the small documents and on a document with a spline wall. Red under a
/// formula that reads another slot (a `zip` reading slot 0). Not under a
/// tie hull or a decoration cap reaching one slot only: no slot past the
/// first meets an interval tie or a capped decision in these documents;
/// `geom_core`'s `dual::tests::slots` Interval rows hold those.
///
/// It runs on a thread of its own with a 64 MiB stack: a four-slot
/// interval build of any of these documents, each alone, overflows the
/// default test thread's stack at opt-level 0.
#[test]
fn slot_i_of_a_four_slot_interval_build_is_its_one_slot_interval_build() {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(|| {
            let mut docs = small_documents();
            docs.extend([
                corpus::measured_web::document(),
                corpus::loft_prism::document(),
            ]);
            for (doc, ps) in &with_params(docs, 2) {
                let compared = slots_match::<I4, DualInterval>(doc, ps, 4);
                assert!(compared > 0, "{}: nothing compared", doc.name);
            }
        })
        .expect("a thread with a large stack starts")
        .join()
        .unwrap_or_else(|payload| std::panic::resume_unwind(payload));
}

/// **A prior under any other seeding serves only what agrees in every
/// slot** (DL2): over three parameters, each seeding below read through
/// a prior taken under each other one is, slot for slot, what it reads
/// with no prior. The orders rotate, shorten and empty the list, so a
/// node's slots agree with the prior's in some and not in others. Red
/// under a key that feeds a part of the slots, at four slots and at
/// eight.
#[test]
fn a_prior_under_another_seeding_order_or_length_serves_only_like_slots() {
    fn through_every_prior<T: Lane>(doc: &CorpusDoc, ps: &[VarId], slots: usize) -> (usize, usize) {
        let (p, q, r) = (ps[0], ps[1], ps[2]);
        let seedings: Vec<Seeding> = [vec![p, q, r], vec![r, p, q], vec![q], vec![r, q], vec![]]
            .into_iter()
            .map(|s| Seeding::of(s).unwrap())
            .collect();
        let fresh: Vec<Evaluation<T>> = seedings
            .iter()
            .map(|s| run(&doc.doc, s.clone(), None))
            .collect();
        let (mut reused, mut nodes) = (0, 0);
        for (i, seeding) in seedings.iter().enumerate() {
            for (j, prior) in fresh.iter().enumerate() {
                if i == j {
                    continue;
                }
                let over: Evaluation<T> = run(&doc.doc, seeding.clone(), Some(prior));
                reused += over.reused;
                nodes += over.order.len();
                for slot in 0..slots {
                    assert_eq!(
                        words(&fresh[i], slot),
                        words(&over, slot),
                        "{}: seeding {i} through the prior of seeding {j}, slot {slot}",
                        doc.name
                    );
                }
            }
        }
        (reused, nodes)
    }
    let (mut reused, mut nodes) = (0, 0);
    for (doc, ps) in &with_params(small_documents(), 3) {
        for (r, n) in [
            through_every_prior::<Dual64x4>(doc, ps, 4),
            through_every_prior::<F8>(doc, ps, 8),
        ] {
            reused += r;
            nodes += n;
        }
    }
    assert!(
        0 < reused && reused < nodes,
        "the memo served {reused} of {nodes} nodes: a prior under another seeding must serve \
         some nodes and not all"
    );
}

/// **A seeding past the count refuses every node, at a count above
/// one**: five parameters at four slots name the fifth, in slot 4 of 4,
/// on every node, and the same five bind at eight. Red under a seeding
/// that drops what does not fit.
#[test]
fn five_parameters_refuse_at_four_slots_and_bind_at_eight() {
    let (doc, ps) = with_params(vec![corpus::cut_cylinder::document()], 5)
        .pop()
        .expect("one document");
    let five = Seeding::of(ps.iter().copied().take(5)).unwrap();
    let refused: Evaluation<Dual64x4> = run(&doc.doc, five.clone(), None);
    assert!(!refused.order.is_empty());
    for id in &refused.order {
        match crate::fixture::own_failure(&refused, *id) {
            Some(e) => match &e.kind {
                NodeErrorKind::Seed { source } => assert_eq!(
                    *source,
                    SeedError::SlotUnrepresentable {
                        var: doc.doc.spoken_var(ps[4]),
                        slot: 4,
                        slots: 4
                    }
                ),
                other => panic!("node {} refused for another reason: {other}", id.0),
            },
            None => panic!(
                "node {} did not refuse the seeding: {:?}",
                id.0,
                refused.stand(*id)
            ),
        }
    }
    let bound: Evaluation<F8> = run(&doc.doc, five, None);
    let unseeded: Evaluation<F8> = run(&doc.doc, Seeding::default(), None);
    for id in &bound.order {
        assert_eq!(
            matches!(bound.usable(*id), Err(NodeStanding::Failed { .. })),
            matches!(unseeded.usable(*id), Err(NodeStanding::Failed { .. })),
            "node {}: five parameters at eight slots refuse what the unseeded run builds",
            id.0
        );
    }
}

/// **A reader asks by parameter, at any count**: the seeding answers
/// the slot it put the parameter in, and [`NotCarried`] for a parameter
/// it did not seed, whatever the number holds there.
#[test]
fn a_seeding_reads_each_parameter_from_its_own_slot_and_no_other() {
    let ps = params(&corpus::cut_cylinder::document().doc);
    let (p, q, r) = (ps[0], ps[1], ps[2]);
    let seeding = Seeding::of([q, p]).unwrap();
    let x = Dual64x4::seeded(2.0, TangentSlot(0)).unwrap() * Dual64x4::still(3.0)
        + Dual64x4::seeded(5.0, TangentSlot(1)).unwrap() * Dual64x4::still(7.0);
    assert_eq!(seeding.tangent(&x, q), Ok(3.0));
    assert_eq!(seeding.tangent(&x, p), Ok(7.0));
    assert_eq!(seeding.tangent(&x, r), Err(NotCarried { var: r }));
    assert_eq!(
        Seeding::default().tangent(&x, p),
        Err(NotCarried { var: p })
    );
    // A one-slot number under a two-parameter seeding has no second slot.
    let one = Dual64::variable(2.0);
    assert_eq!(seeding.tangent(&one, q), Ok(1.0));
    assert_eq!(seeding.tangent(&one, p), Err(NotCarried { var: p }));
}

/// **A direction that moves in any one slot is not along an axis**
/// (`SolveScalar::zero_everywhere` at a dual): the mate chart's
/// `aligned` reads every slot, so a normal on an axis in value takes the
/// aligned branch only where no seeded parameter moves it. Red under a
/// read of the first slot alone. It pins PRESENT behaviour, which
/// `work/msolve/a-mate-charts-aligned-test-at-a-dual-reads-every-slot-and-selects-by-tangent.md` changes: a selection that
/// reads the tangent, against DL5.3.
#[test]
fn a_normal_moving_in_any_one_slot_is_not_aligned() {
    use editor_core::mate::turn::aligned;
    use geom_core::Vec3;
    let still = Vec3::new(
        Dual64x4::still(0.0),
        Dual64x4::still(1.0),
        Dual64x4::still(0.0),
    );
    assert_eq!(aligned(still), Some(1));
    for slot in (0..4).map(TangentSlot) {
        let moving = Vec3::new(
            Dual64x4::seeded(0.0, slot).unwrap(),
            Dual64x4::still(1.0),
            Dual64x4::still(0.0),
        );
        assert_eq!(aligned(moving), None, "moving in slot {}", slot.0);
    }
}
