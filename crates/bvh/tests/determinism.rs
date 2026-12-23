//! The tree's own idealized/realized pin (PERF-PLAN §4.4, at the
//! smallest scale): brute-force box filtering is the ten-line
//! definition of the candidate set; the tree must reproduce it
//! EXACTLY (same set, ascending order) on arbitrary inputs, and the
//! build must be bit-deterministic (same input ⇒ same `Debug` form).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Gated to the code it tests (TCOST-1). The claim is that the tree's
// candidate set IS the brute-force overlap set, in the same order, and that
// a build is bit-reproducible — so it rests on the tree's construction and
// traversal and on the box predicate they decide with. `geom-core`'s
// `linalg` and `real` are named because an `Aabb`'s corners and the
// `Bounds` bracket its arithmetic is generic over live there, and a change
// to either moves what `overlaps` answers without touching `bvh/`.
test_utils::gated_to![
    "crates/bvh/src/",
    "crates/geom-core/src/linalg/",
    "crates/geom-core/src/real.rs",
];

use bvh::test_support::{boxed, ray};
use bvh::{Aabb, Bvh};
use proptest::prelude::*;

/// The query site every call in this file marks under.
const SITE: geom_core::k_stats::QuerySite =
    geom_core::k_stats::QuerySite::new("bvh_test", "the test's query");

/// The idealized candidate set: brute-force filter, input order.
fn brute(boxes: &[Aabb], query: &Aabb) -> Vec<usize> {
    boxes
        .iter()
        .enumerate()
        .filter(|(_, b)| b.overlaps(query))
        .map(|(i, _)| i)
        .collect()
}

fn arb_box() -> impl Strategy<Value = Aabb> {
    let c = -100.0..100.0f64;
    let e = 0.0..50.0f64;
    ((c.clone(), c.clone(), c), (e.clone(), e.clone(), e))
        .prop_map(|((x, y, z), (a, b, c))| boxed([x - a, y - b, z - c], [x + a, y + b, z + c]))
}

proptest! {
    /// Realized (tree) == idealized (brute force), set AND order.
    #[test]
    fn tree_query_equals_brute_force(
        boxes in prop::collection::vec(arb_box(), 0..80),
        query in arb_box(),
    ) {
        let tree = Bvh::build(&boxes);
        prop_assert_eq!(tree.overlapping(SITE, &query), brute(&boxes, &query));
    }

    /// Same input ⇒ bit-identical tree (Debug form pins arena layout,
    /// split choices, and permutation — the D9 build determinism).
    #[test]
    fn build_is_deterministic(boxes in prop::collection::vec(arb_box(), 0..80)) {
        let a = Bvh::build(&boxes);
        let b = Bvh::build(&boxes);
        prop_assert_eq!(format!("{a:?}"), format!("{b:?}"));
    }
}

#[test]
fn empty_tree_answers_empty() {
    let tree = Bvh::build(&[]);
    assert!(tree.is_empty());
    assert_eq!(tree.overlapping(SITE, &Aabb::poison()), Vec::<usize>::new());
}

#[test]
fn poison_item_is_never_pruned() {
    let mut boxes = vec![boxed([0.0; 3], [1.0; 3]); 20];
    boxes[7] = Aabb::poison();
    let tree = Bvh::build(&boxes);
    // A query far away from every real box still returns the poison
    // item: NaN can never witness disjointness.
    let far = boxed([500.0; 3], [501.0; 3]);
    assert_eq!(tree.overlapping(SITE, &far), vec![7]);
}

#[test]
fn poison_query_returns_everything() {
    let boxes = vec![boxed([0.0; 3], [1.0; 3]); 13];
    let tree = Bvh::build(&boxes);
    assert_eq!(
        tree.overlapping(SITE, &Aabb::poison()),
        (0..13).collect::<Vec<_>>()
    );
}

#[test]
fn touching_boxes_overlap_and_identical_centroids_split_by_index() {
    // 20 identical boxes: every split falls back to the input-index
    // tie-break; the query must still return all of them, ascending.
    let boxes = vec![boxed([0.0; 3], [1.0; 3]); 20];
    let tree = Bvh::build(&boxes);
    // Touching at a corner counts as overlap (closed boxes).
    let corner = boxed([1.0; 3], [2.0; 3]);
    assert_eq!(tree.overlapping(SITE, &corner), (0..20).collect::<Vec<_>>());
}

