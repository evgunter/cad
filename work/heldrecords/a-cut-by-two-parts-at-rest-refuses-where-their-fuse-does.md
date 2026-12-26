---
id: a-cut-by-two-parts-at-rest-refuses-where-their-fuse-does
kind: issue
title: A cut by two parts at rest refuses where fusing the two does, though the seat is outside the target or each part cuts alone
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by `atrest/seats-that-share-a-rim`, run.

**The scene.** `SEATS[2]` of `crates/sweep/tests/common/arc_seats.rs`: a bar
`9 × 1` with one round corner lying across a bar `10 × 1`, the round corner
tangent to a flush side of the lower one. A block less the two, as one operand.

**What it says**: `ToolFuseRefused`, "an edge of the first operand touches or
crosses a curved face of the other operand away from that face's edges", with
the recourse to move the geometry. So it is in all three poses of
`a_cut_by_two_bars_at_rest_leaves_no_crack_at_their_seat`:

- the seat inside the target. Before the at-rest census recorded this seat the
  cut refused too, by `TouchesItself`, whose recourse was to cut with one part
  at a time. That works still, and is no longer said;
- **the seat outside the target**: this cut *built* while the seat was off the
  record, since the two tools were read as they stand.

**Why.** `tool_material` (`crates/topo/src/boolean/nary.rs`) unites the solids
of a cut's tool that rest on each other (`crates/topo/README.md`,
`[topo.cut-material]`), and a fuse that refuses refuses the cut. The at-rest
census records this seat since that unit, so more tools take that way.

Two ways out, neither weighed: read the tool's solids one at a time where the
fuse refuses, or fuse only those whose seat meets the target. The least is that
the refusal says to cut with one part at a time.

A neighbour: a union that merges this seat's face with a flush bridge refuses
by `CarryRefused` ("whether record 0's touch is on ... could not be read") where
it refused by the seat (`a_seat_merged_with_a_flush_bridge_still_refuses`).
