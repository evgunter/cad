//! **The pair with its rules off, against a run that reads no
//! expression.** A `Sym<Interval>` evaluation with no symbolic session
//! installed computes every value at `Interval`, answers no decision
//! from an expression and is asked no structural question
//! (`geom_core::Expression::proves_zero` answers `None` outside a
//! session), so over a box of width its decisions are the numeric
//! channel's alone. The rows here hold the pair with every symbolic
//! rule off ([`SymbolicDials::rules_off`](editor_core::drive::SymbolicDials::rules_off)) to it, decision for
//! decision, on the M10-3 pins' documents: the baseline the "what does
//! the expression buy" rows are taken against decides what the numeric
//! channel decides.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::analysis::{
    AnalysisPolicy, AxisScalar, ParamBox, ParamBoxError, analyzed_box, var_env_over,
};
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

/// **With its rules off the pair decides what a run with no session
/// decides**: every node's standing, verdict rows, escalation log and
/// failure, over each pin's whole box. Red with the rules-off dials'
/// budget at the shipped one (the macroscopic slab's extrude then
/// builds where the run with no session refuses).
#[test]
fn the_pair_with_its_rules_off_decides_what_a_run_with_no_session_decides() {
    for (label, doc) in pins() {
        let bare: Evaluation<Sym<Interval>> =
            evaluate(&doc, None, &CancelToken::new(), &over(&doc), Tol::witness());
        let off = at(&doc, editor_core::drive::SymbolicDials::rules_off());
        assert_eq!(decided(&bare), decided(&off), "{label}");
    }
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

/// **The pair over a point scalar refuses a named span of width, naming
/// itself**: `Sym<f64>`'s named door builds its value half at `f64`,
/// which has no value for a span of width, so the environment refuses
/// `AxisUnrepresentable` naming `Sym<f64>`; a span of no width binds.
/// Red where `Sym<T>`'s named door binds a width `T` has no value for.
#[test]
fn the_pair_over_a_point_scalar_refuses_a_named_span_of_width_naming_itself() {
    let var = editor_core::VarId::new(0, 7);
    assert!(<Sym<f64> as AxisScalar>::axis_of(var, -1.0, 1.0).is_none());
    assert!(<Sym<f64> as AxisScalar>::axis_of(var, 1.5, 1.5).is_some());
    let doc = crate::m10_3_driver_interval::slab(1.0, 0.05);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let Err(ParamBoxError::AxisUnrepresentable { scalar, .. }) =
        var_env_over::<Sym<f64>, _>(&doc, &ParamBox::of(&analyzed))
    else {
        panic!("Sym<f64> binds a span of width");
    };
    assert_eq!(scalar, "Sym<f64>");
}
