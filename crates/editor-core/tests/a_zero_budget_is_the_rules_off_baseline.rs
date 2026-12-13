//! **A zero budget is the rules-off baseline**
//! ([`SymbolicDials::rules_off`](editor_core::drive::SymbolicDials::rules_off)):
//! the pair at a budget of no terms decides the same whichever
//! atom-algebra rules and retry ladder it names, so "every symbolic rule
//! off" is its budget alone.
//!
//! That at those dials no decision over a box of width is the
//! expression's is `m10_3_driver_interval::the_pair_with_its_rules_off_decides_every_decision_numerically`
//! (every leaf's and the drive's `SymCounts.symbolic == 0`). That its
//! numeric channel decides what plain `Interval` over the same box
//! decided is no longer a row: plain `Interval` binds no span of width,
//! and the pair binds one only in a session, so no run independent of
//! the pair reaches a width. It stands as the measurement of PR 8496
//! (`analysis/boxfinish/plain-box-differential/`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::SymbolicDials;
use editor_core::{CancelToken, EvalOptions, Evaluation, NodeResult, ProfileDoc, evaluate};
use geom_core::{Interval, Sym, Tol};

/// `doc` over its whole analysed box.
fn over(doc: &ProfileDoc) -> EvalOptions {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    }
}

/// What each node of `ev` decided, in evaluation order: its standing,
/// its verdict rows and its escalation log, and a failure's kind. No
/// value and no expression is in it.
fn decided(ev: &Evaluation<Sym<Interval>>) -> Vec<String> {
    ev.order
        .iter()
        .map(|id| match ev.result(*id) {
            Some(NodeResult::Ok(v)) => format!("ok {:?} {:?}", v.verdicts, v.escalations),
            Some(NodeResult::Members(_)) => "members".to_owned(),
            Some(NodeResult::Failed(e)) => format!("failed {} {:?}", e.kind, e.escalations),
            Some(NodeResult::Poisoned { through }) => format!("poisoned {through:?}"),
            None => "none".to_owned(),
        })
        .collect()
}

/// `doc` over its box at `Sym<Interval>` in a session at `dials`.
fn at(doc: &ProfileDoc, dials: SymbolicDials) -> Evaluation<Sym<Interval>> {
    geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
        evaluate(doc, None, &CancelToken::new(), &over(doc), Tol::witness())
    })
    .0
}

/// The M10-3 pins' documents: the slab over a macroscopic and a narrow
/// box, the planted flip and the sliver.
fn pins() -> [(&'static str, ProfileDoc); 4] {
    use crate::m10_3_driver_interval::{notch, slab, sliver_axis};
    [
        ("macroscopic slab", slab(1.0, 0.05)),
        ("narrow slab", slab(1.0, Tol::witness().eps() / 16.0)),
        ("planted flip", notch(-0.25, 0.3)),
        ("sliver", sliver_axis()),
    ]
}

/// **At a zero term budget the rules and the retry ladder decide
/// nothing**: the pair at a budget of no terms with the SHIPPED rules
/// and ladder decides what it decides with none, so the rules-off
/// baseline is its budget alone. Red where a rule or a retry reads at a
/// zero budget, which would make the baseline depend on which rules it
/// names.
#[test]
fn at_a_zero_budget_the_rules_and_the_ladder_decide_nothing() {
    let zero = SymbolicDials {
        max_terms: 0,
        max_degree: 0,
        ..SymbolicDials::default()
    };
    for (label, doc) in pins() {
        let shipped_rules = at(&doc, zero);
        let off = at(&doc, editor_core::drive::SymbolicDials::rules_off());
        assert_eq!(decided(&shipped_rules), decided(&off), "{label}");
    }
}
