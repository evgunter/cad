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
on the record of the meeting's route for the readings that show one curve
(`PairWalkRead::shows_one_curve`). Where one is there and every one is past the
zero over the whole box, no member shows it, and nothing goes on the record.
Otherwise the question is reported open, so that the box is split.

For two edges on two nets that reading is `InStep`. `in_step_run`
(`crates/geom-brep/src/curve_pair/walk.rs`) asks it of each stretch between two
ends, and passes a stretch over where

- `RunLength`: it is not shown longer than four escalation widths, about 40
  zeros;
- `CreaseInside`: the order of two parameters on a span is not shown.

So where `InStep` reads one stretch apart and passes over the one along which
some members are one edge, `one_edge` answers that none is. Where it passes over
every stretch the question stays open, and nothing is lost.

What could go wrong then: a member that shows one edge has no side of itself.
The box has the side that its directions read, and is certified over them all.

The pose to try: two copies of an edge about 40 zeros long, on two nets, the
length boxed about that, one of which comes back near its start, so that there
is a second stretch (`crates/topo/src/boolean/one_edge_rows.rs` has the corner).

## Done when

The pose has a row. Either the box is told of such members, or the row shows
why no box is certified over them.
