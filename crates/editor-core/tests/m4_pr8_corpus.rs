//! M4 PR 8a spec D1 — the Band 4 corpus acceptance row.
//!
//! Every corpus document (see `corpus/mod.rs`) must:
//!
//! 1. evaluate GREEN — every node `Ok`, outcome `Completed`, nothing
//!    poisoned — at whatever ε the CI row commits (the workspace runs
//!    at 1e-6, 1e-9 and 1e-12; the Interval lane runs
//!    `m4_pr8_corpus_interval.rs`);
//! 2. hit its EXACT mass oracle where the dimensions are dyadic
//!    (`==`, never a tolerance), with tiers 1 and "closed" green;
//! 3. reuse exactly the complement of its bump's downstream cone —
//!    the cone being derived independently from the recipe DAG, not
//!    from the evaluator.
//!
//! And the corpus as a whole must cover EVERY F4 node kind, every node
//! sub-kind (boolean operators, pattern kinds) and
//! EVERY `DocEdit` kind.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;

use std::collections::BTreeSet;

use editor_core::{CancelToken, EvalOptions, EvalOutcome, NodeStanding, evaluate};
use topo::{validate, validate_closed};

use corpus::{
    EDIT_KINDS, NODE_KINDS, SUB_KINDS, body_of, cone, documents, eval, failures, vocabulary,
};
use geom_core::Tol;

#[test]
fn every_document_evaluates_green() {
    for d in documents() {
        let ev = eval::<f64>(&d.doc);
        let bad = failures(&ev);
        assert!(
            bad.is_empty(),
            "{}: {} node(s) did not evaluate green:\n{}",
            d.name,
            bad.len(),
            bad.join("\n")
        );
        assert_eq!(ev.outcome, EvalOutcome::Completed, "{}: outcome", d.name);
        assert_eq!(ev.order.len(), d.len(), "{}: evaluation order", d.name);
        assert_eq!(
            (ev.recomputed, ev.reused),
            (d.len(), 0),
            "{}: cold evaluation recomputes everything",
            d.name
        );
    }
}

