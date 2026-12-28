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
