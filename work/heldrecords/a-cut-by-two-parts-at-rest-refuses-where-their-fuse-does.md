---
id: a-cut-by-two-parts-at-rest-refuses-where-their-fuse-does
kind: issue
title: A cut by two parts at rest refuses where fusing the two does, though the seat is outside the target or each part cuts alone
status: closed
opened: 2026-12-26
closed: 2026-12-29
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

## Closed 2026-12-29: the fuse of a tool is told how the walls lie too

**The class was wider than the scene**: two like plates with rounded corners, a
rounded plate on a square one, a keyhole, a slot flush in a bar, a post tangent
inside an edge. A union of the same two parts built for each, and so did a cut
by that union.

**The cause.** `tool_parts` reads how every two solids of a group stand before
it unites any, and hands the fold those verdicts, which decides none of its own.
For two with a seat on record it handed over the record's verdict on the seat,
and nothing on the walls beside it. Walls that lie flush or tangent across the
seat then met unread, and the union refused. A union of the document decides
that itself.

**The mend.** The union of the two alone is asked, as it is of every other pair,
and gives its verdicts on all but the seat, which stays the record's. Where that
union refuses, the fold is given the seat alone, as before, and refuses only
what it meets.

`a_cut_by_two_parts_at_rest_with_flush_walls_is_the_cut_by_their_union`
(`crates/sweep/tests/an_op_never_joins_two_pieces_that_rest_on_each_other.rs`)
holds six such pairs, with the seat inside the target, outside it, and with one
part alone in it. `SEATS[2]` builds in all three poses.

What a document may still refuse is the name of a point where two rims of the
tool cross
(`work/borders/a-cut-that-keeps-a-point-its-tools-parts-make-is-not-named.md`),
and the union with a flush bridge that refuses by its record has a row of its
own (`a-union-that-merges-a-seats-face-refuses-by-its-record-and-not-its-seat`).
