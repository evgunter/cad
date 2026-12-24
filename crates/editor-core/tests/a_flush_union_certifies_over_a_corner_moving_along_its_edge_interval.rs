//! **A union certifies over a corner that slides along its own edge.** Two
//! blocks a metre high, through extrusions, one dimension of the first one's
//! profile boxed. The union takes the `f64` build's record whole over the box
//! and leaves nothing open.
//!
//! What moves along an edge leaves its direction, though the vertices' chord
//! over the box is wide. The two cases need the two readings of that
//! direction, one each:
//!
//! - **A corner, or a whole side, sliding along an edge that both blocks lie
//!   on.** The edge's two planes do not move, and the chord does. Red with the
//!   bare chord read. Two corners at `x = 2` are red with two edges' gap read
//!   along the first alone, where the nominal reads a pair half a metre apart
//!   as not apart and no other member does. Three of the five are red with an
//!   edge that stands on the sliding one read from the sliding end alone.
//! - **A corner sliding along a slanted side.** The slanted wall takes its
//!   normal from its own profile edge, so the planes' cross product holds the
//!   box, and the chord is an identity where a point's distance from it is
//!   asked. Red with the edge's line drawn along the planes' direction.
//!
//! *Not yet*: with both blocks turned off the axes no box certifies
//! (`work/boxfinish/a-flush-union-turned-off-the-axes-certifies-over-no-box.md`).
//!
//! The blocks are off centre: centred, the middles of their long edges meet
//! at the nominal alone, and the record parts on whether they are one point.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::eval::NodeValue;
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, UnitSym, VarDecl, VarName,
};
use geom_core::decision::Predicate;
use geom_core::k_stats::Role;
use geom_core::{Decide, Interval, Sign, Sym, Tol};

use crate::blocks::block_on;
use crate::fixture::{insert, len, step};

/// A node's record: each decision's name, sign and role, in order.
fn record<T: Decide + topo::AtRestPolicy>(node: &NodeValue<T>) -> Vec<(Predicate, Sign, Role)> {
    node.verdicts
        .iter()
        .map(|v| (v.predicate, v.sign, v.role))
        .collect()
}

/// The dimension that the profile's moving corner is written in.
fn moving() -> Formula {
    Formula::named(VarName::from_static("corner"), Dimension::Length)
}

/// The union of the extruded `profile` and the block over `xs` and `ys`
/// takes the `f64` record at `corner = value` whole over `value ± half`.
fn certifies(
    profile: Vec<[Formula; 2]>,
    (value, half): (f64, f64),
    (xs, ys): ((f64, f64), (f64, f64)),
) {
    let doc = ProfileDoc::empty_derived("union-over-a-sliding-corner", Tol::witness());
    let def = VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length,
        value,
        display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: None,
    });
    let name = VarName::from_static("corner");
    let (doc, _) = step(doc, DocEdit::DeclareVar { name, def });
    let profile = ProfileProgram {
        loops: vec![LoopProgram::polygon_expr(profile)],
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
    let (doc, b) = block_on(doc, a, xs, ys, 0.0, 1.0);
    let members = Bodies::spelled(vec![a.into(), b.into()]);
    let (doc, union) = insert(doc, Node::Union { members });
    let (tol, cancel) = (Tol::witness(), CancelToken::new());
    let witness: Evaluation<f64> = evaluate(&doc, None, &cancel, &EvalOptions::default(), tol);
    // The axis is offsets from the variable's value.
    let axis = BoxAxis::Varying {
        lo: -half,
        hi: half,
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
            evaluate::<Sym<Interval>>(&doc, None, &cancel, &opts, tol)
        });
    let got = boxed
        .usable(union)
        .unwrap_or_else(|standing| panic!("{standing}: {:?}", boxed.node_error(union)));
    let at_f64 = record(witness.usable(union).expect("the f64 build"));
    let over_box = record(got);
    let at = at_f64.iter().zip(&over_box).position(|(a, b)| a != b);
    assert!(
        at_f64 == over_box && got.escalations.is_empty(),
        "{} open, first {:?}; parts at {at:?}, {:?} against {:?}",
        got.escalations.len(),
        got.escalations.first().map(|e| e.source.predicate),
        at.map(|i| at_f64[i]),
        at.map(|i| over_box[i]),
    );
}

/// The first block's profile, `corners`, the x of those `moved` the boxed
/// dimension.
fn rectangle(corners: [(f64, f64); 4], moved: &[usize]) -> Vec<[Formula; 2]> {
    let x = |i, x| {
        if moved.contains(&i) { moving() } else { len(x) }
    };
    let corners = corners.into_iter().enumerate();
    corners.map(|(i, (at, y))| [x(i, at), len(y)]).collect()
}

#[test]
fn a_flush_union_certifies_over_a_corner_moving_along_its_edge() {
    let corners = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];
    for (moved, (x, _)) in corners.into_iter().enumerate() {
        let profile = rectangle(corners, &[moved]);
        certifies(profile, (x, 1e-3), ((0.375, 1.5), (0.0, 1.0)));
    }
}

#[test]
fn a_flush_union_certifies_over_a_side_moving_along_both_its_edges() {
    let corners = [(0.3, 0.7), (2.3, 0.7), (2.3, 1.7), (0.3, 1.7)];
    let profile = rectangle(corners, &[1, 2]);
    certifies(profile, (2.3, 1e-3), ((0.675, 1.8), (0.7, 1.7)));
}

#[test]
fn a_union_across_a_slanted_wall_certifies_over_a_corner_sliding_along_it() {
    // The side from (1 + 3k, 1 + 4k) back to (1, 1) runs one way for any k.
    let slid = |by: f64| {
        let along = Formula::mul(Formula::scalar(by).unwrap(), moving()).unwrap();
        Formula::add(along, len(1.0)).unwrap()
    };
    let profile = vec![
        [len(1.0), len(1.0)],
        [len(5.0), len(1.0)],
        [slid(3.0), slid(4.0)],
    ];
    certifies(profile, (1.0, 1e-4), ((1.0, 3.0), (2.5, 3.0)));
}

/// Review row of PR 10873. **The inner block's side slides, and its corner on
/// the outer block's stays**: the sliding edges start at their moving ends.
/// Main certifies it; red where the pair is read along the sliding edge too.
#[test]
fn a_union_inside_a_corner_certifies_over_the_inner_blocks_sliding_side() {
    let corners = [(1.625, 0.25), (2.0, 0.25), (2.0, 1.0), (1.625, 1.0)];
    let y = |i: usize, y| if i < 2 { moving() } else { len(y) };
    let corners = corners.into_iter().enumerate();
    let profile = corners.map(|(i, (x, at))| [len(x), y(i, at)]).collect();
    certifies(profile, (0.25, 1e-3), ((0.0, 2.0), (0.0, 1.0)));
}
