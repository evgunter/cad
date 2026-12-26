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

/// **A direction on an axis in value is along it whichever slots move
/// it, and what is built across it carries every slot** (DL5.3): the mate
/// chart's `aligned` reads the value alone, and slot `i` of `across` is
/// the one-slot build's seeded there. *Breaks if* the selection reads a
/// tangent, or the aligned branch returns the constant axis, whose
/// tangent is zero.
#[test]
fn a_normal_moving_in_any_slot_is_aligned_and_carries_it() {
    use editor_core::mate::turn::{across, aligned};
    use geom_core::Vec3;
    for (at, sign) in [(2, 1.0), (2, -1.0), (0, 1.0), (0, -1.0)] {
        // Along axis 1, moving in `at` alone: the reference is axis 2,
        // which leans back by the normal's own lean.
        let normal = |moving: Dual64x4| {
            let mut c = [Dual64x4::still(0.0); 3];
            (c[1], c[at]) = (Dual64x4::still(sign), moving);
            Vec3::new(c[0], c[1], c[2])
        };
        for slot in (0..4).map(TangentSlot) {
            let n = normal(Dual64x4::seeded(0.0, slot).unwrap());
            assert_eq!(aligned(n), Some(1), "moving in slot {}", slot.0);
            let u = across(n);
            assert_eq!([u.x.value, u.y.value, u.z.value], [0.0, 0.0, 1.0]);
            for other in (0..4).map(TangentSlot) {
                let lean = if other == slot && at == 2 { -sign } else { 0.0 };
                assert_eq!(
                    [u.x, u.y, u.z].map(|c| c.slot(other).unwrap()),
                    [0.0, lean, 0.0],
                    "seeded in {}, read in {}",
                    slot.0,
                    other.0
                );
            }
        }
    }
}