#[test]
fn padded_grows_strictly_and_never_shrinks() {
    let b = boxed([0.0; 3], [1.0; 3]);
    let p = b.padded(0.5);
    assert!(p.min_x <= -0.5 && p.min_x > -0.5 - 1e-12);
    assert!(p.max_x >= 1.5 && p.max_x < 1.5 + 1e-12);
    // Conservative-only: a negative pad poisons rather than shrinks.
    let neg = b.padded(-0.1);
    assert!(neg.min_x.is_nan());
    assert!(neg.overlaps(&boxed([900.0; 3], [901.0; 3])));
}

/// **A NaN in one lane poisons the whole box.** The constructors spread
/// it to every bound, and every query reads a box with any NaN bound as
/// poison — overlapping, at separation zero, a ray candidate from
/// `t = 0` — however far its finite lanes lie from the other box. A ray
/// with a NaN component is poison the same way.
#[test]
fn a_nan_in_one_lane_poisons_the_whole_box() {
    let all_nan = |b: &Aabb| {
        [b.min_x, b.min_y, b.min_z, b.max_x, b.max_y, b.max_z]
            .iter()
            .all(|v| v.is_nan())
    };
    let unit = boxed([0.0; 3], [1.0; 3]);
    // Disjoint from every box below on its finite y lane alone.
    let far = boxed([0.0, 100.0, 0.0], [1.0, 101.0, 1.0]);
    let folded = Aabb::from_points([
        geom_core::Point3::new(f64::NAN, 0.0, 0.0),
        geom_core::Point3::new(f64::NAN, 1.0, 1.0),
    ])
    .unwrap();
    assert!(all_nan(&folded), "from_points: {folded:?}");
    let x_lane = boxed([f64::NAN, 0.0, 0.0], [f64::NAN, 1.0, 1.0]);
    assert!(
        all_nan(&unit.hull(&x_lane)),
        "hull: {:?}",
        unit.hull(&x_lane)
    );
    assert!(
        all_nan(&x_lane.padded(0.1)),
        "padded: {:?}",
        x_lane.padded(0.1)
    );
    // Plain data, built past the constructors, is read the same way.
    let one_bound = boxed([0.0, 0.0, 0.0], [1.0, 1.0, f64::NAN]);
    let past_far = ray([0.5, 50.0, 0.5], [1.0, 0.0, 0.0]);
    for b in [folded, x_lane, one_bound] {
        assert!(b.overlaps(&far) && far.overlaps(&b), "overlaps: {b:?}");
        assert_eq!(b.separation_lo(&far), 0.0, "separation_lo: {b:?}");
        assert_eq!(far.separation_lo(&b), 0.0, "separation_lo, flipped: {b:?}");
        assert_eq!(past_far.slab_enter(&b), Some(0.0), "slab_enter: {b:?}");
        let tree = Bvh::build(&[unit, b]);
        assert_eq!(tree.overlapping(SITE, &far), vec![1], "overlapping: {b:?}");
        assert_eq!(tree.within(SITE, &far, 0.0), vec![1], "within: {b:?}");
        let hit: Vec<usize> = tree.ray(SITE, &past_far).iter().map(|c| c.item).collect();
        assert_eq!(hit, vec![1], "ray: {b:?}");
    }
    let nan_ray = ray([f64::NAN, 50.0, 0.5], [1.0, 0.0, 0.0]);
    assert_eq!(nan_ray.slab_enter(&unit), Some(0.0), "a NaN ray component");
    // A NaN DIRECTION component, on a ray whose y lane alone misses.
    let nan_dir = ray([0.5, 50.0, 0.5], [f64::NAN, 0.0, 1.0]);
    assert_eq!(nan_dir.slab_enter(&unit), Some(0.0), "a NaN direction");
    let hit: Vec<usize> = Bvh::build(&[unit, far])
        .ray(SITE, &nan_dir)
        .iter()
        .map(|c| c.item)
        .collect();
    assert_eq!(hit, vec![0, 1], "a NaN direction, through the tree");
}

