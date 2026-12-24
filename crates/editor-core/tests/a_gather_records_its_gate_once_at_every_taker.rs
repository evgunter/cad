//! **A `⊔`'s gate is asked once per value, and each taker holds its
//! record whole, at every lane** (`topo::Replay`'s one gate run).
//!
//! The document: two blocks as one body, copied twice into the world,
//! once turned about `z` by a driven angle (`theta`) a few centimetres
//! off the axis and once at rest, gathered (`⊔`), and the gather taken by
//! unions of it alone. At `f64` the gather's own door finishes its graft
//! and holds the finish's record, and each taker relogs it. At the box
//! scalars the gather is a leaf; its gate runs once, for the first reader
//! that asks, and each taker relogs that run's record, while a read of
//! the gather's census verdict logs nothing. Before, the census verdict
//! read ran the gate again in its asker's frame, so a box leaf's taker
//! held the census twice where the witness held it once, and a drive
//! refused every leaf as parted at the taker.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len, square};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, TargetAxis, UnitSym, VarName,
};
use geom_core::{Interval, Sym, Tol};

/// A block: a square of half-side 5 mm about `(cx, 0)`, extruded 1 cm.
fn block(r: &mut Recorder, cx: f64) -> RecipeNodeId {
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon(square(cx, 0.0, 0.005)).expect("finite corners")],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(0.01),
        slide: editor_core::straight(),
    })
}

/// Two blocks united, holding no contact record.
fn united(r: &mut Recorder) -> RecipeNodeId {
    let a = block(r, 0.0);
    let b = block(r, 0.004);
    let b = r.against(a, b, &editor_core::Frame::IDENTITY);
    r.insert(Node::Union {
        members: Bodies::spelled(vec![a.into(), b.into()]),
    })
}

/// Two blocks assembled and a corner of the first cut away, the second
/// diagonally past the first and slid along it: they touch along part of
/// an edge of each, which the body records. A `⊔` of copies of it confirms each copy's
/// records at its gate, so that gate's record holds census verdicts
/// however far apart the copies stand; copies of a body holding no record
/// leave it none. The cut is there because its body is finished, and holds
/// the records, at every lane; a `⊔`'s own leaf holds them at `f64` alone
/// (`work/boxfinish/a-box-lanes-join-hands-on-none-of-the-records-its-census-wrote.md`).
fn touching(r: &mut Recorder) -> RecipeNodeId {
    let a = block(r, 0.0);
    let b = block(r, 0.0);
    let b = r.against(a, b, &editor_core::Frame::translation([0.01, 0.002, 0.01]));
    let touching = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![a.into(), b.into()]),
    });
    let corner = block(r, 0.0);
    let corner = r.against(
        a,
        corner,
        &editor_core::Frame::translation([-0.008, -0.008, 0.002]),
    );
    r.insert(Node::Subtract {
        from: touching.into(),
        tool: Bodies::spelled(vec![corner.into()]),
    })
}

/// The gathered copies of `member`, `theta` uniform over `±half` about 0, and
/// `takers` unions each of the gather alone. Returns the document, the
/// gather and the takers.
fn gathered(
    member: fn(&mut Recorder) -> RecipeNodeId,
    half: f64,
    takers: usize,
) -> (ProfileDoc, RecipeNodeId, Vec<RecipeNodeId>) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("theta"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Angle,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Angle),
            distribution: Some(editor_core::Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let member = member(&mut r);
    r.in_world_by(
        member,
        fixture::turned_to(
            [0.03, 0.0, 0.0],
            &[(
                TargetAxis::Z,
                Formula::named(VarName::from_static("theta"), Dimension::Angle),
            )],
        ),
    );
    r.in_world_by(member, fixture::turned_to([-0.03, 0.0, 0.0], &[]));
    r.assemble_world_copies();
    let gather = r
        .doc
        .product()
        .and_then(|var| r.doc.operation_of(var))
        .expect("the product is a gather");
    let takers = (0..takers)
        .map(|_| {
            r.insert(Node::Union {
                members: Bodies::spelled(vec![gather.into()]),
            })
        })
        .collect();
    (r.doc, gather, takers)
}

