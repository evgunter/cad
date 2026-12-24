//! **NEVER MERGE as it stands**: a reviewer's row for PR 10137 at `c911669b1`.
//!
//! A block whose far side is a dimension at ±1e-4, and one beside it, through
//! the document: each boolean takes the `f64` record whole.
//!
//! Green on `c911669b1`. On its base `a8726a0f7` the union of the two blocks
//! flush on both long sides leaves 8 readings open and parts, first at
//! `EdgePairPose::Parallel`, so that case was a gain of
//! that head. At `0ac418388f4` it is red by that one case, as on its base
//! `52cec5bb217`: 4 readings open there and 8 on the base.
//!
//! A `BoxAxis::Varying` holds offsets from the nominal, not values.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::eval::NodeValue;
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, UnitSym, VarDecl, VarName, evaluate,
};
use geom_core::k_stats::Role;
use geom_core::{Decide, Interval, Sign, Sym, Tol};

use crate::blocks::block_on;
use crate::fixture::{insert, len, step};

fn record<T: Decide + topo::AtRestPolicy>(node: &NodeValue<T>) -> Vec<(&'static str, Sign, Role)> {
    node.verdicts
        .iter()
        .map(|v| (v.predicate.name(), v.sign, v.role))
        .collect()
}

#[test]
fn review_10137_a_flush_block_certifies_over_a_moving_side() {
    let w = 1e-4;
    let mut parted = Vec::new();
    for (case, moved, span_y) in [
        ("the far side moves", vec![1, 2], (0.9, 2.2)),
        ("the far side moves, both flush", vec![1, 2], (0.7, 1.7)),
        ("one corner moves in x", vec![2], (0.9, 2.2)),
    ] {
        let corners = [(0.3, 0.7), (2.3, 0.7), (2.3, 1.7), (0.3, 1.7)];
        let x = 2.3;
        let doc = ProfileDoc::empty_derived("review-10137-moving-side", Tol::witness());
        let name = || VarName::from_static("side");
        let (doc, _) = step(
            doc,
            DocEdit::DeclareVar {
                name: name(),
                def: VarDecl::Free(FreeVar::Continuous {
                    dim: Dimension::Length,
                    value: x,
                    display_unit: UnitSym::canonical_for(Dimension::Length),
                    distribution: None,
                }),
            },
        );
        let points = corners.iter().enumerate().map(|(i, &(x, y))| {
            let x = if moved.contains(&i) {
                Formula::named(name(), Dimension::Length)
            } else {
                len(x)
            };
            [x, len(y)]
        });
        let profile = ProfileProgram {
            loops: vec![LoopProgram::polygon_expr(points)],
            ids: Vec::new(),
            on: None,
        };
        let (doc, profile) = insert(doc, Node::Profile(profile));
        let (doc, a) = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
            },
        );
        let (doc, b) = block_on(doc, a, (0.675, 1.8), span_y, 0.0, 1.0);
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
        let side = doc.var_named("side").expect("the variable");
        let axis = BoxAxis::Varying { lo: -w, hi: w };
        let opts = EvalOptions {
            param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(
                side, axis,
            )])))),
            ..EvalOptions::default()
        };
        let dials = SymbolicDials::default();
        let (boxed, _) =
            geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
                evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts, Tol::witness())
            });
        for (node, what) in [(union, "union"), (common, "intersection")] {
            let Ok(got) = boxed.usable(node) else {
                println!("ED {case}, {what}: refused {:?}", boxed.node_error(node));
                parted.push(format!("{case}, {what}: refused"));
                continue;
            };
            let (at_f64, over_box) = (
                record(witness.usable(node).expect("the f64 build")),
                record(got),
            );
            let whole = at_f64 == over_box && got.escalations.is_empty();
            let at = at_f64.iter().zip(&over_box).position(|(a, b)| a != b);
            println!(
                "ED {case}, {what}: whole {whole}, {} open {:?}, parts at {at:?} of {}: {:?} against {:?}",
                got.escalations.len(),
                got.escalations.first().map(|e| e.source.predicate),
                at_f64.len(),
                at.map(|i| at_f64[i]),
                at.map(|i| over_box[i]),
            );
            if !whole {
                parted.push(format!("{case}, {what}"));
            }
        }
    }
    assert!(parted.is_empty(), "{parted:#?}");
}