/// **A document whose mated face stands on an axis at the nominal, and
/// is tilted off it by a parameter, builds at a dual as it builds
/// plain**: a block whose side is square at `tilt = 0` and leans with
/// it, rested by that side on a floor turned off the world's axes. Every
/// vertex of the placed copy has the plain build's bits, slot `i` of the
/// four-slot build is the one-slot build's seeded on parameter `i`, and
/// each derivative is the central difference of plain builds. *Breaks if*
/// the seeded build takes another construction than the plain one, or
/// takes the plain one's and drops how the face tilts.
#[test]
fn a_mated_face_a_parameter_tilts_off_its_axis_builds_as_the_plain_build_does() {
    use crate::fixture::{self, ang, insert, len, step};
    use editor_core::{
        BodyRead, Coord, Dimension, DocEdit, Formula, FreeValue, FreeVar, LoopProgram, Node,
        Operand, ProfileProgram, RoleSeg, TargetAxis, VarDecl, VarName,
    };
    let (tilt, width) = (VarName::from_static("tilt"), VarName::from_static("width"));
    let mut doc = ProfileDoc::empty_derived("a_face_tilted_off_its_axis", Tol::witness());
    for (name, v) in [(&tilt, 0.0), (&width, 2.0)] {
        let def = VarDecl::Free(FreeVar::continuous(Dimension::Length, v));
        let name = name.clone();
        doc = step(doc, DocEdit::DeclareVar { name, def }).0;
    }
    let read = |name: &VarName| Formula::named(name.clone(), Dimension::Length);
    let (doc, floor, _) = fixture::floor(
        doc,
        vec![
            (Coord::Spin(Some(TargetAxis::X)), ang(0.3)),
            (Coord::Spin(Some(TargetAxis::Y)), ang(-0.2)),
            (Coord::slide(TargetAxis::Z), len(0.5)),
        ],
    );
    let (doc, outline) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon_expr([
                    [len(0.0), len(0.0)],
                    [read(&width), len(0.0)],
                    [read(&width), len(1.0)],
                    [read(&tilt), len(1.0)],
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, block) = insert(
        doc,
        Node::Extrude {
            profile: outline.into(),
            distance: len(3.0),
            slide: editor_core::straight(),
        },
    );
    // The canonical loop starts at a vertex of its own choosing: the wall
    // over `x = 0` is the one whose two ends stand there.
    let plain = |doc: &ProfileDoc| run::<f64>(doc, Seeding::default(), None);
    let ev = plain(&doc);
    let ends = |k: usize| {
        [k, (k + 1) % 4].map(|v| {
            let name = fixture::cap_vertex(
                block,
                editor_core::CapEnd::End,
                fixture::vpiece(&doc, block, 0, v),
            );
            editor_core::vertex_position(&ev, block, &name).unwrap().x
        })
    };
    let k = (0..4).find(|&k| ends(k) == [0.0; 2]).expect("the wall");
    let wall = fixture::fname(
        block,
        RoleSeg::Lateral(fixture::piece(&doc, block, 0, k).into()),
    );
    let (doc, copy) = insert(
        doc,
        fixture::stood(BodyRead::plain(Operand::output(block, 0))),
    );
    let on = fixture::plane(Operand::select(Operand::output(block, 0), vec![wall]));
    let values = [
        (Coord::slide(TargetAxis::Y), len(0.7)),
        (Coord::slide(TargetAxis::Z), len(-0.4)),
        (Coord::SPIN, ang(0.3)),
    ];
    let (doc, _) = fixture::mated(doc, copy, fixture::opposed(on, floor), &values);
    let vertices = |doc: &ProfileDoc| {
        let ev = plain(doc);
        assert!(ev.usable(copy).is_ok(), "{:?}", ev.node_error(copy));
        editor_core::all_vertices(&ev, copy)
            .into_iter()
            .map(|v| {
                let p = editor_core::vertex_position(&ev, copy, &v).unwrap();
                (v, [p.x, p.y, p.z])
            })
            .collect::<Vec<_>>()
    };
    let nominal = vertices(&doc);
    assert_eq!(nominal.len(), 8);
    let ps = params(&doc);
    let many = run::<Dual64x4>(&doc, Seeding::of([ps[0], ps[1]]).unwrap(), None);
    // The tilt's slopes; the width moves no direction, and rides along as
    // a second slot.
    let h = 1e-5;
    let [ahead, behind] = [h, -h].map(|by| {
        let (var, value) = (tilt.clone().into(), FreeValue::Continuous(by));
        vertices(&step(doc.clone(), DocEdit::SetVarValue { var, value }).0)
    });
    for (slot, name) in [&tilt, &width].into_iter().enumerate() {
        let one = run::<Dual64>(&doc, Seeding::of([ps[slot]]).unwrap(), None);
        for (i, (v, at)) in nominal.iter().enumerate() {
            let one = editor_core::vertex_position(&one, copy, v).unwrap();
            let many = editor_core::vertex_position(&many, copy, v).unwrap();
            let (one, many) = ([one.x, one.y, one.z], [many.x, many.y, many.z]);
            assert_eq!((&ahead[i].0, &behind[i].0), (v, v));
            for c in 0..3 {
                let says = format!("{name:?} at {v:?}, coordinate {c}");
                assert_eq!(one[c].value.to_bits(), at[c].to_bits(), "{says}");
                assert_eq!(many[c].value.to_bits(), at[c].to_bits(), "{says}");
                assert_eq!(
                    many[c].slot(TangentSlot(slot)).unwrap().to_bits(),
                    one[c].deriv.to_bits(),
                    "{says}: slot {slot} is the one-slot build's"
                );
                if slot != 0 {
                    continue;
                }
                let slope = (ahead[i].1[c] - behind[i].1[c]) / (2.0 * h);
                assert!(
                    (one[c].deriv - slope).abs() < 1e-8,
                    "{says}: the tangent {} is not the slope {slope}",
                    one[c].deriv
                );
            }
        }
    }
}
