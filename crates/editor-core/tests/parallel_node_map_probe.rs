//! **The parallel schedule records the serial walk's `probe` samples, at
//! any thread count and whatever finishes first.**
//!
//! `EvalOptions::parallel` runs nodes at once, each as soon as what it
//! reads has settled. The `probe` sample sink is a thread-local installed
//! on the CALLER's thread, so a node decided on another thread records
//! into that thread's sink unless the schedule hands its recording back
//! and the end of the run splices it. The margin population `docs/K-REPORT.md` and
//! `tools/k-lint` are computed from is then a property of the document,
//! not of the schedule: element for element the serial walk's, in the
//! serial walk's order, at one thread and at four.
//!
//! The document is `fixture::two_blocks_and_their_union`, and besides the
//! schedule that time makes, several are drawn by a seed
//! ([`editor_core::Rehearsal`]), which leave the serial order on one
//! thread too. So a splice in the order nodes finish (the same population
//! in a schedule-shaped order) reds here as surely as a dropped sample,
//! and on every run.
#![cfg(feature = "probe")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{on_pool, two_blocks_and_their_union};

use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, Evaluation, Rehearsal};
use geom_core::Tol;
use geom_core::k_stats::{self, MarginSample, Probe};

/// One sample, with every float read by its bits: a NaN margin (an
/// `Invalid` outcome) is equal to itself here, as it is to the
/// recording.
fn bits(s: &MarginSample) -> (geom_core::Predicate, u64, u64, u64, String) {
    (
        s.predicate,
        s.margin.to_bits(),
        s.band_zero.to_bits(),
        s.band_escalate.to_bits(),
        format!("{:?}", s.outcome),
    )
}

/// The document evaluated at `Probe` under `parallel`, in the order that
/// `draw` draws where it is one, and every sample the caller's sink
/// received.
fn recorded(parallel: bool, draw: Option<u64>) -> (Evaluation<Probe>, Vec<MarginSample>) {
    let (doc, _) = two_blocks_and_their_union("parallel-node-map-probe");
    let opts = EvalOptions {
        parallel,
        rehearsal: draw.map(|seed| Rehearsal {
            draw: Some(seed),
            before: None,
        }),
        ..EvalOptions::default()
    };
    k_stats::start_recording();
    let ev = evaluate::<Probe>(&doc, None, &CancelToken::new(), &opts, Tol::witness());
    (ev, k_stats::take_samples())
}

#[test]
fn the_sample_population_is_the_serial_walks_at_one_and_four_threads() {
    let (serial_ev, serial) = recorded(false, None);
    for (id, result) in serial_ev.stands() {
        assert!(
            matches!(result, Ok(editor_core::Stand::Value(_))),
            "node {} must evaluate for the population to mean anything",
            id.0
        );
    }
    assert!(
        !serial.is_empty(),
        "the serial walk recorded no sample: this row compares nothing"
    );
    let serial: Vec<_> = serial.iter().map(bits).collect();
    let draws = || core::iter::once(None).chain((0..6).map(Some));
    for (threads, draw) in [1, 4]
        .into_iter()
        .flat_map(|n| draws().map(move |d| (n, d)))
    {
        let (_, parallel) = on_pool(threads, || recorded(true, draw));
        let parallel: Vec<_> = parallel.iter().map(bits).collect();
        assert_eq!(
            parallel.len(),
            serial.len(),
            "{threads} thread(s), draw {draw:?}: the parallel schedule recorded {} samples against the serial \
             walk's {}",
            parallel.len(),
            serial.len()
        );
        assert!(
            parallel == serial,
            "{threads} thread(s), draw {draw:?}: the parallel schedule recorded the serial walk's samples in \
             another order (first difference at {:?})",
            parallel.iter().zip(&serial).position(|(a, b)| a != b)
        );
    }
}
