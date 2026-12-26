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
//!   as not apart and no other member does. The others are red with a touch
//!   on the sliding edge read less its rounding alone.
//! - **A corner sliding along a slanted side.** The slanted wall takes its
//!   normal from its own profile edge, so the planes' cross product holds the
//!   box, and the chord is an identity where a point's distance from it is
//!   asked. Red with the edge's line drawn along the planes' direction.
//!
//! Turned off the axes by an angle that the document holds, the two blocks
//! certify the same way, and by a typed sine and cosine. *Not yet*: at some angles the leaning wall reads as
//! parallel to another at the nominal alone
//! (`work/boxfinish/faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open.md`),
//! and with rounded coordinates a corner stands a rounding off its line
//! (`work/boxfinish/a-corner-typed-in-rounded-coordinates-reads-off-its-line-by-the-square-of-the-box.md`).
//!
//! The blocks are off centre: centred, the middles of their long edges meet
//! at the nominal alone, and the record parts on whether they are one point.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::eval::NodeValue;
use editor_core::test_support::{against, evaluate};
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation, Formula, FreeVar,
    LoopProgram, Node, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, VarDecl, VarName,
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

/// A document whose one variable is the corner's, at `value`.
fn with_corner(value: f64) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("union-over-a-sliding-corner", Tol::witness());
    let def = VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length,
        value,
        display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: None,
    });
    let name = VarName::from_static("corner");
    step(doc, DocEdit::DeclareVar { name, def }).0
}

/// `profile` extruded by `height`.
fn extruded(
    doc: ProfileDoc,
    profile: Vec<[Formula; 2]>,
    height: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let profile = ProfileProgram {
        loops: vec![LoopProgram::polygon_expr(profile).into()],
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = insert(doc, Node::Profile(profile));
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(height),
        slide: editor_core::straight(),
    };
    insert(doc, extrude)
}

/// The union of the extruded `profile` and the block over `xs` and `ys`
/// takes the `f64` record at `corner = value` whole over `value ± half`.
fn certifies(
    profile: Vec<[Formula; 2]>,
    (value, half): (f64, f64),
    (xs, ys): ((f64, f64), (f64, f64)),
) {
    let (doc, a) = extruded(with_corner(value), profile, 1.0);
    let (doc, b) = block_on(doc, a, xs, ys, 0.0, 1.0);
    let members = Bodies::spelled(vec![a.into(), b.into()]);
    let (doc, union) = insert(doc, Node::Union { members });
    holds_one_record("the union", &doc, union, half);
}

/// `node` takes the `f64` record whole over the corner's value `± half`.
fn holds_one_record(what: &str, doc: &ProfileDoc, node: RecipeNodeId, half: f64) {
    let (tol, cancel) = (Tol::witness(), CancelToken::new());
    let witness: Evaluation<f64> = evaluate(doc, None, &cancel, &EvalOptions::default(), tol);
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
            evaluate::<Sym<Interval>>(doc, None, &cancel, &opts, tol)
        });
    let got = boxed
        .usable(node)
        .unwrap_or_else(|standing| panic!("{what}: {standing}: {:?}", boxed.node_error(node)));
    let at_f64 = record(witness.usable(node).expect("the f64 build"));
    let over_box = record(got);
    let at = at_f64.iter().zip(&over_box).position(|(a, b)| a != b);
    assert!(
        at_f64 == over_box && got.escalations.is_empty(),
        "{what}: {} open, first {:?}; parts at {at:?}, {:?} against {:?}",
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

/// A turn of 0.3 rad as its sine and cosine, formulas of the angle.
fn by_the_angle() -> [Formula; 2] {
    let angle = Formula::angle_in(0.3, quantity::RAD).unwrap();
    [Formula::sin(angle.clone()), Formula::cos(angle)].map(Result::unwrap)
}

/// `points` turned about the origin, as formulas of the turn's sine and
/// cosine.
fn turned([sin, cos]: &[Formula; 2], points: Vec<[Formula; 2]>) -> Vec<[Formula; 2]> {
    let times = |k: &Formula, of: &Formula| Formula::mul(k.clone(), of.clone()).unwrap();
    let turn = |[x, y]: [Formula; 2]| {
        let across = Formula::sub(times(cos, &x), times(sin, &y)).unwrap();
        [
            across,
            Formula::add(times(sin, &x), times(cos, &y)).unwrap(),
        ]
    };
    points.into_iter().map(turn).collect()
}

/// **The same moves certify on a pair turned off the axes**: each corner, and
/// the far side, sliding along a turned edge that both blocks lie on. Red with
/// the coordinates written as the numbers they round to.
#[test]
fn a_turned_flush_union_certifies_over_the_same_moves() {
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];
    let off = [(0.3, 0.7), (2.3, 0.7), (2.3, 1.7), (0.3, 1.7)];
    let flush = [(0.375, 0.0), (1.5, 0.0), (1.5, 1.0), (0.375, 1.0)];
    let flush_off = [(0.675, 0.7), (1.8, 0.7), (1.8, 1.7), (0.675, 1.7)];
    let corners = (0..4).map(|i| (square, vec![i], flush));
    for (outer, moved, flush) in corners.chain([(off, vec![1, 2], flush_off)]) {
        turned_pair_certifies(&by_the_angle(), outer, &moved, flush);
    }
}

