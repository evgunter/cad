---
id: a-seam-joined-after-a-parting-is-dropped-from-the-naming
kind: issue
title: A seam that is joined after a slit's parting may be lost to the naming
status: closed
opened: 2026-12-29
closed: 2026-12-29
pr: 12237
priority: P1
cost: C
---

Not shown by a run: found by reading, after the same line in the pipeline
turned nine rows of `emit_union_borders` red on main
(`a_seam_that_a_later_step_joined_still_divides` holds that one).

## What

The naming reads a seam that a join ended from its dead edge, through
`BooleanNaming::edge_joins`, to the edge that holds it, so the dead edge has to
stay in `BooleanNaming::seam_edges`. `merge_after_parting`
(`crates/topo/src/boolean/ops.rs`) drops every dead edge from that list twice:

- after the merge of the faces that the parting made one. The edges that the
  merge itself killed are gone for good, but a seam that the output stage's
  joins ended before is dropped with them;
- after its own join stage. That is the likelier fault: a seam which that stage
  joins into another edge is dropped, and nothing reads it through the join.

## Check

A document with a slit whose parting joins a seam, and its pieces read by name.

## Done when

A row holds such a document's names, and a seam that a join ended stays listed.

## Closed (PR 12237)

Both lines are out. The likelier fault was real: three pockets on the square
with its corners in a block's walls, cut from the bottom up, gave the two copies
of each top corner two names, one of them short of a wall.
`the_copies_of_a_corner_tie_in_every_order_of_the_cuts`
(`crates/editor-core/tests/union_pinch_member_order.rs`) holds the names, and
`a_pocket_along_the_walls_cut_in_parts_is_one_pocket` (`sweep`) that both edges
along a parted line are seams.

## Closed

It was so, of both lines. BORDERS took them out for a scene of their own
(`a67e18bf1a9`, on main 2026-12-29). The scene here: a rod with one half of its
end trimmed, and a cut that trims the other half flush and slits the wall. The
halves of the top rim are then joined, and with the two lines back the joined rim
is no seam.
`a_seam_that_a_join_ended_stays_listed::a_rim_joined_after_a_parting_holds_the_cuts_seam`
holds it. No document's names were seen to go wrong by it, and none was looked
for.
