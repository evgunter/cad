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
        loops: vec![
            LoopProgram::polygon(square(cx, 0.0, 0.005))
                .expect("finite corners")
                .into(),
        ],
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
    let b = r.against(a, b, &geom_core::RigidMotion::identity());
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
    let b = r.against(a, b, &editor_core::test_support::shift([0.01, 0.002, 0.01]));
    let touching = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![a.into(), b.into()]),
    });
    let corner = block(r, 0.0);
    let corner = r.against(
        a,
        corner,
        &editor_core::test_support::shift([-0.008, -0.008, 0.002]),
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
    gathered_at(member, 0.0, half, takers)
}

/// [`gathered`] with `theta` at `at`, the document's member there.
fn gathered_at(
    member: fn(&mut Recorder) -> RecipeNodeId,
    at: f64,
    half: f64,
    takers: usize,
) -> (ProfileDoc, RecipeNodeId, Vec<RecipeNodeId>) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("theta"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Angle,
            value: at,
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

/// The record `node` holds in `ev`: its verdicts, in order, then the names
/// of the candidates its searches name, each at its place among
/// them. What certifies a leaf.
fn record<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> Vec<String> {
    if let Some(e) = ev.node_error(node) {
        panic!("{node:?} builds: {:?}", e.kind);
    }
    let held = ev.stand(node).expect("the node holds a record");
    let names = held.marks().iter().filter(|m| m.candidate().is_some());
    let verdicts = held.verdicts().iter().map(|v| format!("{v:?}"));
    verdicts.chain(names.map(|m| format!("{m:?}"))).collect()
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
/// over `±0.01` rad; over `±0.1` one in the shipped drive, whose read
/// door is open, and two with it shut, where half the box shows two edges
/// that meet at a corner not parallel; over `±0.3` one with it open
/// (four without its third method, the early form's enclosure) and
/// eight shut. Each holds the witness's record at the taker, none refused,
/// and so do nine members built across the range at `f64`.
/// Before, every leaf was refused as parted at the taker, which held the
/// gather's census twice. Red with the read door shut in the shipped drive;
/// where a moving value's ends are its own number's (two leaves at `±0.1`
/// and eight at `±0.3`); and with a span's length read between its
/// two placed ends and not off its own line (`topo`'s `Span::extent`: a box
/// makes that length possibly zero, so two edges at an angle read
/// undecided, and with the door shut it takes four leaves at `±0.1` and
/// sixteen at `±0.3`).
#[test]
fn the_gather_under_a_union_driven_certifies_its_leaves() {
    let tol = Tol::witness();
    for (door, half, leaves) in [
        (true, 0.01, 1),
        (true, 0.1, 1),
        (true, 0.3, 1),
        (false, 0.01, 1),
        (false, 0.1, 2),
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
    let half = 0.3;
    let member = |at: f64| {
        let (doc, _, takers) = gathered_at(united, at, half, 1);
        let ev: Evaluation<f64> = evaluate(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        );
        record(&ev, takers[0])
    };
    let witness = member(0.0);
    for k in 0..=8 {
        let at = half * (f64::from(k) / 4.0 - 1.0);
        assert_eq!(member(at), witness, "the member at {at} rad");
    }
}

/// How many times the gate's census asked its boxes for the faces near an
/// edge, in `marks`: once an edge, whatever its pairs read. The two copies
/// stand apart, so every pair the boxes hand on is read clear and leaves
/// nothing (`geom_core::k_stats::read_candidate`): the searches' own marks
/// are what shows that a census ran. The flush pass's are another door's, which
/// its first reader runs.
fn census_queries(marks: &[geom_core::k_stats::Mark]) -> usize {
    marks
        .iter()
        .filter(|m| {
            m.item == geom_core::k_stats::MarkItem::Searched && m.site.name == "census_edge_face"
        })
        .count()
}

/// **Two takers of one gather each hold the witness's record, at every
/// lane**: the gate's record, relogged whole at each, its census once.
/// Before, the first taker at a box lane held the census twice (its own
/// gate run and the census verdict read's) and the second once.
///
/// What the census verdict read asks of its own (the graft's session-box
/// ask, [`editor_core`]'s `Framed::graft_into`) every taker logs too, so
/// the two takers hold one log.
#[test]
fn two_takers_of_one_gather_hold_the_witness_record_at_every_lane() {
    let tol = Tol::witness();
    let (doc, _, takers) = gathered(touching, 0.01, 2);
    let nominal = EvalOptions::default();
    let witness: Evaluation<f64> = evaluate(&doc, None, &CancelToken::new(), &nominal, tol);
    macro_rules! held {
        ($ev:expr) => {
            takers
                .iter()
                .map(|&t| {
                    let marks = $ev.stand(t).expect("the taker builds").marks();
                    (record($ev, t), census_queries(marks))
                })
                .collect::<Vec<_>>()
        };
    }
    let expected = held!(&witness);
    assert!(
        expected[0].1 > 0,
        "f64: the first taker holds the gather's census"
    );
    assert_eq!(
        expected[0], expected[1],
        "f64: the second taker holds what the first does"
    );
    let interval: Evaluation<Interval> = evaluate(&doc, None, &CancelToken::new(), &nominal, tol);
    let budget = DriveConfig::default().symbolic.budget();
    let (symbolic, _) = geom_core::sym::with_session(budget, || {
        let ev: Evaluation<Sym<Interval>> =
            evaluate(&doc, None, &CancelToken::new(), &nominal, tol);
        held!(&ev)
    });
    let interval = held!(&interval);
    for k in 0..takers.len() {
        assert_eq!(
            interval[k], expected[k],
            "Interval: taker {k} holds the witness's record"
        );
        assert_eq!(
            symbolic[k], expected[k],
            "Sym<Interval>: taker {k} holds the witness's record"
        );
    }
}

/// **Four takers of one gather hold one log, one after another and side by
/// side**, at both plain scalars: each logs what counting the gather asked,
/// whichever of them asked first.
///
/// Red where the counting is logged by its first asker alone: one after
/// another the first of the four then holds one verdict more than the rest,
/// and side by side as many of them do as asked before one had answered.
#[test]
fn four_takers_of_one_gather_hold_one_log_whoever_asks_first() {
    fn alike<T: editor_core::eval::OwnRecord>(lane: &str) {
        let (doc, _, takers) = gathered(touching, 0.01, 4);
        let run = |parallel| {
            let opts = EvalOptions {
                parallel,
                ..EvalOptions::default()
            };
            let ev: Evaluation<T> =
                evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
            takers.iter().map(|&t| record(&ev, t)).collect::<Vec<_>>()
        };
        let serial = run(false);
        for (how, takers) in [("one after another", &serial), ("side by side", &run(true))] {
            for (k, log) in takers.iter().enumerate() {
                assert_eq!(log, &serial[0], "{lane}, {how}: taker {k}");
            }
        }
    }
    alike::<f64>("f64");
    alike::<Interval>("Interval");
}

/// **A read of a gather's census verdict asks its gate nothing of its
/// own**, at every lane: it logs at the box scalars what it logs at
/// `f64`, none of the gate's decisions, and there the gate runs once for
/// the read and the taker after it together, the taker relogging that
/// run's record whole (borders'
/// `a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first`,
/// for a `⊔`'s gate; what the read asks of its own every reader logs).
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
            let read = read.finish();
            let read = (
                read.verdicts
                    .iter()
                    .map(|v| format!("{v:?}"))
                    .collect::<Vec<_>>(),
                census_queries(&read.marks),
            );
            let take = geom_core::k_stats::Bracket::open();
            ev.value(gather)
                .and_then(|v| v.payload.one_body().flatten())
                .expect("the gather holds one body")
                .holding()
                .finished(tol)
                .expect("the gather is taken finished");
            let taken = take.finish();
            let taken = (
                taken
                    .verdicts
                    .iter()
                    .map(|v| format!("{v:?}"))
                    .collect::<Vec<_>>(),
                census_queries(&taken.marks),
            );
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
        read.1 == 0 && !read.0.iter().any(|v| census_question(v)),
        "f64: the census verdict read asks no census question: {read:?}"
    );
    assert!(
        witness.1 > 0 && witness.0.iter().any(|v| census_question(v)),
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

/// **A leaf is not parted by the pairs its wider boxes let through.** Over
/// a leaf 0.1 rad wide at `-0.35` the census is handed pairs of edges and
/// faces the witness's boxes pass by. It decides each apart, which leaves
/// nothing on the record (`geom_core::k_stats::read_candidate`), so the
/// leaf holds the witness's record, the read door open or shut. Over 0.1
/// rad with the door shut, some pairs of edges are undecided over the leaf
/// and apart at the witness: each stays on the record with its escalation
/// and its name, and the drive splits the leaf. Red with a pair read apart
/// kept (more verdicts than the witness's), and with an undecided one
/// dropped.
#[test]
fn a_wide_leaf_keeps_the_witness_record_past_the_pairs_its_boxes_let_through() {
    use editor_core::analysis::{BoxAxis, ParamBox};
    let tol = Tol::witness();
    let (doc, _, takers) = gathered(united, 0.4, 1);
    let theta = doc.var_named("theta").expect("theta");
    let witness: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let dials = editor_core::drive::SymbolicDials::default();
    let mut shut = dials.rules;
    shut.read_door = false;
    for (door, rules, (lo, hi), decided) in [
        ("open", dials.rules, (-0.38, -0.32), true),
        ("shut", shut, (-0.38, -0.32), true),
        ("shut", shut, (-0.40, -0.30), false),
    ] {
        let axes = std::collections::BTreeMap::from([(theta, BoxAxis::Varying { lo, hi })]);
        let opts = EvalOptions {
            param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))),
            ..EvalOptions::default()
        };
        let ev: Evaluation<Sym<Interval>> =
            geom_core::sym::with_session_retry(dials.budget(), rules, dials.retry, || {
                evaluate(&doc, None, &CancelToken::new(), &opts, tol)
            })
            .0;
        let stand = ev.stand(takers[0]).expect("the taker builds");
        let escalations = stand.escalations().len();
        let undecided = stand
            .marks()
            .iter()
            .filter_map(geom_core::k_stats::Mark::candidate)
            .filter(|(read, _)| *read == geom_core::k_stats::CandidateRead::Undecided)
            .count();
        if decided {
            assert_eq!(escalations, 0, "door {door}: the leaf decides everything");
            assert_eq!(
                record(&ev, takers[0]),
                record(&witness, takers[0]),
                "door {door}: the leaf holds the witness's record"
            );
        } else {
            assert!(
                escalations > 0 && undecided > 0,
                "door shut: an undecided pair stays: {escalations} escalations, {undecided} named"
            );
        }
    }
}

