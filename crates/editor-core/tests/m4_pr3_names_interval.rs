//! M4 PR 3 naming tests, part 4 (spec D5): f64/Interval agreement —
//! same verdicts ⇒ IDENTICAL name tables at both scalar types (the Q1
//! genericity boundary respected). `NameTable` is scalar-independent
//! (names + arena keys), so the comparison is direct table equality
//! per node, over a boolean-and-split-bearing corpus document. The
//! corpus holds an N2 tie carried through a split and a read of one
//! of its halves, so the
//! equality also compares each tie candidate's number (N4, "A tie's
//! candidates keep their identity"), which no name digest reads.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::{
    CancelToken, EvalOptions, Evaluation, Node, ProfileDoc, RecipeNodeId, SplitHalf, names::Entry,
};
use fixture::{insert, len, on_frame, plane_on, slid, wall};
use geom_core::Interval;
use geom_core::Tol;

/// A block on its own xy, extruded `dz`.
fn block(
    doc: ProfileDoc,
    (x0, x1): (f64, f64),
    (y0, y1): (f64, f64),
    dz: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, p) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]],
    );
    insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(dz),
            slide: editor_core::straight(),
        },
    )
}

/// The corpus: an overlapping union, a through-slot subtract, a plane
/// split, and the U-cutter subtract (`m4_pr3_names_bool`'s N2 tie: two
/// cap fragments no covariant qualifier separates) split between its
/// prongs, with a read of one half — all dyadic.
fn corpus() -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("m4_pr3_names_interval", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block(doc, (0.5, 1.5), (0.0, 1.0), 1.0);
    let (doc, b) = slid(doc, a, b, [0.0; 3]);
    let (doc, _union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let (doc, c) = block(doc, (0.0, 3.0), (0.0, 3.0), 1.0);
    // The slot spans z ∈ [0.5, 1.5]: it PROTRUDES through c's top cap
    // (z = 1.0) rather than resting in its plane, so the pair is not a
    // coincidence and carries no declaration — the same shape as the
    // f64 twin (`m4_pr3_names_bool.rs`'s slot subtract).
    //
    // It used to carry one, with a comment claiming "the slot's top
    // cap lies IN c's top plane" — arithmetically false by 0.5 m. The
    // declaration survived a milestone because nothing verified it:
    // the boolean's only verify-at-use site was Union-only, and this
    // op is a Subtract. The op-door pass
    // (`boolean::verify_glued_contacts`) now checks every declared
    // pair, which is what surfaced this. Coverage is not lost: `decl_u`
    // above still exercises the declared-boolean naming path with a
    // declaration that is TRUE.
    let (doc, slot) = block(doc, (1.0, 2.0), (-1.0, 4.0), 1.0);
    let (doc, slot) = slid(doc, c, slot, [0.0, 0.0, 0.5]);
    let _ = wall; // shared helper import parity with the f64 lane
    let (doc, _sub) = insert(
        doc,
        Node::Subtract {
            from: c.into(),
            tool: slot.into(),
        },
    );
    let (doc, d) = block(doc, (4.0, 6.0), (0.0, 2.0), 2.0);
    let tool = plane_on(&doc, d, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let (doc, _split) = insert(
        doc,
        Node::Split {
            target: d.into(),
            tool,
        },
    );
    let (doc, e) = block(doc, (10.0, 14.0), (0.0, 4.0), 4.0);
    let (doc, u) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![
            (12.0, 1.0),
            (16.0, 1.0),
            (16.0, 3.0),
            (12.0, 3.0),
            (12.0, 2.5),
            (15.0, 2.5),
            (15.0, 1.5),
            (12.0, 1.5),
        ]],
    );
    let (doc, u) = insert(
        doc,
        Node::Extrude {
            profile: u.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, u) = slid(doc, e, u, [0.0, 0.0, 1.0]);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: e.into(),
            tool: u.into(),
        },
    );
    let between = plane_on(&doc, cut, [0.0, 2.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, halves) = insert(
        doc,
        Node::Split {
            target: cut.into(),
            tool: between,
        },
    );
    let above = editor_core::Operand::output(halves, SplitHalf::Above.port());
    let (doc, _above) = slid(doc, above.clone(), above, [0.0; 3]);
    doc
}

fn run<T: editor_core::test_support::AnyEvaluate>(doc: &ProfileDoc) -> Evaluation<T> {
    editor_core::test_support::evaluate_any::<T>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

#[test]
fn f64_and_interval_lanes_emit_identical_name_tables() {
    let doc = corpus();
    let ef: Evaluation<f64> = run(&doc);
    let ei: Evaluation<Interval> = run(&doc);
    assert_eq!(ef.order, ei.order);
    let ties = ef
        .order
        .iter()
        .flat_map(|id| crate::fixture::tables(&ef, *id))
        .flat_map(|t| t.iter().map(|(_, e)| matches!(e, Entry::Tied(_))))
        .filter(|tied| *tied)
        .count();
    assert!(
        ties >= 2,
        "the premise: the corpus carries a tie through the split, so candidate numbers are compared ({ties} tied rows)"
    );
    for id in &ef.order {
        let vf = ef
            .value(*id)
            .unwrap_or_else(|| panic!("f64 node {id:?} failed: {:?}", ef.stand(*id)));
        let vi = ei
            .value(*id)
            .unwrap_or_else(|| panic!("interval node {id:?} failed: {:?}", ei.stand(*id)));
        let _ = (vf, vi);
        assert_eq!(
            crate::fixture::tables(&ef, *id),
            crate::fixture::tables(&ei, *id),
            "lane disagreement at node {id:?}"
        );
    }
}
