//! **A bore finished alone is smooth at its seams, at every scalar**
//! (ONEHOME fork 259; check 4, `topo::validate`'s `one_surface_seam`).
//!
//! `r2_rounded_pad`'s bore is a circle of the parameter `bore_r`,
//! extruded. Its two seams are edges whose sides lie on one surface
//! record, one sense: interior to the cylinder, smooth by identity. The
//! whole-edge fold read that at `f64` from an exact zero sagitta, but over
//! the box the two evaluations of one surface do not cancel: it read the
//! zero as an enclosure `[0, 1.8e-9]` in band and refused both seams
//! (`SliverDihedral { check: SecondOrder }`, undecided), measured by
//! fork 259. Check 4 now
//! reads such a seam by its record before any margin.
//!
//! The pin evaluates the pad whole at `f64`, at `Interval`, and over the
//! box at `Sym<Interval>`: each sweep door finishes its own body, so the
//! bore's extrude is finished alone there, and the row holds that some
//! sweep's body does have such a seam.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, Evaluation, Node, NodeStanding, ProfileDoc};
use geom_core::{Interval, Sym, SymRules, Tol};

/// The pad at its certifying width (`m10_9_pins_interval`'s
/// `r2_rounded_pad` study).
fn pad(tol: Tol) -> ProfileDoc {
    crate::m10_8_r2_probes_interval::pad(3.151e3 * tol.eps(), tol).0
}

/// How many extrudes the evaluation holds with an edge whose two sides
/// are one surface record.
fn seamed_extrudes<T: geom_core::Decide + topo::AtRestPolicy>(
    doc: &ProfileDoc,
    ev: &Evaluation<T>,
) -> usize {
    ev.order
        .iter()
        .filter(|&&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
        .filter_map(|&id| ev.usable(id).ok()?.payload.output_body(0).ok())
        .filter(|framed| {
            let body = framed.body();
            body.edges().any(|(edge, _)| {
                topo::readback::edge_sides(body, edge)
                    .is_ok_and(|sides| sides.plus.surface == sides.minus.surface)
            })
        })
        .count()
}

/// The first node an evaluation refused, as its sentence.
fn first_refusal<T: geom_core::Decide + topo::AtRestPolicy>(ev: &Evaluation<T>) -> Option<String>
where
    Evaluation<T>: Sized,
{
    ev.order.iter().find_map(|id| match ev.usable(*id) {
        Err(NodeStanding::Failed { .. }) => {
            let e = crate::fixture::own_failure(ev, *id)?;
            Some(format!("node {}: {} — {:?}", id.0, e.kind, e.kind))
        }
        _ => None,
    })
}

#[test]
fn the_pads_bore_finishes_alone_at_f64() {
    let tol = Tol::witness();
    let doc = pad(tol);
    let ev: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    assert_eq!(first_refusal(&ev), None, "the pad evaluates whole at f64");
    assert!(
        seamed_extrudes(&doc, &ev) > 0,
        "the pad holds a seamed extrude at f64"
    );
}

#[test]
fn the_pads_bore_finishes_alone_at_interval() {
    let tol = Tol::witness();
    let doc = pad(tol);
    let ev: Evaluation<Interval> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    assert_eq!(
        first_refusal(&ev),
        None,
        "the pad evaluates whole at Interval"
    );
    assert!(
        seamed_extrudes(&doc, &ev) > 0,
        "the pad holds a seamed extrude at Interval"
    );
}

#[test]
fn the_pads_bore_finishes_alone_over_the_box_at_sym_interval() {
    let tol = Tol::witness();
    let doc = pad(tol);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    };
    let budget = geom_core::SymBudget {
        max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
        max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
    };
    let (refused, seamed) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let ev: Evaluation<Sym<Interval>> = evaluate(&doc, None, &CancelToken::new(), &opts, tol);
        (first_refusal(&ev), seamed_extrudes(&doc, &ev))
    })
    .0;
    assert_eq!(
        refused, None,
        "the pad evaluates whole over the box at Sym<Interval>"
    );
    assert!(
        seamed > 0,
        "the pad holds a seamed extrude at Sym<Interval>"
    );
}
