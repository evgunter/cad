//! **A `⊔`'s gate runs at its door and is logged there, once, at every
//! lane.**
//!
//! The document: a union of two blocks, copied twice into the world,
//! once turned about `z` by a driven angle (`theta`) a few centimetres
//! off the axis and once at rest, gathered (`⊔`), and the gather read by
//! unions of it alone, as it stands or mirrored first. The gather's own
//! node holds its gate's record, its census once, and every lane's is the
//! `f64` witness's; a read of the census's verdict logs none of it, and a
//! node that moves or takes the finished gather asks it none of its gate
//! again.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len, square};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, TargetAxis, UnitSym, VarName,
    evaluate,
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
    })
}

/// The gathered copies, `theta` uniform over `±half` about 0, and
/// `takers` unions each of the gather alone. Returns the document, the
/// gather and the takers.
pub(crate) fn gathered(half: f64, takers: usize) -> (ProfileDoc, RecipeNodeId, Vec<RecipeNodeId>) {
    let (mut r, gather) = gather(half);
    let takers = (0..takers)
        .map(|_| {
            r.insert(Node::Union {
                members: Bodies::spelled(vec![gather.into()]),
            })
        })
        .collect();
    (r.doc, gather, takers)
}

/// The gather, mirrored across a plane clear of it, and a union of the
/// image alone. Returns the document, the gather, the mirror and the
/// union.
fn mirrored(half: f64) -> (ProfileDoc, [RecipeNodeId; 3]) {
    let (r, gather) = gather(half);
    let plane = fixture::plane_on(&r.doc, gather, [0.1, 0.0, 0.0], [-1.0, 0.0, 0.0]);
    let (doc, mirror) = fixture::insert(
        r.doc,
        Node::Mirror {
            body: editor_core::Operand::output(gather, 0).into(),
            plane,
        },
    );
    let (doc, taker) = fixture::insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![mirror.into()]),
        },
    );
    (doc, [gather, mirror, taker])
}

/// The gather alone, in its recorder.
fn gather(half: f64) -> (Recorder, RecipeNodeId) {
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
    let a = block(&mut r, 0.0);
    let b = block(&mut r, 0.004);
    let b = r.against(a, b, &editor_core::Frame::IDENTITY);
    let member = r.insert(Node::Union {
        members: Bodies::spelled(vec![a.into(), b.into()]),
    });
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
    (r, gather)
}

/// The record `node` holds in `ev`: its verdicts, in order.
fn record<T: topo::AtRestPolicy + geom_core::Decide>(
    ev: &Evaluation<T>,
    node: RecipeNodeId,
) -> Vec<String> {
    if let Some(e) = ev.node_error(node) {
        panic!("{node:?} builds: {:?}", e.kind);
    }
    ev.result(node)
        .and_then(|r| r.verdicts())
        .map(|log| log.iter().map(|v| format!("{v:?}")).collect())
        .expect("the node holds a record")
}

/// **The row's document, range-driven, certifies its leaves**: one leaf
/// over `±0.01` rad, and over `±0.3` eight with the read door open (the
/// shipped drive) and sixteen with it shut, each holding the witness's
/// record at every node, none refused. Red with the read door shut in
/// the shipped drive (sixteen leaves at `±0.3`).
#[test]
fn the_gather_under_a_union_driven_certifies_its_leaves() {
    let tol = Tol::witness();
    for (door, half, leaves) in [
        (true, 0.01, 1),
        (true, 0.3, 8),
        (false, 0.01, 1),
        (false, 0.3, 16),
    ] {
        let (doc, _, _) = gathered(half, 1);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let mut config = DriveConfig {
            max_leaves: 16,
            ..DriveConfig::default()
        };
        config.symbolic.rules.read_door = door;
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

/// **A moved gather's drive certifies**: the gather mirrored, then taken
/// by a union, over `±0.01` rad. The mirror moves a finished body at both
/// lanes, so each logs one vector there and at the union, and the one
/// leaf certifies. Red with a move that finishes its image again at `f64`
/// (`AtRestBody::moved_by`): the lanes part at the mirror, and the drive
/// refuses the leaf.
#[test]
fn a_mirrored_gather_under_a_union_driven_certifies_in_one_leaf() {
    let tol = Tol::witness();
    let (doc, _) = mirrored(0.01);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: 4,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        tol,
    )
    .expect("the witness builds");
    let receipt = verdict.receipt();
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "the box certifies whole: {}",
        verdict.serialize()
    );
}

/// How many census decisions a record holds.
fn census(log: &[String]) -> usize {
    log.iter().filter(|v| v.contains("pm_census")).count()
}

/// **The gather's node holds its gate's record, the same at every lane,
/// and nothing downstream repeats it**: two unions of the gather, its
/// mirror and a union of that hold no census decision, and each holds at
/// `Interval` and at `Sym<Interval>` what it holds at `f64`.
#[test]
fn a_gathers_record_is_its_doors_at_every_lane_and_no_reader_repeats_it() {
    let tol = Tol::witness();
    let nominal = EvalOptions::default();
    let budget = DriveConfig::default().symbolic.budget();
    let (plain, gather, takers) = gathered(0.01, 2);
    let (moved, [moved_gather, mirror, taker]) = mirrored(0.01);
    for (doc, gather, readers) in [
        (plain, gather, takers),
        (moved, moved_gather, vec![mirror, taker]),
    ] {
        let nodes: Vec<_> = core::iter::once(gather).chain(readers).collect();
        macro_rules! records {
            ($t:ty) => {{
                let ev: Evaluation<$t> = evaluate(&doc, None, &CancelToken::new(), &nominal, tol);
                nodes.iter().map(|&n| record(&ev, n)).collect::<Vec<_>>()
            }};
        }
        let witness = records!(f64);
        assert!(census(&witness[0]) > 0, "f64: the gate's census is logged");
        for (node, log) in nodes.iter().zip(&witness).skip(1) {
            assert_eq!(census(log), 0, "f64: {node:?} repeats the census");
        }
        assert_eq!(records!(Interval), witness, "Interval");
        let (symbolic, _) = geom_core::sym::with_session(budget, || records!(Sym<Interval>));
        assert_eq!(symbolic, witness, "Sym<Interval>");
    }
}

/// **A read of a gather's census verdict asks its gate nothing of its
/// own**, at every lane: it logs none of the gate's decisions, and the
/// same at the box scalars as at `f64` (borders'
/// `a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first`,
/// for a `⊔`'s gate; the read's own session-box ask is still its first
/// reader's).
#[test]
fn a_census_verdict_read_of_a_gather_logs_none_of_its_gate() {
    let tol = Tol::witness();
    let (doc, _, _) = gathered(0.01, 0);
    let nominal = EvalOptions::default();
    macro_rules! read {
        ($t:ty) => {{
            let ev: Evaluation<$t> = evaluate(&doc, None, &CancelToken::new(), &nominal, tol);
            let read = geom_core::k_stats::Bracket::open();
            editor_core::product_recorded(&doc, &ev, tol).expect("the product gathers");
            let log = read.finish().verdicts;
            log.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>()
        }};
    }
    let witness = read!(f64);
    assert_eq!(census(&witness), 0, "f64: the read asks no census question");
    assert_eq!(read!(Interval), witness, "Interval");
    let budget = DriveConfig::default().symbolic.budget();
    let (symbolic, _) = geom_core::sym::with_session(budget, || read!(Sym<Interval>));
    assert_eq!(symbolic, witness, "Sym<Interval>");
}
