---
id: a-mark-in-band-reached-on-an-undecided-order-ends-a-ray-as-final
kind: issue
title: a mark in band reached on an undecided order ends a ray as final
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## The finding

A ray that stops at a mark in band ends on that mark's own margin
(`solid_contain::RayHit::unread`). Where the margin lies in the band at
every member of a leaf, the ending is final, and so is the walk's
escalation. But the count may have reached the mark only on an order it did
not have: a crossing that turns the count lies before the mark at some
members and in band of it at others. A narrower box orders the two and
answers. So the leaf is refused as a sliver where a split would decide it.

`ray_walk::Crossings::first_count_as` does put the lacking order on the
record. The door (`k_stats::read_in_turn`) reads an ending that states a
margin by that margin's flag alone, whatever else its frame holds.

It happens alike where the mark is read at once and where it waits for the
count, so it is no work of the count on demand (PR 10525), whose review
found it. No document has been seen to meet it.

## The row

`topo`'s `ray_walk::tests::a_sliver_mark_reached_on_an_undecided_order_keeps_the_question_open`
is ignored and red. PR 10501 changes how the door takes an ending, so that
an unsettled reading is never final. Run the row once that is on main: if it
is green, take its `#[ignore]` off and close this.