/// An outline, its thickness and its place.
type Part = (Vec<(f64, f64)>, f64, [f64; 3]);

/// `parts`, each an outline extruded by its thickness and stood at its
/// place, and the last of them slid along `axis` by the variable `slide`
/// (`at`, uniform over `at + span`), gathered and taken by a union.
fn slid(parts: &[Part], axis: TargetAxis, at: f64, span: (f64, f64)) -> (ProfileDoc, RecipeNodeId) {
    let mut parts = parts.to_vec();
    let last = parts.len() - 1;
    // The slide alone places the last part along its axis.
    parts[last].2[along(axis)] = 0.0;
    moved(&parts, last, axis, at, span)
}

/// The place's coordinate along `axis`.
fn along(axis: TargetAxis) -> usize {
    match axis {
        TargetAxis::X => 0,
        TargetAxis::Y => 1,
        TargetAxis::Z => 2,
    }
}

/// `parts` as [`slid`] takes them, each from the `first` on carried along
/// `axis` by the variable `slide`, from its place.
fn moved(
    parts: &[Part],
    first: usize,
    axis: TargetAxis,
    at: f64,
    (lo, hi): (f64, f64),
) -> (ProfileDoc, RecipeNodeId) {
    use editor_core::Coord;
    let mut r = Recorder::new();
    let name = || VarName::from_static("slide");
    r.push(DocEdit::DeclareVar {
        name: name(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: at,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(editor_core::Distribution::Uniform { lo, hi }),
        }),
    });
    for (k, (outline, thick, place)) in parts.iter().enumerate() {
        let p = r.insert(Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon(outline.clone())
                    .expect("finite corners")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }));
        let solid = r.insert(Node::Extrude {
            profile: p.into(),
            distance: len(*thick),
            slide: editor_core::straight(),
        });
        let mut placed = fixture::turned_to(*place, &[]);
        if k >= first {
            for (c, by) in &mut placed {
                if *c == Coord::slide(axis) {
                    let slide = Formula::named(name(), Dimension::Length);
                    let off = place[along(axis)];
                    *by = if off == 0.0 {
                        slide
                    } else {
                        Formula::add(slide, len(off)).expect("two lengths")
                    };
                }
            }
        }
        r.in_world_by(solid, placed);
    }
    r.assemble_world_copies();
    let gather = r
        .doc
        .product()
        .and_then(|var| r.doc.operation_of(var))
        .expect("the product is a gather");
    let taker = r.insert(Node::Union {
        members: Bodies::spelled(vec![gather.into()]),
    });
    (r.doc, taker)
}

