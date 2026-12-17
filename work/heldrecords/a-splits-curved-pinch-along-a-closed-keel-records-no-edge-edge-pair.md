---
id: a-splits-curved-pinch-along-a-closed-keel-records-no-edge-edge-pair
kind: issue
title: A split whose two pieces touch along a closed curved keel mints two coincident circles and records no edge-edge pair, which tier 3 prime refuses
status: closed
opened: 2026-11-23
priority: P1
cost: M
closed: 2026-12-08
---

Found by `heldrecords/split-on` (plan step 3).

## What

`crates/sweep/tests/a_curved_keel_in_the_plane.rs` `keeled_round`: the
full annulus less the full V, split by `y = 1`. Read from the V's side
(the plane's normal `−y` below, `+y` above), that side is two pieces
touching along the keel's circle, each holding its own closed circle
edge there. The split records neither pair: its slit records come from
a tree's slit (`crates/topo/src/splitting/join.rs` `Tree::slit`, which a
closed edge is not part of) and its pinch records from line edges
sharing both end point keys (`finish.rs` `Sides::minted_contacts`,
`on_lines`). Measured on `heldrecords/split-on` at the default ε, the
tip at 0 and `±0.6 ε`: `validate_pseudomanifold` on that side against its
records refuses `UnrecordedContact { EdgeEdgeOverlap }` on the two
circles, and `CensusUndecidable` beside it. The side passes tier 3 and
the split's gate, which confirms records and searches for none
(`the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`).

## Direction

The split records two closed curved edges over one operand edge ON the
plane as it does a slit's arcs, citing that edge's `SplitOn` row: read
which side edges lie over the operand's closed edge (the join's `closed`
halves on each loop), and record each pair one side holds. The
`CensusUndecidable` beside it is its own reading, to be measured once
the pair is recorded.

## Re-banded P2 → P1 (2026-12-07, HELDRECORDS `heldrecords/split-3prime-gate`)

It blocks two P1 rows, `the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime`
and `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`,
and a blocker takes the band of what waits on it (`work/README.md`).

## 2026-12-08 — closed by `heldrecords/split-records` (PR 8743)

The join's `closed` lists are empty here: each of the V side's two pieces bounds its own section polygon at the circle, and each polygon has the operand keel on one loop and a minted circle facing it on the other. `finish::keel_pairs` reads that face-off from every completed section, for any curved keel lying in the plane, closed or open (the 270° annulus less the whole V, an arc open at both end faces, was the sweep's sibling), and records the pair citing the keel's `SplitOn` row. The `CensusUndecidable { MayOverlap }` beside it is the census's cross-solid curved reading, `work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md` (evidence added there), pinned in `a_curved_keels_two_copies_are_recorded_on_the_vs_side`.
