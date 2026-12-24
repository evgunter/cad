//! M4 PR 8a spec D1, Interval lane: every Band 4 corpus document
//! evaluates GREEN at the certified interval scalar too.
//!
//! The document layer is scalar-independent (stored exact `f64`s embed
//! through `Real::from_f64`), so a divergence here means a PREDICATE
//! decided differently under enclosure arithmetic — exactly the class
//! of latent thin-margin bug the corpus exists to catch. The mass
//! pins stay in the `f64` lane: an interval mass property is an
//! enclosure, and `==` against a dyadic oracle is the wrong question
//! to ask of it (the enclosure CONTAINING the oracle is checked by
//! `topo`'s own interval rows).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;

use editor_core::EvalOutcome;
use geom_core::Interval;
use topo::{validate, validate_closed};

use corpus::{body_of, documents, eval, failures};

/// Pinned red at the least ε, where `path_sweeps`'s node 72 (leg 2's turn)
/// refuses an edge's image at Interval, its envelope's enclosure ending
/// past the band's zero, and poisons the two nodes after it: `work/pydoor/path-sweeps-leg-two-turn-escalates-its-mapped-source-at-interval-at-1e-12.md`.
#[test]
fn every_document_evaluates_green_at_interval() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "the corpus at Interval",
        &[
            "path_sweeps: 3 node(s) did not evaluate green under Interval",
            "MintId { ordinal: 72, digest: 10180033093565514270 }) FAILED",
            "refusal: ImageEscalated { check: Envelope",
            "Enclosure { lo: 0.0, hi: 1.43686",
        ],
        every_document_evaluates_green_at_interval_row,
    );
}

/// The row [`every_document_evaluates_green_at_interval`] runs, under
/// its pin.
fn every_document_evaluates_green_at_interval_row() {
    for d in documents() {
        let ev = eval::<Interval>(&d.doc);
        let bad = failures(&ev);
        assert!(
            bad.is_empty(),
            "{}: {} node(s) did not evaluate green under Interval:\n{}",
            d.name,
            bad.len(),
            bad.join("\n")
        );
        assert_eq!(ev.outcome, EvalOutcome::Completed, "{}: outcome", d.name);
        assert_eq!(ev.order.len(), d.len(), "{}: evaluation order", d.name);
        if let Some(result) = d.result {
            let body = body_of(&ev, result);
            assert_eq!(validate(&body), Ok(()), "{}: tier 1 (Interval)", d.name);
            assert_eq!(
                validate_closed(&body),
                Ok(()),
                "{}: closed (Interval)",
                d.name
            );
        }
    }
}
