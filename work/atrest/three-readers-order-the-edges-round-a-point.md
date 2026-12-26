---
id: three-readers-order-the-edges-round-a-point
kind: issue
title: Three machineries read how edges stand round one point, and a repair to one leaves the other two
status: open
opened: 2026-12-25
priority: P2
cost: H
---


Found by the review of ATREST's `atrest/corner-in-a-touchs-arc` lane (PR 10814).

What stands between which edges round a vertex is read in three places, each
with its own way of telling two edges that leave nearly one way:

- `crates/topo/src/ray_order.rs`, for the census and the overlap door's touches:
  every order that all the pairs allow, a touch read by the touch and a pair
  that nothing reads left open (`census.rs` `RayReader`, `touch_arc::shares`);
- `crates/topo/src/validate.rs` `wedge_holds_tied`, with `TiedPairs` read by
  `tied_vertex.rs`: one direction against a corner's two bounds, a tie broken by
  the next order;
- `crates/topo/src/star/corner.rs` `corner_holds`, behind the boolean's sectors
  and cuts: one direction against a corner's two bounds, by the turn and then
  the bend.

The last two read a sign at the vertex. In a touch's arc that sign says where the
vertex is and not which side the edge runs on, so both can err as the census did
(`work/lever/a-corner-in-a-touchs-arc-is-read-by-tangents-outside-the-census.md`
lists the readers that do). A repair to one of the three does not reach the
others.

**The shape to give**: one order of rays, `ray_order::Pairs`, that each reader
hands its own reading of a pair. `Pairs::<3>::holds` is the question that the
last two ask.

**Closes when** one of the three is left, or this row says why two have to be.
