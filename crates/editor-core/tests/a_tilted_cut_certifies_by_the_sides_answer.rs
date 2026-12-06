//! **A body cut by a tilted wall certifies over its box on the side
//! reader's answer, not its route** (ERROR-DESIGN E6, the reader door).
//! A prism less a tool whose slanted wall pivots on one toleranced
//! variable: over a leaf, the side reader's first aimed ray can be
//! undecided where its witness's answered, and a later ray answers. The
//! record holds the side read, once, so the leaf certifies on the
//! witness's record; that is sound because the answering ray read only
//! signs definite over the leaf, which the member rebuilds below hold.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::fixture::{insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, certifying_vector, drive};
use editor_core::{
    Bodies, BodyRead, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, UnitSym, VarName, evaluate,
};
use geom_core::k_stats::door_watch;
use geom_core::{Interval, Tol};

/// The tilted cut at nominal `lift`, its lift toleranced `± half`.
fn tilted_cut(lift: f64, half: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("a-tilted-cut", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("lift"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: lift,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let lift = || Formula::named(VarName::from_static("lift"), Dimension::Length);
    let (doc, p) = insert(
        doc,
        Node::Profile(crate::fixture::desc(vec![vec![
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
        ]])),
    );
    let (doc, stock) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
        },
    );
    let (doc, q) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr([
                [len(-1.0), lift()],
                [len(2.0), len(0.9)],
                [len(2.0), len(3.0)],
                [len(-1.0), len(3.0)],
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, tool) = insert(
        doc,
        Node::Extrude {
            profile: q.into(),
            distance: len(3.0),
        },
    );
    let (doc, placed) = slid(doc, stock, tool, [0.0, 0.0, -1.0]);
    let (doc, _) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stock)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    );
    doc
}

fn driven(half: f64) -> ParamBoxVerdict {
    let doc = tilted_cut(0.5, half);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: 64,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("the tilted cut drives at ±{half}: {e:?}"))
}

fn span(b: &ParamBox) -> (f64, f64) {
    b.varying()
        .map(|(_, lo, hi)| (lo, hi))
        .next()
        .expect("the lift varies")
}

/// The sides each answered side reading took, sorted: which attempt
/// answered, per question ([`door_watch`]).
fn routes(run: impl FnOnce()) -> Vec<usize> {
    let watch = door_watch::watch();
    run();
    let mut at: Vec<usize> = watch
        .finish()
        .into_iter()
        .filter(|a| a.name == "side_read")
        .map(|a| a.at)
        .collect();
    at.sort_unstable();
    at
}

/// **The tilted cut certifies whole at ±0.025 and ±0.05, on the side
/// reader's answer**: no leaf refused (a parted leaf is refused at once),
/// in 2 leaves (1 split) and 4 leaves (3 splits). A leaf whose first aim
/// is undecided over its box and whose second answers certifies on the
/// side read. Where an attempt's steps or escalations reach the node's
/// record, that leaf bisects on the cast's escalation (4 leaves, 3
/// splits and 8 leaves, 7 splits, before the reader door) or, with the
/// escalation superseded, parts from its witness.
#[test]
fn a_tilted_cut_certifies_whole_over_its_box() {
    for (half, splits) in [(0.025, 1), (0.05, 3)] {
        let v = driven(half);
        let r = v.receipt();
        assert!(
            v.refused().is_empty(),
            "±{half}: every leaf certifies, none parts or flips: {:?}",
            v.refused()
                .iter()
                .map(|l| (span(&l.box_), format!("{:?}", l.reason)))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            (r.certified, r.splits),
            (splits + 1, splits),
            "±{half}: a leaf certifies on the side read, not on the ray that read it"
        );
    }
}

/// **Members of a leaf answered by another aim build the witness's
/// part**: over every certified leaf of the tilted cut at ±0.05 whose
/// side readings answered on other attempts than its witness's, `f64`
/// member builds at its corners and at interior points record what the
/// witness records. The soundness argument's own row: red where an
/// attempt answers from a sign not definite over its leaf, which some
/// member then reads the other way.
#[test]
fn members_of_a_leaf_answered_by_another_aim_build_the_witness_part() {
    let half = 0.05;
    let v = driven(half);
    let nominal = tilted_cut(0.5, half);
    let witness_key = v.witness_vector().key();
    let opts = EvalOptions::default();
    let witness_route = routes(|| {
        let _: Evaluation<f64> =
            evaluate(&nominal, None, &CancelToken::new(), &opts, Tol::witness());
    });
    let mut rerouted = 0;
    for leaf in v.certified() {
        let at_box = EvalOptions {
            param_box: Some(Arc::new(leaf.box_.clone())),
            ..EvalOptions::default()
        };
        let route = routes(|| {
            let _: Evaluation<Interval> =
                evaluate(&nominal, None, &CancelToken::new(), &at_box, Tol::witness());
        });
        if route == witness_route {
            continue;
        }
        rerouted += 1;
        let (lo, hi) = span(&leaf.box_);
        for f in [0.0, 1.0, 0.5, 0.123, 0.377, 0.61, 0.889] {
            let at = lo + f * (hi - lo);
            let member = tilted_cut(0.5 + at, half);
            let ev = crate::blocks::run(&member);
            assert_eq!(
                certifying_vector(&member, &ev).key(),
                witness_key,
                "a member at lift {at} of the leaf {:?} (route {route:?}, the witness's \
                 {witness_route:?}) builds another part",
                span(&leaf.box_)
            );
        }
    }
    println!(
        "tilted cut ±{half}: {rerouted} of {} certified leaves answered on another route",
        v.certified().len()
    );
    assert!(
        rerouted > 0,
        "some certified leaf answers on another aim than its witness's: the row reads none"
    );
}
