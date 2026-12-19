//! **A dual build's own gate refuses where its build of record refuses,
//! node for node**: every corpus document evaluated at `f64` and at
//! `Dual64` bound to no record (`test_support::evaluate_unbound`), so
//! each node's refusal at the dual is its own build's: its finish's,
//! the base's gate over the body copied out. At every node the two
//! builds stand alike (a value, a refusal, a poisoning), and where both
//! refuse, they refuse with the same kind of refusal.
//!
//! The record still binds a production dual run; this row is the
//! comparison that binding makes possible, over the corpus.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;
use editor_core::{CancelToken, EvalOptions, Evaluation, NodeResult};
use geom_core::{Decide, Dual64, Tol};

/// What a node's result says, with no number in it: its arm, and for a
/// refusal its kind's name.
fn standing<T: topo::AtRestPolicy + Decide>(result: &NodeResult<T>) -> String {
    match result {
        NodeResult::Ok(_) | NodeResult::Members(_) => "built".to_owned(),
        NodeResult::Failed(e) => {
            let kind = format!("{:?}", e.kind);
            let end = kind.find([' ', '(', '{']).unwrap_or(kind.len());
            format!("refused {}", &kind[..end])
        }
        NodeResult::Poisoned { .. } => "poisoned".to_owned(),
    }
}

/// The nodes whose standing differs, each with both.
fn parted<T: topo::AtRestPolicy + Decide>(
    plain: &Evaluation<f64>,
    dual: &Evaluation<T>,
) -> Vec<String> {
    let mut parted = Vec::new();
    for (id, theirs) in &plain.nodes {
        let ours = dual
            .nodes
            .get(id)
            .map_or_else(|| "absent".to_owned(), standing);
        let theirs = standing(theirs);
        if ours != theirs {
            parted.push(format!("{id:?}: f64 {theirs}, dual {ours}"));
        }
    }
    for id in dual.nodes.keys() {
        if !plain.nodes.contains_key(id) {
            parted.push(format!("{id:?}: f64 absent, dual present"));
        }
    }
    parted
}

#[test]
fn a_dual_builds_gate_refuses_where_its_record_does_node_for_node() {
    let tol = Tol::witness();
    let opts = EvalOptions::default();
    let mut nodes = 0usize;
    let mut refused = 0usize;
    let mut parted_at = Vec::new();
    for d in corpus::documents() {
        let plain = editor_core::evaluate::<f64>(&d.doc, None, &CancelToken::new(), &opts, tol);
        let dual = editor_core::test_support::evaluate_unbound::<Dual64>(
            &d.doc,
            &CancelToken::new(),
            &opts,
            tol,
        );
        nodes += plain.nodes.len();
        refused += plain
            .nodes
            .values()
            .filter(|r| !matches!(r, NodeResult::Ok(_) | NodeResult::Members(_)))
            .count();
        for line in parted(&plain, &dual) {
            parted_at.push(format!("{}: {line}", d.name));
        }
    }
    println!("compared {nodes} nodes, {refused} refused or poisoned at f64");
    assert!(nodes > 0, "the corpus builds nodes");
    assert!(
        parted_at.is_empty(),
        "a dual build's gate and its record's part at {} nodes:\n{}",
        parted_at.len(),
        parted_at.join("\n")
    );
}

/// **The cost of a dual build at one slot, against a plain build**, over
/// the corpus: each document built at `f64` and at `Dual64` (bound to no
/// record), best of three; and, over the dual build's top-level node
/// bodies, the copy-out and the base's finish of the copy run again
/// alone, for their share. Inner finishes are not reached by the second
/// half, so the shares it prints are a floor. A measurement, not a gate:
///
/// `cargo nextest run -p editor-core --release --run-ignored only -E
/// 'test(the_cost_of_a_dual_build)' --no-capture`
#[test]
#[ignore = "a measurement for the report; asserts nothing"]
fn the_cost_of_a_dual_build_at_one_slot() {
    use std::time::Instant;
    let tol = Tol::witness();
    let opts = EvalOptions::default();
    let best = |f: &dyn Fn()| {
        (0..3)
            .map(|_| {
                let t = Instant::now();
                f();
                t.elapsed().as_secs_f64()
            })
            .fold(f64::INFINITY, f64::min)
    };
    let (mut plain_s, mut dual_s, mut copy_s, mut gate_s) = (0.0, 0.0, 0.0, 0.0);
    let mut bodies = 0usize;
    for d in corpus::documents() {
        let p = best(&|| {
            editor_core::evaluate::<f64>(&d.doc, None, &CancelToken::new(), &opts, tol);
        });
        let q = best(&|| {
            editor_core::test_support::evaluate_unbound::<Dual64>(
                &d.doc,
                &CancelToken::new(),
                &opts,
                tol,
            );
        });
        let dual = editor_core::test_support::evaluate_unbound::<Dual64>(
            &d.doc,
            &CancelToken::new(),
            &opts,
            tol,
        );
        let (mut c, mut g) = (0.0, 0.0);
        for id in dual.nodes.keys() {
            let Some(v) = dual.value(*id) else { continue };
            let body = match &v.payload {
                editor_core::ValuePayload::Body(b) => crate::fixture::in_space(b),
                editor_core::ValuePayload::Boolean(editor_core::BooleanValue::Body {
                    body, ..
                }) => crate::fixture::in_space(body),
                _ => continue,
            };
            let t = Instant::now();
            let Ok(copy) = topo::copy_out::copied_out(&body, tol) else {
                continue;
            };
            c += t.elapsed().as_secs_f64();
            let t = Instant::now();
            let _ = topo::finish(topo::Built::of(copy), tol);
            g += t.elapsed().as_secs_f64();
            bodies += 1;
        }
        println!(
            "{:<28} plain {:>8.2} ms  dual {:>8.2} ms  ({:.2})  copy {:>7.2} ms  gate {:>7.2} ms",
            d.name,
            p * 1e3,
            q * 1e3,
            q / p,
            c * 1e3,
            g * 1e3
        );
        plain_s += p;
        dual_s += q;
        copy_s += c;
        gate_s += g;
    }
    println!(
        "TOTAL plain {:.1} ms, dual {:.1} ms = {:.2} plain builds; over {bodies} top-level \
         bodies, copy-out {:.2} and the base's gate {:.2} of a plain build",
        plain_s * 1e3,
        dual_s * 1e3,
        dual_s / plain_s,
        copy_s / plain_s,
        gate_s / plain_s
    );
}
