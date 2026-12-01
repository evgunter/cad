//! Reviewer r1's trace for PR 7262's C12: every decision the `Sym` lane
//! takes on the five measured documents, by predicate, sign, tier and
//! role, at the replays `sym11` and `m10_9_what_the_registry_buys` pin.
//! One line per class; run on head and on the merge base and `diff`.
//!
//! Run: `cargo nextest run -p editor-core --profile ci --ignore-default-filter \
//!   -E 'test(review_turn_lever_r1_sym_trace)' --no-capture`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::{CancelToken, EvalOptions, NodeResult, ProfileDoc, evaluate};
use geom_core::sym::revalue::record;
use geom_core::{SymRules, Tol};

use crate::m10_9_pins_interval::measured_studies;

fn trace(tag: String, doc: ProfileDoc, box_: ParamBox, rules: SymRules, tol: Tol) {
    let out = test_utils::own_thread::caught(move || {
        let opts = EvalOptions {
            param_box: Some(Arc::new(box_)),
            ..EvalOptions::default()
        };
        let budget = geom_core::SymBudget {
            max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
            max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
        };
        geom_core::sym::with_session_rules(budget, rules, || {
            record(|| {
                let ev: editor_core::Evaluation<geom_core::Sym<geom_core::Interval>> =
                    evaluate(&doc, None, &CancelToken::new(), &opts, tol);
                ev.order.iter().find_map(|id| match ev.result(*id) {
                    Some(NodeResult::Failed(e)) => Some(format!("node {} — {}", id.0, e.kind)),
                    _ => None,
                })
            })
        })
    });
    match out {
        Ok(((refusal, decisions), counts)) => {
            println!("TRACE|{tag}|COUNTS|{counts:?}|refusal={refusal:?}");
            let mut classes: BTreeMap<String, u64> = BTreeMap::new();
            for d in &decisions {
                *classes
                    .entry(format!(
                        "{}|{:?}|proven={}|{:?}",
                        d.predicate, d.sign, d.proven, d.role
                    ))
                    .or_default() += 1;
            }
            for (class, n) in classes {
                println!("TRACE|{tag}|{class}|{n}");
            }
        }
        Err(panic) => println!("TRACE|{tag}|PANIC|{panic}"),
    }
}

#[test]
fn review_turn_lever_r1_sym_trace() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for study in measured_studies(tol) {
        let name = study.name;
        let past = study.refuses_at.unwrap_or(1e5);
        let doc = (study.at)(past * eps);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        trace(
            format!("{name}|past"),
            doc,
            ParamBox::of(&analyzed),
            SymRules::shipped(),
            tol,
        );
        for (mode, rules) in [
            ("shipped", SymRules::shipped()),
            ("shut", SymRules::shipped_without_the_door()),
        ] {
            let doc = (study.at)(study.certifies_at * eps);
            let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
            trace(
                format!("{name}|{mode}"),
                doc,
                ParamBox::of(&analyzed),
                rules,
                tol,
            );
        }
    }
}
