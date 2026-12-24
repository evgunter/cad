//! **DOCM-1 under the Interval lane** — DM1c's row: a boss placed on a
//! face is placed at the lane scalar.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;

use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, Evaluation, Node, ProfileDoc};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Tol};
use topo::validate_closed;

fn run(
    doc: &ProfileDoc,
    prior: Option<&Evaluation<Interval>>,
    opts: &EvalOptions,
) -> Evaluation<Interval> {
    evaluate::<Interval>(doc, prior, &CancelToken::new(), opts, Tol::witness())
}

/// **The corpus document's boss is placed at the lane scalar**: the
/// boss's copy, placed on the box's top face, evaluates green at
/// `Interval`, and its bottom encloses the cap's height — where the face
/// it names lands, not a placeholder.
#[test]
fn a_boss_placed_on_a_face_is_placed_at_the_lane_scalar() {
    let cd = corpus::face_sketch::document();
    let whole = cd.result.expect("the union");
    let Some(Node::Union { members, .. }) = cd.doc.node(whole) else {
        panic!("the result is the union")
    };
    let boss = members
        .reads()
        .map(|m| cd.doc.operation_of(m.read).expect("a live member"))
        .find(|&m| matches!(cd.doc.node(m), Some(Node::Place { .. })))
        .expect("the boss's placement");
    let ev = run(&cd.doc, None, &EvalOptions::default());
    assert!(
        corpus::failures(&ev).is_empty(),
        "{:?}",
        corpus::failures(&ev)
    );
    let body = corpus::body_of(&ev, boss);
    assert_eq!(validate_closed(&body), Ok(()));
    let bottom = body
        .points()
        .map(|(_, p)| p.z.lo())
        .fold(f64::INFINITY, f64::min);
    assert!(
        (bottom - 1.0).abs() <= 1e-9,
        "the boss stands on the cap: {bottom}"
    );
}
