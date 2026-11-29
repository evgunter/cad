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
    let (doc, _k, _ring) = crate::fixture::ring(
        p.doc,
        p.holes[1],
        ("k", 4),
        editor_core::TargetAxis::Z,
    );
    same_under_every_dial("ring", &doc, tol);
}

#[test]
fn a_refusing_drive_is_the_same_under_every_memo_dial() {
    let tol = Tol::witness();
    let doc = crate::m10_3_driver_interval::notch(-0.25, 0.3);
    same_under_every_dial("refusing", &doc, tol);
}