#[test]
fn exact_mass_pins_hold() {
    let mut pinned = 0;
    for d in documents() {
        let Some(result) = d.result else { continue };
        let ev = eval::<f64>(&d.doc);
        let body = topo::test_support::finished(
            "body",
            topo::Body::clone(&(body_of(&ev, result))),
            Tol::witness(),
        );
        assert_eq!(validate(&body), Ok(()), "{}: tier 1", d.name);
        assert_eq!(validate_closed(&body), Ok(()), "{}: closed", d.name);
        let Some(pin) = d.pin else { continue };
        pinned += 1;
        let m = topo::mass_properties(
            &body,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .expect("mass properties");
        assert_eq!(
            m.enclosure.volume, pin.volume,
            "{}: volume {} != exact oracle {} (derivation in the document's module docs)",
            d.name, m.enclosure.volume, pin.volume
        );
        if let Some(area) = pin.area {
            assert_eq!(
                m.enclosure.surface_area, area,
                "{}: surface area {} != exact oracle {}",
                d.name, m.enclosure.surface_area, area
            );
        }
    }
    // Guard against the pins quietly evaporating.
    assert!(
        pinned >= 6,
        "only {pinned} corpus documents carry an exact mass pin"
    );
}

#[test]
fn incremental_recompute_reuses_the_cone_complement() {
    for d in documents() {
        let full = eval::<f64>(&d.doc);
        let bumped = d.bumped();
        let expected = cone(&bumped, d.bump_root);
        let after = evaluate::<f64>(
            &bumped,
            Some(&full),
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let bad = failures(&after);
        assert!(
            bad.is_empty(),
            "{}: the bumped document did not evaluate green:\n{}",
            d.name,
            bad.join("\n")
        );
        assert_eq!(
            (after.recomputed, after.reused),
            (expected.len(), bumped.len() - expected.len()),
            "{}: bump cone is {:?} ({} nodes) of {}",
            d.name,
            expected,
            expected.len(),
            bumped.len()
        );
        // A bump at a construction that reads no node leaves nothing
        // upstream of its cone: every construction is the root of its
        // own space (D10), so a lone primitive and its placement are
        // the whole document (`tube_ring`, `tube_arc`). Everywhere
        // else the bump is a MID-DAG edit and something is reused.
        assert!(
            after.reused > 0 || d.doc.upstream(d.bump_root).is_empty(),
            "{}: the bump must leave something to reuse (it is a MID-DAG edit)",
            d.name
        );
    }
}

#[test]
fn document_names_are_unique_and_stable() {
    // The names key the committed latency baseline; a duplicate would
    // silently overwrite a row.
    let docs = documents();
    let names: BTreeSet<&str> = docs.iter().map(|d| d.name).collect();
    assert_eq!(names.len(), docs.len(), "corpus document names collide");
}

#[test]
fn vocabulary_coverage_is_total() {
    let (nodes, subs, edits) = vocabulary();
    let mut report = String::from("\ncorpus vocabulary coverage\n");
    let mut missing = Vec::new();
    for kind in NODE_KINDS {
        match nodes.get(kind) {
            Some(docs) => report.push_str(&format!("  node {kind:<12} {}\n", docs.join(", "))),
            None => missing.push(format!("node {kind}")),
        }
    }
    for kind in SUB_KINDS {
        match subs.get(kind) {
            Some(docs) => report.push_str(&format!("  sub  {kind:<20} {}\n", docs.join(", "))),
            None => missing.push(format!("sub-kind {kind}")),
        }
    }
    for kind in EDIT_KINDS {
        match edits.get(kind) {
            Some(docs) => report.push_str(&format!("  edit {kind:<20} {}\n", docs.join(", "))),
            None => missing.push(format!("edit {kind}")),
        }
    }
    println!("{report}");
    // The kinds this registry cannot cover are listed in `NODE_KINDS`
    // on purpose, so the report shows their ZERO instead of absence
    // reading as coverage, and exempted here from ONE home that every
    // coverage census reads: `corpus::NEVER_EVALUATES` (no document can
    // evaluate the kind) and `corpus::BESIDE_THE_REGISTRY` (its
    // documents evaluate but cannot be members). Each entry's reason is
    // at its definition.
    //
    // The exemption is EXACT and retires itself: the moment a corpus
    // document exercises one, `missing` shrinks and the assertion below
    // fires, telling you to delete the entry.
    let frontier_uncovered: Vec<String> = corpus::NEVER_EVALUATES
        .iter()
        .chain(&corpus::BESIDE_THE_REGISTRY)
        .map(|k| format!("node {k}"))
        .collect();
    let still_missing: Vec<&String> = missing
        .iter()
        .filter(|m| !frontier_uncovered.contains(m))
        .collect();
    assert!(
        still_missing.is_empty(),
        "the Band 4 corpus does not cover: {}{report}",
        still_missing
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    for exempt in &frontier_uncovered {
        assert!(
            missing.contains(exempt),
            "{exempt} is now covered — remove it from `corpus::NEVER_EVALUATES` or \
             `corpus::BESIDE_THE_REGISTRY`{report}"
        );
    }
    // Guard the other direction: a NEW node/edit kind must be added
    // to the tally lists (and then to the corpus) — an unlisted kind
    // would otherwise pass unnoticed.
    assert_eq!(
        nodes.len() + frontier_uncovered.len(),
        NODE_KINDS.len(),
        "unlisted node kind covered"
    );
    assert_eq!(
        subs.len(),
        SUB_KINDS.len(),
        "unlisted node sub-kind covered"
    );
    assert_eq!(edits.len(), EDIT_KINDS.len(), "unlisted edit kind covered");
}

/// **What a node reads, evaluated alone, is what the whole document's
/// evaluation holds of it** ([`editor_core::eval::evaluate_reads`]): over
/// every document, at its middle node and its last, each node the reader
/// is downstream of holds the whole run's result by both keys and its
/// verdict log, and every other node holds none.
///
/// Red if the walk stops short of a node an op reads (the reader is then
/// refused or keyed apart), or if a node nothing asked for runs. The
/// oracle is [`cone`], derived from the recipe apart from the evaluator.
#[test]
fn a_nodes_reads_evaluated_alone_are_the_whole_documents_results() {
    for d in documents() {
        let whole = eval::<f64>(&d.doc);
        for reader in [whole.order[d.len() / 2], whole.order[d.len() - 1]] {
            let alone = editor_core::eval::evaluate_reads::<f64>(
                &d.doc,
                &[reader],
                None,
                &CancelToken::new(),
                &EvalOptions::default(),
                Tol::witness(),
            );
            assert_eq!(alone.outcome(), EvalOutcome::Completed, "{}", d.name);
            for &id in &whole.order {
                let what = format!("{}: {id:?} read by {reader:?}", d.name);
                let part = match alone.stand(id) {
                    Ok(part) => part,
                    Err(NodeStanding::NotEvaluated { .. }) => {
                        assert!(!cone(&d.doc, id).contains(&reader), "{what} did not run");
                        continue;
                    }
                    Err(standing) => panic!("{what}: {standing:?}"),
                };
                assert!(cone(&d.doc, id).contains(&reader), "{what}: unasked for");
                let full = whole
                    .stand(id)
                    .unwrap_or_else(|standing| panic!("{what}: whole, {standing:?}"));
                assert_eq!(part.content_key(), full.content_key(), "{what}: content");
                assert_eq!(part.naming_key(), full.naming_key(), "{what}: names");
                assert_eq!(part.verdicts(), full.verdicts(), "{what}: verdicts");
            }
        }
    }
}
