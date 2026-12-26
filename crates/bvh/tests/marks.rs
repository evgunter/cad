//! **Each query marks the candidates it hands on** in the open
//! `k_stats` frame (`geom_core::k_stats::mark_candidates`), in the order
//! it hands them, then its end, under the site its caller names: the
//! first-turn reading
//! (`editor_core::resolve::vdiff`) reads these marks to tell two runs
//! whose pruning parted from two on one path.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to!["crates/bvh/src/", "crates/geom-core/src/k_stats.rs"];

use bvh::Bvh;
use bvh::test_support::boxed;
use geom_core::k_stats::{Bracket, MarkItem, QuerySite, SearchSite};

const NEAR: QuerySite = QuerySite::new("bvh_test_near", "the boxes near the origin");
const FAR: QuerySite = QuerySite::new("bvh_test_far", "the boxes far from the origin");

#[test]
fn a_query_marks_the_candidates_it_hands_on_then_its_end() {
    let boxes = [
        boxed([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        boxed([5.0, 5.0, 5.0], [6.0, 6.0, 6.0]),
        boxed([0.5, 0.5, 0.5], [2.0, 2.0, 2.0]),
    ];
    let tree = Bvh::build(&boxes);
    let bracket = Bracket::open();
    let hit = tree.overlapping(NEAR, &boxed([0.8, 0.8, 0.8], [0.9, 0.9, 0.9]));
    let none = tree.overlapping(FAR, &boxed([9.0, 9.0, 9.0], [9.5, 9.5, 9.5]));
    let log = bracket.finish();
    assert_eq!(hit, [0, 2]);
    assert!(none.is_empty());
    assert_eq!(
        log.marks
            .iter()
            .map(|m| (m.site, m.item))
            .collect::<Vec<_>>(),
        [
            (NEAR.site(), MarkItem::Candidate(0)),
            (NEAR.site(), MarkItem::Candidate(2)),
            (NEAR.site(), MarkItem::End),
            (FAR.site(), MarkItem::End),
        ],
        "each candidate handed on, then each query's end, under its caller's site"
    );
    assert!(log.verdicts.is_empty(), "a query decides nothing");
}

/// **A search of two trees marks that it ran and no pair**, once however
/// many it hands on.
#[test]
fn a_search_of_pairs_marks_no_pair_it_hands_on() {
    const NEAR: SearchSite = SearchSite::new("bvh_test_pairs", "the pairs whose boxes meet");
    let at = |x: f64| boxed([x, 0.0, 0.0], [x + 0.5, 1.0, 1.0]);
    let (a, b) = (
        Bvh::build(&[at(0.0), at(5.0), at(9.0)]),
        Bvh::build(&[at(9.2), at(0.2), at(0.4)]),
    );
    let bracket = Bracket::open();
    let pairs = a.searched_pairs(NEAR, &b, |i, j| (i, j) != (0, 1));
    let marks = bracket.finish().marks;
    assert_eq!(pairs, [(0, 2), (2, 0)]);
    let marks: Vec<_> = marks.iter().map(|m| (m.site, m.item)).collect();
    assert_eq!(marks, [(NEAR.site(), MarkItem::Searched)]);
}

/// **Every pair near of two trees is asked as one tree is, item by item**:
/// the marks are those of [`Bvh::within`] for each item in turn, an item
/// that nothing is near among them, and so are the pairs, at any pad.
#[test]
fn the_pairs_near_leave_the_marks_of_each_item_asked_in_turn() {
    let at = |x: f64| boxed([x, 0.0, 0.0], [x + 0.5, 1.0, 1.0]);
    let of = [at(0.0), at(50.0), at(5.0), at(9.0), at(2.0), at(-40.0)];
    let (a, b) = (
        Bvh::build(&of),
        Bvh::build(&[9.2, 0.2, 0.4, 5.9, 30.0].map(at)),
    );
    for pad in [0.0, 0.5, 3.0, -1.0, f64::NAN] {
        let bracket = Bracket::open();
        let pairs = a.pairs_within(NEAR, &b, pad);
        let marks = bracket.finish().marks;
        let bracket = Bracket::open();
        let each: Vec<_> = of
            .iter()
            .enumerate()
            .flat_map(|(i, x)| b.within(NEAR, x, pad).into_iter().map(move |j| (i, j)))
            .collect();
        assert_eq!(pairs, each, "pad {pad}");
        assert_eq!(marks, bracket.finish().marks, "pad {pad}");
    }
}

/// **A search marks that it ran and no candidate**: the record's list of
/// one is the candidates that stand.
#[test]
fn a_search_marks_no_candidate_it_hands_on() {
    const NEAR: SearchSite = SearchSite::new("bvh_test_search", "the boxes near the origin");
    let tree = Bvh::build(&[boxed([0.0; 3], [1.0; 3]), boxed([5.0; 3], [6.0; 3])]);
    let bracket = Bracket::open();
    assert_eq!(tree.searched(NEAR, &boxed([0.8; 3], [0.9; 3])), [0]);
    let marks = bracket.finish().marks;
    let marks: Vec<_> = marks.iter().map(|m| (m.site, m.item)).collect();
    assert_eq!(marks, [(NEAR.site(), MarkItem::Searched)]);
}

/// **A tree of groups marks the members it hands on, not the groups**: two
/// groups of three members each, the first group's box met by a region that
/// meets one of its members, the second's not met.
#[test]
fn a_tree_of_groups_marks_the_members_it_hands_on() {
    let members: Vec<_> = [0.0, 1.0, 2.0, 10.0, 11.0, 12.0]
        .map(|x| boxed([x, 0.0, 0.0], [x, 0.0, 0.0]))
        .to_vec();
    let tree = Bvh::build(&[
        boxed([0.0; 3], [2.0, 0.0, 0.0]),
        boxed([10.0, 0.0, 0.0], [12.0, 0.0, 0.0]),
    ]);
    let region = boxed([0.5, -1.0, -1.0], [1.5, 1.0, 1.0]);
    let bracket = Bracket::open();
    let handed = tree.overlapping_members(NEAR, &region, |g| {
        (3 * g..3 * g + 3).filter(|&k| members[k].overlaps(&region))
    });
    let marks = bracket.finish().marks;
    assert_eq!(handed, [1]);
    let marks: Vec<_> = marks.iter().map(|m| (m.site, m.item)).collect();
    assert_eq!(
        marks,
        [
            (NEAR.site(), MarkItem::Candidate(1)),
            (NEAR.site(), MarkItem::End),
        ]
    );
}
