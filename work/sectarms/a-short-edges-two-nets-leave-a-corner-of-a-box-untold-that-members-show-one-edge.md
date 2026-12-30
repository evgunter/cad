---
id: a-short-edges-two-nets-leave-a-corner-of-a-box-untold-that-members-show-one-edge
kind: issue
title: Over a box, two copies of a very short edge on two nets are not told as one edge that some members show
status: open
opened: 2026-12-30
priority: P1
cost: E
---

Found by reading, while PR 12231 took main in. No pose has been run, and no
wrong body has been seen.

A corner's `one_edge` (`crates/topo/src/boolean/sectors.rs`) asks whether two
bounds out of one vertex are one edge. Where the box does not show it, it looks
on the record of the meeting's route for a reading that some member may answer
the other way (`PairWalkRead::shows_one_curve`). It reports the question open
where it finds one, so that the box is split.

`in_step_run` (`crates/geom-brep/src/curve_pair/walk.rs`) reads two edges on two
nets by `InStep`. It can stop before that reading:

- `RunLength`: the run is not shown longer than four escalation widths, about 40
  zeros;
- `CreaseInside`: the order of two parameters on a span is not shown, where the
  parameters themselves are boxed.

Then no `InStep` is on the record. `OneSpline` is there, past the zero for every
member, since the nets are two. So `one_edge` answers that no member shows one
edge, and leaves nothing on the record.

What could go wrong: some members show one edge, which has no side of itself.
The box has the side that its directions read, and is certified over them all.

The pose to try: the corner of `one_edge_rows.rs`,
`a_box_is_told_of_members_that_run_in_step_on_two_nets`, scaled down until its
edge is about 40 zeros long, with the length boxed about that.

## Done when

The pose has a row. Either the box is told of such members, or the row shows
why no box is certified over them.