/// The blocks on `outer` and `flush`, both under `turn`, united: one record
/// over `outer`'s corners `moved`, sliding along x before the turn.
fn turned_pair_certifies(
    turn: &[Formula; 2],
    outer: [(f64, f64); 4],
    moved: &[usize],
    flush: [(f64, f64); 4],
) {
    let doc = with_corner(outer[moved[0]].0);
    let (doc, a) = extruded(doc, turned(turn, rectangle(outer, moved)), 1.0);
    let (doc, b) = extruded(doc, turned(turn, rectangle(flush, &[])), 1.0);
    let still = editor_core::test_support::shift([0.0; 3]);
    let (doc, b) = against(doc, a, b, &still, Tol::witness());
    let members = Bodies::spelled(vec![a.into(), b.into()]);
    let (doc, union) = insert(doc, Node::Union { members });
    holds_one_record(&format!("corners {moved:?} moving"), &doc, union, 1e-3);
}

/// **The far side certifies with the turn's sine and cosine typed as numbers
/// too.** Their products do not fit the symbolic tier's 256-bit ring, and the
/// drive's ladder asks a wider one. Red with no ring attempt in it.
#[test]
fn a_flush_union_turned_by_a_typed_sine_certifies_over_its_far_side() {
    let turn =
        [0.295_520_206_661_339_55, 0.955_336_489_125_606].map(|k| Formula::scalar(k).unwrap());
    let outer = [(0.3, 0.7), (2.3, 0.7), (2.3, 1.7), (0.3, 1.7)];
    let flush = [(0.675, 0.7), (1.8, 0.7), (1.8, 1.7), (0.675, 1.7)];
    turned_pair_certifies(&turn, outer, &[1, 2], flush);
}

/// **One side of a block slides in its own direction beside a still block that
/// shares a corner, an edge's line or a face with it.** Each edge between the
/// moving side and the still one touches the still block at a point that
/// nothing moves, and either of the two edges may run from its sliding end.
#[test]
fn a_block_flush_on_a_still_one_certifies_over_its_side_moving() {
    type Side = (
        &'static str,
        bool,
        [(f64, f64); 4],
        f64,
        [usize; 2],
        fn((f64, f64)) -> f64,
    );
    let sides: [Side; 5] = [
        (
            "half as high, its far side",
            true,
            [(0.0, 0.0), (1.5, 0.0), (1.5, 1.0), (0.0, 1.0)],
            0.5,
            [1, 2],
            |p| p.0,
        ),
        (
            "inside a corner, its near side",
            true,
            [(1.625, 0.25), (2.0, 0.25), (2.0, 1.0), (1.625, 1.0)],
            1.0,
            [0, 1],
            |p| p.1,
        ),
        (
            "in the corner, its inner side",
            true,
            [(2.0, 1.0), (0.5, 1.0), (0.5, 0.5), (2.0, 0.5)],
            1.0,
            [1, 2],
            |p| p.0,
        ),
        (
            "common, its top side",
            false,
            [(0.0, 0.0), (2.0, 0.0), (2.0, 0.375), (0.0, 0.375)],
            0.5,
            [2, 3],
            |p| p.1,
        ),
        (
            "common, its side inside",
            false,
            [(0.5, 1.0), (0.5, 0.0), (2.5, 0.0), (2.5, 1.0)],
            0.5,
            [0, 1],
            |p| p.0,
        ),
    ];
    for (what, union, corners, height, moved, slid) in sides {
        let value = slid(corners[moved[0]]);
        let profile = |corners: [(f64, f64); 4], moved: &[usize]| {
            let along_x = slid((1.0, 0.0)) == 1.0;
            let corners = corners.into_iter().enumerate();
            let at = |i, along, v| {
                if along && moved.contains(&i) {
                    moving()
                } else {
                    len(v)
                }
            };
            let corners = corners.map(|(i, (x, y))| [at(i, along_x, x), at(i, !along_x, y)]);
            corners.collect::<Vec<_>>()
        };
        let still = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];
        let (doc, a) = extruded(with_corner(value), profile(still, &[]), 1.0);
        let (doc, b) = extruded(doc, profile(corners, &moved), height);
        let (doc, b) = against(
            doc,
            a,
            b,
            &editor_core::test_support::shift([0.0; 3]),
            Tol::witness(),
        );
        for (order, members) in [("", [a, b]), (", named first", [b, a])] {
            let members = Bodies::spelled(members.map(Into::into).to_vec());
            let node = if union {
                Node::Union { members }
            } else {
                Node::Intersect { members }
            };
            let (doc, node) = insert(doc.clone(), node);
            holds_one_record(&format!("{what}{order}"), &doc, node, 1e-3);
        }
    }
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