/// The record `node` holds in `ev`: its verdicts, in order.
fn record<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> Vec<String> {
    if let Some(e) = ev.node_error(node) {
        panic!("{node:?} builds: {:?}", e.kind);
    }
    ev.stand(node)
        .ok()
        .map(|r| r.verdicts())
        .map(|log| log.iter().map(|v| format!("{v:?}")).collect())
        .expect("the node holds a record")
}

/// Whether a logged verdict is a census pass's. The containment
/// backstop's two readings are no pass's.
fn census_question(verdict: &str) -> bool {
    [
        "topo::CensusRead::",
        "topo::CensusSpeedRead::",
        "topo::LineWedgeRead::",
        "topo::PointTouchRead::",
    ]
    .iter()
    .any(|family| verdict.contains(family))
        && !verdict.contains("::Backstop")
}

/// **The row's document, range-driven, certifies its leaves**: one leaf
/// over `±0.01` rad; over `±0.1` two in the shipped drive, whose read
/// door is open, and four with it shut; over `±0.3` eight either way.
/// Each holds the witness's record at the taker, none refused. Before,
/// every leaf was refused as parted at the taker, which held the gather's
/// census twice. Red with the read door shut in the shipped drive (four
/// leaves at `±0.1`), and with a span's length read between its two placed
/// ends and not off its own line (`topo`'s `Span::extent`: a box makes that
/// length possibly zero, so two edges at an angle read undecided, and with
/// the door shut it takes eight leaves at `±0.1` and sixteen at `±0.3`).
#[test]
fn the_gather_under_a_union_driven_certifies_its_leaves() {
    let tol = Tol::witness();
    for (door, half, leaves) in [
        (true, 0.01, 1),
        (true, 0.1, 2),
        (true, 0.3, 8),
        (false, 0.01, 1),
        (false, 0.1, 4),
        (false, 0.3, 8),
    ] {
        let (doc, _, _) = gathered(united, half, 1);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let mut config = DriveConfig {
            max_leaves: 16,
            ..DriveConfig::default()
        };
        // The open door is the shipped one, read and not set.
        if !door {
            config.symbolic.rules.read_door = false;
        }
        let verdict = drive(&doc, &analyzed, &config, &editor_core::Stop::default(), tol)
            .expect("the witness builds");
        let receipt = verdict.receipt();
        assert_eq!(
            (receipt.certified, receipt.refused),
            (leaves, 0),
            "door {door}, ±{half} rad: every leaf certifies, in {leaves}: {}",
            verdict.serialize()
        );
    }
}

/// **Two takers of one gather each hold the witness's record, at every
/// lane**: the gate's record, relogged whole at each, its census once.
/// Before, the first taker at a box lane held the census twice (its own
/// gate run and the census verdict read's) and the second once.
///
/// What the census verdict read asks of its own (the graft's
/// session-box ask, [`editor_core`]'s `Framed::graft_into`) is still
/// logged by whichever taker reads it first, at every lane: borders'
/// `a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first`.
/// So the takers are held to the witness's taker by taker.
#[test]
fn two_takers_of_one_gather_hold_the_witness_record_at_every_lane() {
    let tol = Tol::witness();
    let (doc, _, takers) = gathered(touching, 0.01, 2);
    let nominal = EvalOptions::default();
    let census = |log: &[String]| log.iter().filter(|v| census_question(v)).count();
    let witness: Evaluation<f64> = evaluate(&doc, None, &CancelToken::new(), &nominal, tol);
    let expected: Vec<_> = takers.iter().map(|&t| record(&witness, t)).collect();
    assert!(
        census(&expected[0]) > 0 && census(&expected[0]) == census(&expected[1]),
        "f64: each taker holds the gather's census once: {} and {}",
        census(&expected[0]),
        census(&expected[1])
    );
    let interval: Evaluation<Interval> = evaluate(&doc, None, &CancelToken::new(), &nominal, tol);
    let budget = DriveConfig::default().symbolic.budget();
    let (symbolic, _) = geom_core::sym::with_session(budget, || {
        let ev: Evaluation<Sym<Interval>> =
            evaluate(&doc, None, &CancelToken::new(), &nominal, tol);
        takers.iter().map(|&t| record(&ev, t)).collect::<Vec<_>>()
    });
    for (k, &taker) in takers.iter().enumerate() {
        assert_eq!(
            record(&interval, taker),
            expected[k],
            "Interval: taker {k} holds the witness's record"
        );
        assert_eq!(
            symbolic[k], expected[k],
            "Sym<Interval>: taker {k} holds the witness's record"
        );
    }
}

