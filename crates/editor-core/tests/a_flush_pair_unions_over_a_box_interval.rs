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

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::eval::NodeResult;
use editor_core::{
    Bodies, CancelToken, EvalOptions, Evaluation, FreeVar, Node, ProfileDoc, evaluate,
};
use geom_core::{Decide, Interval, Sign, Sym, Tol};

use crate::blocks::{block, block_on};
use crate::fixture::insert;

/// The signs a node's record holds of the gaps it read, in order.
fn gaps<T: Decide + topo::AtRestPolicy>(node: Option<&NodeResult<T>>) -> Vec<Sign> {
    let signs: Vec<Sign> = node
        .and_then(NodeResult::verdicts)
        .expect("a built node holds its record")
        .iter()
        .filter(|v| v.predicate == geom::CarrierRead::Gap.key())
        .map(|v| v.sign)
        .collect();
    assert!(!signs.is_empty(), "the node read a gap");
    signs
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
    for (node, what) in [(union, "union"), (common, "intersection")] {
        let got = boxed.result(node).expect("evaluated");
        assert!(
            matches!(got, NodeResult::Ok(_)),
            "the {what}, slide ±{w:e}: {got:?}"
        );
        let escalations = got.escalations().expect("a built node holds its record");
        assert!(
            !escalations
                .iter()
                .any(|e| e.source.predicate == Some(geom::CarrierRead::Gap.key())),
            "the {what}, slide ±{w:e}, leaves a gap undecided: {escalations:?}"
        );
        assert_eq!(
            gaps(witness.result(node)),
            gaps(Some(got)),
            "the {what}, slide ±{w:e}, records each gap as the f64 build does"
        );
    }
}
