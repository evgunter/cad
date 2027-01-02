//! **A post as wide as the bore that it crosses** touches the bore's wall along
//! two lines. Each solid cuts the other's face there: the bore divides the
//! post's sides, and the post divides the wall. The contact the boolean found
//! between the two faces lands on the pieces of each that hold the line.
//!
//! Where the bore's own seams stand decides how many pieces the wall is, and
//! so none of what is built may turn on it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use crate::a_notch_that_touches_a_top_names_in_every_order::placed;
use crate::a_post_across_a_balls_rims_names_in_every_order::{made, prism};
use crate::blocks::{census_of, failure, run};
use crate::corpus::body_of;
use crate::emit_shared_rim_several::permutations;
use crate::fixture::{axes_at, insert, len};
use editor_core::{Bodies, Evaluation, LoopProgram, Node, ProfileDoc, RecipeNodeId};
use geom_core::Tol;

const BORE: f64 = 0.5;

/// The disc's seams turned by `degrees`, `height` tall from `z = from`.
fn rod(doc: ProfileDoc, degrees: f64, from: f64, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (s, c) = degrees.to_radians().sin_cos();
    let circle = LoopProgram::Circle {
        centre: [len(0.0), len(0.0)].into(),
        radius: len(BORE),
    };
    let up = axes_at([0.0, 0.0, from], [c, s, 0.0], [-s, c, 0.0]);
    prism(doc, circle, height, &up)
}

/// The box `x` by `y`, from `z.0` to `z.1`.
fn block(
    doc: ProfileDoc,
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
) -> (ProfileDoc, RecipeNodeId) {
    let outline = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    let up = axes_at([0.0, 0.0, z.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    prism(doc, LoopProgram::polygon(outline).unwrap(), z.1 - z.0, &up)
}

/// The 1 × 1 post, 4 long, along the direction `degrees` from x.
fn post(doc: ProfileDoc, degrees: f64) -> (ProfileDoc, RecipeNodeId) {
    let (s, c) = degrees.to_radians().sin_cos();
    let square = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let along = axes_at([-2.0 * c, -2.0 * s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]);
    prism(doc, LoopProgram::polygon(square).unwrap(), 4.0, &along)
}

fn volume(ev: &Evaluation<f64>, node: RecipeNodeId) -> f64 {
    let tol = Tol::witness();
    let body = topo::test_support::finished("a result", body_of(ev, node), tol);
    topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the measured body")
        .met()
        .expect("the measured body")
        .volume
}

/// `node` built, sound over its own records, with volume `want`.
fn holds(label: &str, ev: &Evaluation<f64>, node: RecipeNodeId, want: f64) {
    assert!(
        failure(ev, node).is_none(),
        "{label}: {:?}",
        failure(ev, node)
    );
    let got = volume(ev, node);
    assert!((got - want).abs() < 1e-6, "{label}: {got} against {want}");
    census_of(ev, node).unwrap_or_else(|e| panic!("{label}: {e:?}"));
}

/// The 2 × 2 × 2 block bored from `z = from` up, with the bore's seams turned,
/// and the post at an angle: each less the other, and the two joined in both
/// orders, whose names are one table.
#[test]
fn it_cuts_and_joins_wherever_the_seams_stand() {
    for (from, seams, turned) in [
        (-1.5, 0.0, 0.0),
        (-1.5, 30.0, 0.0),
        (-1.5, 45.0, 0.0),
        (-1.5, 90.0, 0.0),
        (-1.5, 30.0, 15.0),
        (0.0, 30.0, 0.0),
    ] {
        let label = format!("a bore from {from}, seams at {seams}, post at {turned}");
        let doc = ProfileDoc::empty_derived("a post as wide as the bore", Tol::witness());
        let (doc, whole) = block(doc, (-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0));
        let (doc, drill) = rod(doc, seams, from, 3.0);
        let (doc, bored) = insert(doc, made("cut", &[whole, drill]));
        let (doc, post) = post(doc, turned);
        let (doc, slotted) = insert(doc, made("cut", &[bored, post]));
        let (doc, notched) = insert(doc, made("cut", &[post, bored]));
        let (doc, joined) = insert(doc, made("joined", &[bored, post]));
        let (doc, other) = insert(doc, made("joined", &[post, bored]));
        let ev = run(&doc);

        // The post inside the block, whose two walls it leaves by, less what of
        // it the bore took.
        let in_block = 2.0 / turned.to_radians().cos();
        let bored_out = PI * BORE * BORE * (0.5 - from.max(-0.5));
        let common = in_block - bored_out;
        let left = 8.0 - PI * BORE * BORE * (1.0 - from.max(-1.0));
        holds(
            &format!("{label}, bored less post"),
            &ev,
            slotted,
            left - common,
        );
        holds(
            &format!("{label}, post less bored"),
            &ev,
            notched,
            4.0 - common,
        );
        for node in [joined, other] {
            holds(&format!("{label}, joined"), &ev, node, left + 4.0 - common);
        }
        assert_eq!(placed(&ev, joined), placed(&ev, other), "{label}: joined");
    }
}

/// The rod itself and a post as wide, not bored first: two tools of one cut,
/// and joined with the block that they stand in, in every order. The post
/// divides the rod's wall and the rod the post's sides where the two are fused.
#[test]
fn a_rod_and_a_post_as_wide_are_tools_in_either_order() {
    let doc = ProfileDoc::empty_derived("a rod and a post as wide", Tol::witness());
    let (doc, whole) = block(doc, (-0.7, 2.0), (-2.0, 2.0), (-1.0, -0.1));
    let (doc, pin) = rod(doc, 0.0, -1.0, 2.0);
    let (mut doc, post) = block(doc, (-0.1, 0.1), (-0.5, 0.5), (-2.0, 2.0));
    // What the rod and the post share, of each unit of height.
    let shared = 2.0 * (0.1 * f64::sqrt(0.24) + 0.25 * f64::asin(0.2));
    let disc = PI * BORE * BORE;
    let taken = 0.9 * (disc + 0.2 - shared);
    let left = 2.7 * 4.0 * 0.9 - taken;
    let both = 2.0 * disc + 0.8 - 2.0 * shared;

    let mut cuts = Vec::new();
    for tools in [[pin, post], [post, pin]] {
        let (next, node) = insert(
            doc,
            Node::Subtract {
                from: whole.into(),
                tool: Bodies::spelled(tools.map(Into::into).to_vec()),
            },
        );
        doc = next;
        cuts.push((format!("cut by {tools:?}"), node, left));
    }
    let mut joins = Vec::new();
    let members = [whole, pin, post];
    for order in permutations(&[0, 1, 2]) {
        let order: Vec<_> = order.into_iter().map(|i| members[i]).collect();
        let (next, node) = insert(doc, made("joined", &order));
        doc = next;
        joins.push((format!("joined as {order:?}"), node, left + both));
    }
    let ev = run(&doc);
    for alike in [cuts, joins] {
        let first = alike[0].1;
        for (label, node, want) in &alike {
            holds(label, &ev, *node, *want);
            assert_eq!(placed(&ev, first), placed(&ev, *node), "{label}");
        }
    }
}