/// **A read of a gather's census verdict asks its gate nothing of its
/// own**, at every lane: it logs at the box scalars what it logs at
/// `f64`, none of the gate's decisions, and there the gate runs once for
/// the read and the taker after it together, the taker relogging that
/// run's record whole (borders'
/// `a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first`,
/// for a `⊔`'s gate; the read's own session-box ask is still its first
/// reader's).
///
/// The gate runs are counted on this thread (`topo::gates_on_this_thread`,
/// a per-thread instrument). That is every run here: the evaluation is
/// sequential (`EvalOptions::default`), and the read and the take run on
/// this thread, so a run either of them caused is counted. In a build
/// without debug assertions the counter is absent, and the row says so
/// from inside.
#[test]
fn a_census_verdict_read_of_a_gather_logs_nothing_and_its_gate_runs_once() {
    let tol = Tol::witness();
    let (doc, gather, _) = gathered(touching, 0.01, 0);
    let nominal = EvalOptions::default();
    macro_rules! read_then_take {
        ($t:ty) => {{
            let ev: Evaluation<$t> = evaluate(&doc, None, &CancelToken::new(), &nominal, tol);
            #[cfg(debug_assertions)]
            let before = topo::gates_on_this_thread();
            let read = geom_core::k_stats::Bracket::open();
            editor_core::product_recorded(&doc, &ev, tol).expect("the product gathers");
            let read: Vec<String> = read
                .finish()
                .verdicts
                .iter()
                .map(|v| format!("{v:?}"))
                .collect();
            let take = geom_core::k_stats::Bracket::open();
            ev.value(gather)
                .and_then(|v| v.payload.one_body().flatten())
                .expect("the gather holds one body")
                .holding()
                .finished(tol)
                .expect("the gather is taken finished");
            let taken: Vec<String> = take
                .finish()
                .verdicts
                .iter()
                .map(|v| format!("{v:?}"))
                .collect();
            #[cfg(debug_assertions)]
            let gates = Some(topo::gates_on_this_thread() - before);
            #[cfg(not(debug_assertions))]
            let gates: Option<u64> = None;
            (read, taken, gates)
        }};
    }
    // The gate runs counted, where the counter is built.
    let runs = |lane: &str, gates: Option<u64>, expected: u64| match gates {
        Some(n) => assert_eq!(
            n, expected,
            "{lane}: the gate runs between the read and the take"
        ),
        None => test_utils::vacuity::stood_down(
            lane,
            "the gate-run count (`topo::gates_on_this_thread` is built with debug assertions)",
        ),
    };
    let (read, witness, none) = read_then_take!(f64);
    runs("f64", none, 0);
    assert!(
        !read.iter().any(|v| census_question(v)),
        "f64: the census verdict read asks no census question: {read:?}"
    );
    assert!(
        witness.iter().any(|v| census_question(v)),
        "f64: the taker relogs the door's finish record, its census among it: {witness:?}"
    );
    let (at_interval, taken, gates) = read_then_take!(Interval);
    runs("Interval", gates, 1);
    assert_eq!(
        (&at_interval, &taken),
        (&read, &witness),
        "Interval: the read logs what f64's does, and one gate run serves the read and the \
         taker, its record relogged whole"
    );
    let budget = DriveConfig::default().symbolic.budget();
    let (symbolic, _) = geom_core::sym::with_session(budget, || read_then_take!(Sym<Interval>));
    runs("Sym<Interval>", symbolic.2, 1);
    assert_eq!(
        (&symbolic.0, &symbolic.1),
        (&read, &witness),
        "Sym<Interval>: the read logs what f64's does, and one gate run serves the read and \
         the taker, its record relogged whole"
    );
}