/// An angle, legs 3 cm long and 1 cm wide, 1 cm thick.
fn angle() -> Vec<(f64, f64)> {
    vec![
        (0.0, 0.0),
        (0.03, 0.0),
        (0.03, 0.01),
        (0.01, 0.01),
        (0.01, 0.03),
        (0.0, 0.03),
    ]
}

/// How the leaf over `slide`'s offsets `[lo, hi]` from its witness reads at
/// `taker` beside the drive's witness: the comparison, and whether the two
/// hold one record, which is what certifies a leaf.
fn leaf_beside_witness(
    doc: &ProfileDoc,
    taker: RecipeNodeId,
    (lo, hi): (f64, f64),
) -> (editor_core::resolve::Comparison, bool) {
    use editor_core::analysis::{BoxAxis, ParamBox};
    let tol = Tol::witness();
    let slide = doc.var_named("slide").expect("slide");
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let stop = editor_core::Stop::default();
    let nominal = editor_core::drive::witness_options(&analyzed, &stop);
    let witness: Evaluation<f64> = evaluate(doc, None, &CancelToken::new(), &nominal, tol);
    let axes = std::collections::BTreeMap::from([(slide, BoxAxis::Varying { lo, hi })]);
    let opts = EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    let dials = editor_core::drive::SymbolicDials::default();
    let leaf: Evaluation<Sym<Interval>> =
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
            evaluate(doc, None, &CancelToken::new(), &opts, tol)
        })
        .0;
    let stand = leaf.stand(taker).expect("the taker builds over the leaf");
    assert_eq!(stand.escalations().len(), 0, "the leaf decides everything");
    let read = editor_core::resolve::compare_at(&witness, &leaf, taker)
        .records
        .expect("both runs hold a record");
    (read, record(&witness, taker) == record(&leaf, taker))
}