/// **Two inputs the 80-item property rows do not reach**, both asserted
/// against the same brute-force oracle above.
///
/// Neither row pins the SPLIT RULE — nothing can, from outside: a
/// query re-tests the exact item box at every leaf it reaches, so any
/// partition of the range answers the same candidate set, and a
/// changed rule shows up as tree shape and cost, not as a wrong
/// answer. What these two DO pin is the thing a partition can break
/// and a sort cannot: the permutation. A leaf range that lost an
/// item, double-counted one, or ran off its `start .. start + count`
/// window is invisible at 80 items and on distinct centroids, and is
/// exactly what the universe query below would show.
///
/// Every box here is centred on the origin, so the centroid-bounds
/// extent is zero on all three axes and the centroid term ties for
/// every pair — the input-index tie-break is the whole of the ranking.
#[test]
fn co_located_centroids_keep_the_whole_permutation() {
    let boxes: Vec<Aabb> = (0..200)
        .map(|i| {
            let e = 1.0 + f64::from(i);
            boxed([-e, -e, -e], [e, e, e])
        })
        .collect();
    let tree = Bvh::build(&boxes);
    // Inside every box, inside the outermost few only, disjoint from
    // all of them.
    for query in [
        boxed([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5]),
        boxed([190.0, 0.0, 0.0], [190.5, 0.5, 0.5]),
        boxed(
            [1.0e6, 1.0e6, 1.0e6],
            [1.0e6 + 1.0, 1.0e6 + 1.0, 1.0e6 + 1.0],
        ),
    ] {
        assert_eq!(
            tree.overlapping(SITE, &query),
            brute(&boxes, &query),
            "the tree and brute force disagree on {query:?}"
        );
    }
}

/// The same equality at a depth the 80-item rows never reach: 20 000
/// items is ~11 levels of partitioning, and the second query covers
/// every box, so it reads back the entire permutation in ascending
/// input order.
#[test]
fn a_deep_tree_answers_the_brute_force_set_and_its_whole_permutation() {
    // A deterministic spread, no rng: the three axes get different
    // extents so the split axis actually moves between levels.
    let boxes: Vec<Aabb> = (0..20_000u32)
        .map(|i| {
            let t = f64::from(i);
            let c = [
                t * 0.618_034 % 100.0,
                t * 0.414_214 % 60.0,
                t * 0.302_775 % 30.0,
            ];
            let e = 0.05 + (t * 0.1 % 0.5);
            boxed(
                [c[0] - e, c[1] - e, c[2] - e],
                [c[0] + e, c[1] + e, c[2] + e],
            )
        })
        .collect();
    let tree = Bvh::build(&boxes);
    for query in [
        boxed([10.0, 10.0, 10.0], [12.0, 12.0, 12.0]),
        boxed([-1.0, -1.0, -1.0], [101.0, 61.0, 31.0]),
        boxed([500.0, 500.0, 500.0], [501.0, 501.0, 501.0]),
    ] {
        assert_eq!(tree.overlapping(SITE, &query), brute(&boxes, &query));
    }
    let everything = boxed([-1.0, -1.0, -1.0], [101.0, 61.0, 31.0]);
    assert_eq!(tree.overlapping(SITE, &everything).len(), boxes.len());
}

/// `is_over` answers for the build input in its order and for nothing
/// else — a tree that compared its leaf permutation, or a hull per
/// item, or ignored order, would fail one of these; and poison equals
/// itself, where `PartialEq` would make a poisoned tree never its own.
#[test]
fn is_over_holds_for_the_input_bits_in_input_order_only() {
    let input: Vec<Aabb> = (0..40)
        .map(|i| {
            let f = f64::from(40 - i);
            boxed([f, -f, 0.5 * f], [f + 1.0, -f + 2.0, 0.5 * f + 3.0])
        })
        .collect();
    let tree = Bvh::build(&input);
    assert!(tree.is_over(&input));
    let mut permuted = input.clone();
    permuted.swap(3, 29);
    assert!(!tree.is_over(&permuted));
    assert!(!tree.is_over(&input[..39]));
    let mut nudged = input.clone();
    nudged[7].max_z = nudged[7].max_z.next_up();
    assert!(!tree.is_over(&nudged));
    let mut signed = input.clone();
    signed[0].min_y = -0.0;
    let mut zero = input.clone();
    zero[0].min_y = 0.0;
    assert!(
        !Bvh::build(&signed).is_over(&zero),
        "-0.0 and 0.0 are different bits"
    );
    let poisoned = vec![Aabb::poison(), input[1]];
    assert!(
        Bvh::build(&poisoned).is_over(&poisoned),
        "poison is its own bits"
    );
    assert!(Bvh::build(&[]).is_over(&[]));
}
