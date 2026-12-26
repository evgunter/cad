//! **An op at the edge of a block that rests on another of its body's
//! blocks.** The two blocks are two solids of one operand, and their contact
//! is on record. The block's edge lies in the other's wall, and its own flank
//! lies on that wall. A tool with an edge on the same line, as tall as the
//! blocks, builds in the ops at its volume.
//!
//! And a meet of two solids that each hold two wedges on one line, each
//! wedge kept by the other solid's second one, records the touch that it
//! leaves.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Tol};
use std::collections::BTreeMap;
use sweep::test_support::{finished, prism_at};
use topo::test_support::meeting::{Pose, posed_boxes};
use topo::{AtRestBody, BooleanError, BooleanResult, ContactRecords};

/// The wall `[-1.4, 1.4] × [-1.4, 0]` and the block `[0, 0.5]²`, `z` 0 to 1,
/// two solids holding the record of the face they share.
fn at_rest() -> AtRestBody<f64> {
    let tol = Tol::witness();
    let z = (0.0, 1.0);
    let boxes = [[(-1.4, 1.4), (-1.4, 0.0), z], [(0.0, 0.5), (0.0, 0.5), z]];
    let bare = posed_boxes("a block at a wall", &boxes, &Pose::rest(), tol);
    let groups: BTreeMap<_, u32> = bare.solids().map(|(s, _)| s).zip(0..).collect();
    let recorded = topo::record_at_rest(
        &bare,
        &ContactRecords::default(),
        |records| {
            let census = topo::validate_pseudomanifold(&bare, records, tol);
            census.err().unwrap_or_default()
        },
        &|s| groups.get(&s).copied(),
        Band::linear(tol).unwrap(),
    );
    assert!(recorded.findings.is_empty(), "{:?}", recorded.findings);
    assert_eq!(recorded.records.face_face().count(), 1, "the seat");
    let built = topo::Built::of(bare.into_body()).recording(recorded.records);
    topo::finish(built, tol).unwrap()
}

#[test]
fn a_tool_on_the_edge_of_a_block_at_rest_builds_in_the_ops() {
    let tol = Tol::witness();
    let body = at_rest();
    let whole = 4.17;
    // Each tool's two far corners, its area, and its area inside the body.
    for (tag, p, q, area, inside) in [
        ("in the air", (-0.3, 0.8), (-0.8, 0.3), 0.275, 0.0),
        ("in the wall", (-0.3, -0.8), (0.3, -0.8), 0.24, 0.24),
        ("in the block", (0.45, 0.2), (0.2, 0.45), 0.08125, 0.08125),
    ] {
        let corners = [(0.0, 0.0), p, q].map(|(x, y)| (Point2::new(x, y), 0.0));
        let tool = finished("a tool", prism_at(corners.to_vec(), 0.0, 1.0, tol), tol);
        type Op =
            fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;
        for (op, run, want) in [
            ("∪", topo::union as Op, whole + area - inside),
            ("∩", topo::intersect as Op, inside),
        ] {
            for (order, x, y) in [("body first", &body, &tool), ("tool first", &tool, &body)] {
                let tag = format!("{tag}, {op}, {order}");
                let built = match run(x, y, tol) {
                    Ok(BooleanResult::Empty) if inside == 0.0 && op == "∩" => continue,
                    Ok(BooleanResult::Body(built)) => built,
                    got => panic!("{tag}: builds, got {got:?}"),
                };
                let volume = topo::test_support::pinned_volume(&tag, &built.body, tol).volume;
                assert!(
                    (volume - want).abs() <= 1e-9,
                    "{tag}: {volume} against {want}"
                );
                assert_eq!(
                    topo::validate_pseudomanifold(&built.body, built.contacts(), tol),
                    Ok(()),
                    "{tag}: the census"
                );
            }
        }
    }
}

/// **A meet keeps an edge that the other solid's second wedge holds.** A wall
/// with a wedge standing on it by an edge, and a wide wedge over that one with
/// a narrow one inside the wall, all four on one line: the meet is the two
/// narrow wedges, touching along the line.
#[test]
fn a_meet_of_two_wedges_with_two_records_their_touch() {
    let tol = Tol::witness();
    let up = |corners: &[(f64, f64)]| {
        let corners = corners.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
        finished("a prism", prism_at(corners.collect(), 0.0, 1.0, tol), tol)
    };
    let united = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match topo::union(a, b, tol) {
        Ok(BooleanResult::Body(b)) => b.body.clone(),
        got => panic!("the premise: {got:?}"),
    };
    let wall = up(&[(-1.4, -1.4), (1.4, -1.4), (1.4, 0.0), (-1.4, 0.0)]);
    let a = united(&wall, &up(&[(0.0, 0.0), (0.2, 0.6), (-0.2, 0.6)]));
    let wide = up(&[(0.0, 0.0), (0.5, 0.8), (-0.5, 0.8)]);
    let b = united(&wide, &up(&[(0.0, 0.0), (-0.2, -0.6), (0.2, -0.6)]));
    for (order, x, y) in [("a ∩ b", &a, &b), ("b ∩ a", &b, &a)] {
        let Ok(BooleanResult::Body(met)) = topo::intersect(x, y, tol) else {
            panic!("{order} builds a body")
        };
        let volume = topo::test_support::pinned_volume(order, &met.body, tol).volume;
        assert!((volume - 0.24).abs() <= 1e-9, "{order}: {volume}");
        assert_eq!(
            topo::validate_pseudomanifold(&met.body, met.contacts(), tol),
            Ok(()),
            "{order}: the census"
        );
    }
}