/// **A leaf on which a pair no longer stands names the turn** (ERROR-DESIGN
/// E6). A block rests on another and is slid along x until it is off it, over
/// nothing. At the witness the two faces that rest stand; over the leaf the
/// two are decided apart. Both bodies are valid, so the leaf took a decision
/// the other way, and the comparison says which. No leaf of the drive over
/// the whole slide is parted, which E6 calls a kernel defect.
///
/// Red where a pair decided clear leaves nothing and one that stands has no
/// name to miss.
#[test]
fn a_block_slid_off_what_it_rests_on_turns_a_reading_and_is_not_parted() {
    use editor_core::drive::{RefusalReason, Turn};
    use editor_core::resolve::FirstTurn;
    use geom_core::k_stats::CandidateRead::{Clear, Stands};
    let parts = [
        (square(0.0, 0.0, 0.015), 0.01, [0.0; 3]),
        (square(0.0, 0.0, 0.004), 0.006, [0.0, 0.002, 0.01]),
    ];
    let (doc, taker) = slid(&parts, TargetAxis::X, 0.005, (0.0, 0.03));
    let (read, _) = leaf_beside_witness(&doc, taker, (0.02, 0.024));
    let turns: Vec<_> = [read.branch, read.checks]
        .into_iter()
        .filter_map(|part| match part {
            FirstTurn::Stood(t) => Some((t.site.name, t.from, t.to)),
            _ => None,
        })
        .collect();
    assert_eq!(
        turns,
        [("census_planar_face_pairs", Stands, Clear)],
        "{read:?}"
    );

    let verdict = driven(&doc);
    let mut pairs = 0;
    for leaf in verdict.refused() {
        match &leaf.reason {
            RefusalReason::Parted { .. } => panic!("a parted leaf: {}", verdict.serialize()),
            RefusalReason::FlipCrossing { flipped } => {
                pairs += flipped
                    .turns()
                    .filter(|t| matches!(t, Turn::Pair { .. }))
                    .count();
            }
            _ => {}
        }
    }
    assert!(pairs > 0, "a leaf names its pair: {}", verdict.serialize());
}

/// The verdict of a drive of `doc` over its box, in at most 16 leaves.
fn driven(doc: &ProfileDoc) -> editor_core::drive::ParamBoxVerdict {
    let config = DriveConfig {
        max_leaves: 16,
        ..DriveConfig::default()
    };
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    let stop = editor_core::Stop::default();
    drive(doc, &analyzed, &config, &stop, Tol::witness()).expect("it builds")
}

