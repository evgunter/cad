//! **A block flush inside another unions and intersects over a box on
//! its slide**: the two blocks' long edges lie along each other at every
//! member, so each end a line reads of the other lies on it at every
//! width.
//!
//! **The intersection takes the `f64` build's decisions**, every one and in
//! order, with nothing undecided, which is what certifies a leaf.
//!
//! **The union is a build and not a certificate.** It leaves no point
//! undecided against a span (`curve_pair_span_on`), but its record parts
//! from the `f64` build's where two edges are not decided apart along
//! their lines (`curve_pair_pose_parallel`), and the readings that follow
//! are not compared
//! (`work/boxfinish/a-flush-unions-record-parts-over-its-slide-at-an-undecided-parallel.md`).
//!
//! Red if a closed foot's gap is read under a bound that is an unknown
//! over the box: the gap then reads up to several of the box's widths off
//! zero, and the union fails naming what it could not read
//! (`HoldingsUnread`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::eval::NodeValue;
use editor_core::{
    Bodies, CancelToken, EvalOptions, Evaluation, FreeVar, Node, ProfileDoc, evaluate,
};
use geom_core::k_stats::Role;
use geom_core::{Decide, Interval, Sign, Sym, Tol};

use crate::blocks::{block, block_on};
use crate::fixture::insert;

/// A node's record: each decision's name, sign and role, in order.
fn record<T: Decide + topo::AtRestPolicy>(node: &NodeValue<T>) -> Vec<(&'static str, Sign, Role)> {
    node.verdicts
        .iter()
        .map(|v| (v.predicate, v.sign, v.role))
        .collect()
}

#[test]
fn a_block_flush_inside_another_unions_and_intersects_over_a_box_on_its_slide() {
    let doc = ProfileDoc::empty_derived("flush-pair-over-a-box", Tol::witness());
    let (doc, a) = block(doc, (0.0, 2.0), (0.0, 1.0), 1.0);
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.0, 1.0), 0.0, 1.0);
    let members = || Bodies::spelled(vec![a.into(), b.into()]);
    let (doc, union) = insert(doc, Node::Union { members: members() });
    let (doc, common) = insert(doc, Node::Intersect { members: members() });
    let witness: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let slide = doc
        .free_vars()
        .find_map(|(id, v)| matches!(v, FreeVar::Continuous { .. }).then_some(id))
        .expect("the placement's slide");
    let w = 1e-2;
    let axes = BTreeMap::from([(slide, BoxAxis::Varying { lo: -w, hi: w })]);
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(axes))),
        ..EvalOptions::default()
    };
    let dials = SymbolicDials::default();
    let (boxed, _) =
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
            evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts, Tol::witness())
        });
    let built = |node, what: &str| {
        boxed.usable(node).unwrap_or_else(|standing| {
            panic!(
                "the {what}, slide ±{w:e}: {standing}: {:?}",
                boxed.node_error(node)
            )
        })
    };

    let got = built(common, "intersection");
    assert!(
        got.escalations.is_empty(),
        "the intersection, slide ±{w:e}, leaves nothing undecided: {:?}",
        got.escalations
    );
    let (at_f64, over_box) = (
        record(witness.usable(common).expect("the f64 build")),
        record(got),
    );
    let part = at_f64.iter().zip(&over_box).position(|(a, b)| a != b);
    assert!(
        part.is_none() && at_f64.len() == over_box.len(),
        "the intersection, slide ±{w:e}, records as the f64 build does: parts at {part:?} of {} \
         and {} ({:?} against {:?})",
        at_f64.len(),
        over_box.len(),
        part.map(|i| at_f64[i]),
        part.map(|i| over_box[i]),
    );

    let got = built(union, "union");
    let on = "curve_pair_span_on";
    assert!(
        record(got).iter().any(|(name, ..)| *name == on),
        "the union reads its points against spans"
    );
    assert!(
        !got.escalations
            .iter()
            .any(|e| e.source.predicate == Some(on)),
        "the union, slide ±{w:e}, leaves a point undecided: {:?}",
        got.escalations
    );
}
