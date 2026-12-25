//! **A zero budget is the rules-off baseline**
//! ([`SymbolicDials::rules_off`](editor_core::drive::SymbolicDials::rules_off)):
//! the pair at a budget of no terms decides the same whichever
//! atom-algebra rules and retry ladder it names, so "every symbolic rule
//! off" is its budget alone.
//!
//! That at those dials no decision over a box of width is the
//! expression's is `m10_3_driver_interval::the_pair_with_its_rules_off_decides_every_decision_numerically`
//! (every leaf's and the drive's `SymCounts.symbolic == 0`). That its
//! numeric channel decides what plain `Interval` decides is held at a
//! box of no width, the one box an independent plain-`Interval` run
//! binds:
//! [`the_pairs_numeric_channel_decides_at_a_point_what_plain_interval_decides`].
//! Over a span of width no run independent of the pair binds (plain
//! `Interval` refuses it, and the pair binds one only in a session), so
//! there it stands as the measurement of PR 8496
//! (`analysis/boxfinish/plain-box-differential/`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::SymbolicDials;
use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, Evaluation, NodeStanding, ProfileDoc, Stand};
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
fn decided<T: topo::AtRestPolicy + geom_core::Decide>(ev: &Evaluation<T>) -> Vec<String> {
    ev.order
        .iter()
        .map(|id| match ev.stand(*id) {
            Ok(Stand::Value(v)) => format!("ok {:?} {:?}", v.verdicts, v.escalations),
            Ok(Stand::Family(_)) => "members".to_owned(),
            Err(NodeStanding::Failed { .. }) => {
                let e = crate::fixture::own_failure(ev, *id).expect("a failed node's own error");
                format!("failed {} {:?}", e.kind, e.escalations)
            }
            Err(NodeStanding::Poisoned { through, .. }) => format!("poisoned {through:?}"),
            Err(_) => "none".to_owned(),
        })
        .collect()
}

/// `doc` over its analysed box collapsed to the nominal: a box of no
/// width, which plain `Interval` binds.
fn at_the_nominal(doc: &ProfileDoc) -> EvalOptions {
    let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
    EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed).at_nominal())),
        ..EvalOptions::default()
    }
}

/// `doc` over its box at `Sym<Interval>` in a session at `dials`.
fn at(doc: &ProfileDoc, dials: SymbolicDials) -> Evaluation<Sym<Interval>> {
    at_under(doc, dials, &over(doc))
}

/// `doc` under `opts` at `Sym<Interval>` in a session at `dials`.
fn at_under(
    doc: &ProfileDoc,
    dials: SymbolicDials,
    opts: &EvalOptions,
) -> Evaluation<Sym<Interval>> {
    geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
        evaluate(doc, None, &CancelToken::new(), opts, Tol::witness())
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
/// names. The read door is shut on both sides: it reads a margin's
/// expression to first order and builds no normal form, so it decides
/// at a zero budget by design (`read_door_cost_interval`'s
/// `read_door_zero_budget_bracket`), and `rules_off` shuts it by name.
#[test]
fn at_a_zero_budget_the_rules_and_the_ladder_decide_nothing() {
    let mut zero = SymbolicDials {
        max_terms: 0,
        max_degree: 0,
        ..SymbolicDials::default()
    };
    zero.rules.read_door = false;
    for (label, doc) in pins() {
        let shipped_rules = at(&doc, zero);
        let off = at(&doc, editor_core::drive::SymbolicDials::rules_off());
        assert_eq!(decided(&shipped_rules), decided(&off), "{label}");
    }
}

/// **The pair's numeric channel decides at a point what plain
/// `Interval` decides** — numeric-channel parity at zero width: every
/// node's standing, verdict rows, escalation log and failure, at the
/// rules-off dials, over each pin's box collapsed to its nominal, against
/// an independent plain-`Interval` run of the same box, which reads no
/// expression. Red where `Sym<Interval>`'s numeric channel computes or
/// decides otherwise than `Interval` (a divergence in the value channel
/// the wrapper carries), which no row over a width can see now that no
/// independent run binds one. It does not guard the rungs: a zero budget
/// that read the expression anyway left it green (measured 2026-12-13),
/// since at a point the numeric channel already decides what the rungs
/// would.
#[test]
fn the_pairs_numeric_channel_decides_at_a_point_what_plain_interval_decides() {
    for (label, doc) in pins() {
        let opts = at_the_nominal(&doc);
        let plain: Evaluation<Interval> =
            evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        let off = at_under(&doc, SymbolicDials::rules_off(), &opts);
        assert_eq!(decided(&plain), decided(&off), "{label}");
    }
}