/// **A pin slid out of a notch turns nothing.** It hangs in the notch of one
/// of two angles, touching nothing, and is slid along x towards the other's.
/// At the witness its corners are in the box of the first angle and over the
/// leaf they are not. The two are apart either way, by the census's probe of
/// the corners or by its gate on the boxes, and the two runs hold one record.
/// The whole slide, which ends short of the other angle, certifies.
///
/// Red where the gate's answer names the pair of solids.
#[test]
fn a_pin_slid_out_of_a_notch_turns_nothing() {
    let parts = [
        (angle(), 0.01, [0.0; 3]),
        (angle(), 0.01, [0.04, 0.0, 0.0]),
        (square(0.0, 0.0, 0.004), 0.006, [0.02, 0.02, 0.002]),
    ];
    let (doc, taker) = slid(&parts, TargetAxis::X, 0.02, (0.0, 0.0125));
    let (read, one) = leaf_beside_witness(&doc, taker, OUT_OF_THE_NOTCH);
    assert!(one, "{read:?}");

    let verdict = driven(&doc);
    let receipt = verdict.receipt();
    assert_eq!(receipt.refused, 0, "{}", verdict.serialize());
}

/// The pin's slides, offset from the witness, that part it from the first
/// angle's reach and leave it short of the second's.
const OUT_OF_THE_NOTCH: (f64, f64) = (0.0085, 0.011);

/// **A slab whose end slides out over nothing turns nothing.** It rests
/// across one leg of an angle, an end past the leg on either side, and is
/// slid along itself: the touch never changes, and no other reading does.
/// Its far end hangs over the notch, inside the reach of the angle's top at
/// the witness and past it further on, so the boxes hand the census that
/// end's corners and edges against the top over some of the slide only. The
/// two faces that rest answer for those pairs, so they are no candidates of
/// the two searches.
///
/// The other leg comes to a point, the slab's far end is cut aslant, and it
/// stands out past the angle to the side, so that no corner of either solid
/// passes a wall's plane or a reach of the other on the way: there a reading
/// of the solids' own turns, and rightly. The whole slide certifies in one
/// leaf, on both sides of the reach. Where the slab's end stands level with
/// the angle's point, a containment ray's gap to the line of some edge is in
/// band; that edge is shown off the ray by where along it the ray passes, so
/// its gap is not asked. Members about that slide are built here one by one.
///
/// Red with such a pair named as one that stands: the leaves past the reach
/// are refused as a turn, though nothing touches there in either run. Red
/// too where a ray asks an edge its gap before where along it the ray
/// passes (`topo::SolidPointRead::Edge`): a leaf about the level slide is
/// then left open.
#[test]
fn a_slab_sliding_across_an_angles_leg_certifies_past_the_angles_reach() {
    let pointed = vec![
        (0.0, 0.0),
        (0.03, 0.0),
        (0.03, 0.01),
        (0.01, 0.01),
        (0.005, 0.03),
    ];
    let slab = vec![(0.0, 0.0), (0.012, 0.0), (0.012, 0.0196), (0.0, 0.034)];
    let parts = [(pointed, 0.01, [0.0; 3]), (slab, 0.01, [0.022, 0.0, 0.01])];
    let (from, width) = (-0.0095, 0.0085);
    let (doc, _) = slid(&parts, TargetAxis::Y, from, (0.0, width));
    let config = DriveConfig {
        max_leaves: 16,
        ..DriveConfig::default()
    };
    // The slide that brings the slab's far corner (y 34 mm) level with the
    // angle's point (y 30 mm).
    let level = 0.03 - (0.034 + from);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let stop = editor_core::Stop::default();
    let tol = Tol::witness();
    let verdict = drive(&doc, &analyzed, &config, &stop, tol).expect("it builds");
    let said = verdict.serialize();
    let receipt = verdict.receipt();
    assert_eq!((receipt.certified, receipt.refused), (1, 0), "{said}");

    // Members about the level slide: in the zero band, in the band's gap
    // and past it.
    let band = geom_core::Band::linear(tol).expect("a band");
    let (zero, past) = (band.zero(), 1.2 * band.escalate());
    let near = [0.5 * zero, zero, 3.0 * zero, past];
    let about = near.into_iter().flat_map(|k| [level - k, level + k]);
    for at in about.chain([level, 0.0, 0.5 * width, width]) {
        let (member, _) = slid(&parts, TargetAxis::Y, from + at, (0.0, width));
        let ev = crate::blocks::run(&member);
        // The key is of what was decided, which a refusal need not change.
        assert!(
            ev.stands().all(|(id, _)| ev.node_error(id).is_none()),
            "the member at slide offset {at} refuses"
        );
        assert_eq!(
            editor_core::drive::certifying_vector(&member, &ev)
                .expect("the evaluation is of the document")
                .key(),
            verdict.witness_vector().key(),
            "the member at slide offset {at} builds another part"
        );
    }
}

