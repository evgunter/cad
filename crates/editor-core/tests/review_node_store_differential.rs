//! **Reviewer rows: the memo dial over drives the store's own rows do
//! not cover** (a family, a ring), at every state of the dial and on
//! pools of one, two and five threads: the serialized drive, every leaf
//! with its receipt, and the total are the same.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{MemoDial, ProfileDoc};
use geom_core::Tol;

fn driven(doc: &ProfileDoc, memo: MemoDial, threads: usize, tol: Tol) -> ParamBoxVerdict {
    let config = DriveConfig {
        max_leaves: 8,
        parallel: threads > 1,
        memo,
        ..DriveConfig::default()
    };
    let run = || {
        drive(
            doc,
            &analyzed_box(doc, &AnalysisPolicy::default()),
            &config,
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the document drives")
    };
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("a pool")
        .install(run)
}

fn same_under_every_dial(label: &str, doc: &ProfileDoc, tol: Tol) {
    let reference = driven(doc, MemoDial::Off, 1, tol);
    assert!(
        reference.certified().len() + reference.refused().len() > 1,
        "{label}: the drive has more than one leaf"
    );
    for (memo, threads) in [
        (MemoDial::Nodes, 1),
        (MemoDial::Nodes, 2),
        (MemoDial::Nodes, 5),
        (MemoDial::Table, 5),
    ] {
        let other = driven(doc, memo, threads, tol);
        let what = format!("{label}: {memo:?} on {threads}");
        assert_eq!(reference.serialize(), other.serialize(), "{what}");
        assert_eq!(reference.certified(), other.certified(), "{what}");
        assert_eq!(reference.refused(), other.refused(), "{what}");
        assert_eq!(reference.decisions(), other.decisions(), "{what}: total");
        assert_eq!(
            other.node_store().entries > 0,
            memo == MemoDial::Nodes,
            "{what}: the store holds results"
        );
    }
}

#[test]
fn a_drive_over_a_row_of_holes_is_the_same_under_every_memo_dial() {
    let tol = Tol::witness();
    let p = crate::m10_7_plate::plate_with_holes(5.0e-5, 1.0e-5, tol);
    let (doc, _k, _row) = crate::fixture::row(
        p.doc,
        p.holes[0],
        ("k", 3),
        editor_core::TargetAxis::Y,
        5.0e-3,
    );
    same_under_every_dial("row", &doc, tol);
}

#[test]
fn a_drive_over_a_ring_of_holes_is_the_same_under_every_memo_dial() {
    let tol = Tol::witness();
    let p = crate::m10_7_plate::plate_with_holes(5.0e-5, 1.0e-5, tol);
    let (doc, _k, _ring) =
        crate::fixture::ring(p.doc, p.holes[1], ("k", 4), editor_core::TargetAxis::Z);
    same_under_every_dial("ring", &doc, tol);
}

#[test]
fn a_refusing_drive_is_the_same_under_every_memo_dial() {
    let tol = Tol::witness();
    let doc = crate::m10_3_driver_interval::notch(-0.25, 0.3);
    same_under_every_dial("refusing", &doc, tol);
}

/// **Probe: does a node's content key at the symbolic scalar move with
/// the brackets of what it reads?** The store's header says it does
/// not, which is why the key carries the brackets. Prints, per node
/// that reads the split variable, whether its content key is the same
/// over the root box and over its lower half.
#[test]
fn review_probe_content_keys_across_a_split() {
    use editor_core::analysis::{BoxAxis, ParamBox};
    use editor_core::{CancelToken, EvalOptions, Evaluation, NodeResult, evaluate};
    use geom_core::sym::{DriveMemo, with_session_memo_retry};
    use geom_core::{Interval, Sym, SymBudget, SymRetry, SymRules};
    let tol = Tol::witness();
    let doc = crate::m10_7_plate::plate(5.0e-5, 1.0e-5, tol).0;
    let root = ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default()));
    let reads = doc.free_reads();
    let budget = SymBudget {
        max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
        max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
    };
    let table = std::sync::Arc::new(DriveMemo::new(budget, SymRules::shipped()));
    let at = |b: &ParamBox| -> Evaluation<Sym<Interval>> {
        with_session_memo_retry(
            budget,
            SymRules::shipped(),
            SymRetry::kept_atom(),
            &table,
            || {
                evaluate::<Sym<Interval>>(
                    &doc,
                    None,
                    &CancelToken::new(),
                    &EvalOptions {
                        param_box: Some(std::sync::Arc::new(b.clone())),
                        ..EvalOptions::default()
                    },
                    tol,
                )
            },
        )
        .0
    };
    let keys = |ev: &Evaluation<Sym<Interval>>, id| match ev.result(id) {
        Some(NodeResult::Ok(v)) => Some((v.content_key, v.naming_key)),
        Some(NodeResult::Failed(e)) => e.keys,
        _ => None,
    };
    let a = at(&root);
    let (mut same, mut moved) = (0, 0);
    for (var, lo, hi) in root.varying().collect::<Vec<_>>() {
        let mut axes = root.axes().clone();
        axes.insert(
            var,
            BoxAxis::Varying {
                lo,
                hi: 0.5 * (lo + hi),
            },
        );
        let half = ParamBox::from_axes_in(axes, root.order());
        let b = at(&half);
        for id in &a.order {
            if !reads.get(id).is_some_and(|r| r.contains(&var)) {
                continue;
            }
            match (keys(&a, *id), keys(&b, *id)) {
                (Some(x), Some(y)) if x == y => same += 1,
                (Some(_), Some(_)) => moved += 1,
                _ => {}
            }
        }
    }
    println!("REVIEW content keys of reading nodes across a split: {same} same, {moved} moved");
}
