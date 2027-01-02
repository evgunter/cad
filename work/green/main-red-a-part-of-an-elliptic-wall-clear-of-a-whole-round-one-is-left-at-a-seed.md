---
id: main-red-a-part-of-an-elliptic-wall-clear-of-a-whole-round-one-is-left-at-a-seed
kind: issue
title: Main red at a seed (slow set): a part of an elliptic wall clear of a whole round one is not parted from it
status: open
opened: 2026-12-29
priority: P2
cost: M
---

`topo`'s `census::elliptic_gap_fuzz::a_part_of_a_turn_is_parted_as_it_stands`
(slow set, a random search) leaves one pair of 255 clear ones unparted at one
seed:

    CAD_FUZZ_SEED=0xde0ebbbbc8e78210 CAD_FUZZ_EFFORT=1 cargo nextest run -p topo --ignore-default-filter \
      -E 'test(=census::elliptic_gap_fuzz::a_part_of_a_turn_is_parted_as_it_stands)'

Drawn on main at `a991f8e054`, and red there on each replay. At fresh seeds it
is rare: 34 runs on that commit were green before it.

The assertion is `few`'s first (`crates/topo/src/census/elliptic_gap_fuzz.rs:430`):
every clear pair whose rims are parallel is to be parted. The pair left stands
0.0723 apart by the oracle. One wall is the arc 1.588 to 6.435 of an ellipse of
semi-axes 1.892 and 0.996, leaning (-1.454, -0.128); the other is a whole turn
of radius 0.957, leaning (0.435, -0.381). They share one pose, so the rims are
parallel, and the seed prints both in full. Not diagnosed: either the reading
misses a slab that parts them, or the pair stands clear in a way that no slab
along parallel rims shows, and then the row asks for too much.

**Red once more, 2026-12-30**, in the review of PR 12311, which changes nothing
that this test reads. That seed was lost. It was green after that on 61 seeds.

**And 2027-01-02**, at `CAD_FUZZ_SEED=0xe537e106ead361e1` with `CAD_FUZZ_EFFORT=1`:
1 pair of 270, 0.0516 apart by the oracle. It is the slow set of PR 11359 at
`cc932c97afe`, which changes no reading that this test calls
(`apart_from_a_wall`, and the covers of `crates/geom`). Not replayed on main.

## Done when

The test is green at that seed, and what `few` says of parallel rims is so.
