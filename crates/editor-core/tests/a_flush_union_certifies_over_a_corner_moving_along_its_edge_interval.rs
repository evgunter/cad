//! **A flush union certifies over a corner that moves along its own edge.**
//! Two blocks a metre high share two long edges. The corner `(0, 1)` of the
//! outer block's profile is boxed in x, so it slides along an edge that both
//! blocks lie on, and the wall it ends leans. The union and the intersection
//! take the `f64` build's record whole and leave nothing open.
//!
//! The edges from that corner run as they did, and neither of the two
//! readings of an edge's direction is narrow on all of them. The long edge's
//! chord is as wide as the box over its length, where its two planes'
//! direction does not move. The leaning wall opens against its neighbours,
//! so the planes' direction is the wide one on its upright edges, where the
//! chord does not move. Red with either read alone.
//!
//! *Not yet*: at the other three corners the union still parts from the
//! `f64` record
//! (`work/boxfinish/a-flush-union-parts-at-three-of-the-four-corners-that-move-along-their-edge.md`).
//!
//! The blocks are off centre: centred, the middles of their long edges meet
//! at the nominal alone, and the record parts on whether they are one point.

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

/// A node's record: each decision's name, sign and role, in order.
fn record<T: Decide + topo::AtRestPolicy>(node: &NodeValue<T>) -> Vec<(&'static str, Sign, Role)> {
    node.verdicts
        .iter()
        .map(|v| (v.predicate, v.sign, v.role))
        .collect()
}

#[test]
fn a_flush_union_certifies_over_a_corner_moving_along_its_edge() {
    let corners = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];
    let w = 1e-2;
    let mut parted = Vec::new();
    let moved = 3;
    let x = corners[moved].0;
    {
        let doc = ProfileDoc::empty_derived("flush-union-over-a-corner", Tol::witness());
        let name = || VarName::from_static("corner");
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
            let x = if i == moved {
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
        let (doc, b) = block_on(doc, a, (0.375, 1.5), (0.0, 1.0), 0.0, 1.0);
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
        let axis = BoxAxis::Varying {
            lo: x - w,
            hi: x + w,
        };
        let corner = doc.var_named("corner").expect("the corner's variable");
        let opts = EvalOptions {
            param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(
                corner, axis,
            )])))),
            ..EvalOptions::default()
        };
        let dials = SymbolicDials::default();
        let (boxed, _) =
            geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
                evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts, Tol::witness())
            });
        for (node, what) in [(union, "union"), (common, "intersection")] {
            let what = format!("corner {moved}, the {what}");
            let got = boxed.usable(node).unwrap_or_else(|standing| {
                panic!("{what}: {standing}: {:?}", boxed.node_error(node))
            });
            let (at_f64, over_box) = (
                record(witness.usable(node).expect("the f64 build")),
                record(got),
            );
            if at_f64 != over_box || !got.escalations.is_empty() {
                let at = at_f64.iter().zip(&over_box).position(|(a, b)| a != b);
                parted.push(format!(
                    "{what}: {} open, {:?}; parts at {at:?}, {:?} against {:?}",
                    got.escalations.len(),
                    got.escalations.first().map(|e| e.source.predicate),
                    at.map(|i| at_f64[i]),
                    at.map(|i| over_box[i]),
                ));
            }
        }
    }
    assert!(parted.is_empty(), "{parted:#?}");
}
