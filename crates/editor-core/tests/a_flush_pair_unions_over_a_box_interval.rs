//! **A block flush inside another unions and intersects over a box on
//! its slide**: the two blocks' long edges lie along each other at every
//! member, so each end a line reads of the other lies on it at every
//! width, and the build over the box records each such gap as the `f64`
//! build does.
//!
//! It is a build and not a certificate, and only the gap's readings
//! (`CarrierRead::Gap`) are compared. Both nodes' records part from the
//! `f64` build's at `point_in_loop_arm`, and the union leaves other
//! questions undecided over the box (`curve_pair_meet_same`,
//! `curve_pair_pose_parallel`).
//!
//! Red if a closed foot's gap is read under a bound: the gap then reads
//! up to several of the box's widths off zero, and the node fails naming
//! what it could not read (`HoldingsUnread`).
//!
//! **A die's pip subtracts over a box on its slide**: past the gap, the
//! section site's foot is a closed one with no reach, so its residual is
//! read alone and is zero at every member. Red if it is read under a bound
//! that is an unknown over the box: the `Subtract` refuses at
//! `section_site_foot_along`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::eval::NodeValue;
use editor_core::{
    Bodies, CancelToken, EvalOptions, Evaluation, FreeVar, Node, ProfileDoc, RecipeNodeId, evaluate,
};
use geom_core::{Decide, Interval, Sign, Sym, Tol};

use crate::blocks::{block, block_on};
use crate::fixture::insert;

/// The signs a node's record holds under `predicate`, in order.
fn signs<T: Decide + topo::AtRestPolicy>(node: &NodeValue<T>, predicate: &str) -> Vec<Sign> {
    let signs: Vec<Sign> = node
        .verdicts
        .iter()
        .filter(|v| v.predicate == predicate)
        .map(|v| v.sign)
        .collect();
    assert!(!signs.is_empty(), "the node read {predicate}");
    signs
}

/// **Each of `nodes` builds over the first continuous variable's box of
/// half-width `w`**, and each of `readings` is decided there and recorded
/// with the signs the `f64` build records, in its order.
fn builds_over_its_slide(
    doc: &ProfileDoc,
    nodes: &[(RecipeNodeId, &str)],
    readings: &[&str],
    w: f64,
) {
    let witness: Evaluation<f64> = evaluate(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let slide = doc
        .free_vars()
        .find_map(|(id, v)| matches!(v, FreeVar::Continuous { .. }).then_some(id))
        .expect("the placement's slide");
    let axes = BTreeMap::from([(slide, BoxAxis::Varying { lo: -w, hi: w })]);
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    let dials = SymbolicDials::default();
    let (boxed, _) =
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
            evaluate::<Sym<Interval>>(doc, None, &CancelToken::new(), &opts, Tol::witness())
        });
    for &(node, what) in nodes {
        let got = boxed.usable(node).unwrap_or_else(|standing| {
            panic!(
                "the {what}, slide ±{w:e}: {standing}: {:?}",
                boxed.node_error(node)
            )
        });
        let escalations = &got.escalations;
        for &reading in readings {
            assert!(
                !escalations
                    .iter()
                    .any(|e| e.source.predicate == Some(reading)),
                "the {what}, slide ±{w:e}, leaves {reading} undecided: {escalations:?}"
            );
            assert_eq!(
                signs(witness.usable(node).expect("the f64 build"), reading),
                signs(got, reading),
                "the {what}, slide ±{w:e}, records {reading} as the f64 build does"
            );
        }
    }
}

#[test]
fn a_block_flush_inside_another_unions_and_intersects_over_a_box_on_its_slide() {
    let doc = ProfileDoc::empty_derived("flush-pair-over-a-box", Tol::witness());
    let (doc, a) = block(doc, (0.0, 2.0), (0.0, 1.0), 1.0);
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.0, 1.0), 0.0, 1.0);
    let members = || Bodies::spelled(vec![a.into(), b.into()]);
    let (doc, union) = insert(doc, Node::Union { members: members() });
    let (doc, common) = insert(doc, Node::Intersect { members: members() });
    builds_over_its_slide(
        &doc,
        &[(union, "union"), (common, "intersection")],
        &[geom::CarrierRead::Gap.key()],
        1e-2,
    );
}

#[test]
fn a_dies_pip_subtracts_over_a_box_on_its_slide() {
    let doc = crate::corpus::die_pips::document().doc;
    let pip = doc
        .ids()
        .iter()
        .copied()
        .find(|&id| matches!(doc.node(id), Some(Node::Subtract { .. })))
        .expect("the die's pip");
    // A thousand tolerances, and no wider than a micrometre: over a box
    // some ten times wider at either cap, readings second order in it
    // leave the zero and the pip refuses there instead
    // (`the-dies-pip-refuses-past-ten-micrometres-on-second-order-readings`).
    let w = (1e3 * Tol::witness().eps()).min(1e-6);
    builds_over_its_slide(
        &doc,
        &[(pip, "pip")],
        &[geom::CarrierRead::Gap.key(), "section_site_foot_along"],
        w,
    );
}