/// **Two blocks resting on each other certify over the slide that carries
/// both**: nothing between them changes. Over a wide leaf the boxes hand the
/// census corners of the one against faces of the other that they do not at
/// the witness, and the pair of faces that rest answers for them.
///
/// Red with such a pair named: the leaf is refused as a turn
/// (`census_vertex_face`, `Clear->Stands`).
#[test]
fn two_blocks_carried_together_certify_whole() {
    let block = |at| {
        let outline = vec![(0.0, 0.0), (0.01, 0.0), (0.01, 0.015), (0.0, 0.015)];
        (outline, 0.01, at)
    };
    let parts = [block([0.0; 3]), block([0.0025, 0.0025, 0.01])];
    let (doc, _) = moved(&parts, 0, TargetAxis::Y, 0.0, (-0.004, 0.004));
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let (config, stop) = (DriveConfig::default(), editor_core::Stop::default());
    let verdict = drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("it builds");
    assert_eq!(verdict.receipt().refused, 0, "{}", verdict.serialize());
}

/// **A pair another record answers is no turn where only the boxes stop
/// handing it on.** Two `f64` runs of a slab laid across a tee's bar, 1.4 mm
/// apart along itself: every verdict of the one is the other's. The slab's
/// tip has left the tee's box, and the confirmed pair of the two faces
/// answers for that tip against the tee's top
/// (`topo::census`'s `vf_face_backed`). The column and the slab end in
/// points, so that no corner of either passes a plane of the other.
///
/// Red with such a pair named as one that stands: that name is the one
/// difference.
#[test]
fn a_tip_leaving_a_box_over_a_notch_turns_nothing() {
    use editor_core::analysis::{BoxAxis, ParamBox};
    let tee = vec![
        (0.0, 0.0),
        (0.01, 0.006),
        (0.01, 0.01),
        (0.03, 0.01),
        (0.03, 0.02),
        (0.01, 0.02),
        (0.01, 0.024),
        (0.0, 0.03),
    ];
    let slab = vec![
        (0.025, 0.001),
        (0.035, 0.0055),
        (0.035, 0.0245),
        (0.025, 0.029),
        (0.015, 0.0245),
        (0.015, 0.0055),
    ];
    let parts = [(tee, 0.01, [0.0; 3]), (slab, 0.006, [0.0, 0.0, 0.01])];
    let (doc, taker) = slid(&parts, TargetAxis::Y, 0.0, (-0.0015, 0.0015));
    let slide = doc.var_named("slide").expect("slide");
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let stop = editor_core::Stop::default();
    let run = |s: f64| -> Evaluation<f64> {
        let axes = std::collections::BTreeMap::from([(slide, BoxAxis::Varying { lo: s, hi: s })]);
        let opts = EvalOptions {
            param_box: Some(std::sync::Arc::new(ParamBox::from_axes(axes))),
            ..editor_core::drive::witness_options(&analyzed, &stop)
        };
        evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness())
    };
    let (here, there) = (run(0.0), run(0.0014));
    let verdicts = |ev: &Evaluation<f64>| ev.stand(taker).expect("it builds").verdicts().to_vec();
    assert_eq!(verdicts(&here), verdicts(&there), "the premise");
    assert_eq!(record(&here, taker), record(&there, taker));
}

/// **A leaf whose pin rests on another block does not read as its
/// witness.** Two like blocks, the pin resting on the first at the witness
/// and on the second over the leaf: every reading of the two contacts is
/// alike, verdict for verdict, and the names of the cells that touch are
/// not. Red with the names left out of what certifies a leaf.
#[test]
fn a_pin_resting_on_another_block_does_not_read_as_its_witness() {
    let block = |x| (square(0.0, 0.0, 0.01), 0.01, [x, 0.02, 0.0]);
    let pin = (square(0.0, 0.0, 0.004), 0.006, [0.02, 0.02, 0.01]);
    let (doc, taker) = slid(
        &[block(0.0), block(0.03), pin],
        TargetAxis::X,
        0.0,
        (-0.001, 0.033),
    );
    let (read, equal) = leaf_beside_witness(&doc, taker, (0.0295, 0.0305));
    assert!(!equal, "the leaf certifies on the witness's record");
    assert!(read.turned(), "and a pair turned: {read:?}");
}
