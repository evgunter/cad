---
id: a-loops-turn-takes-a-tight-length-where-a-loose-one-would-do
kind: issue
title: A loop's turn is held to a tight length of each spline edge, where a loose one would settle a loop that plainly turns
status: open
opened: 2026-12-24
priority: P3
cost: E
refs: [a-loops-turn-is-read-off-an-area-taken-twice-at-sixteen-pieces-a-span]
---

Found on 2026-12-24 by `sect/turn-by-sign`, measuring what its change
leaves.

The reader of a planar loop's turn (`topo` `loop_winding/turn.rs`) takes
the turn where the area is past `ε·P`. `SegmentQ::of` (`geom-brep`
`props/loop_area.rs`) bounds a spline edge's length by
`carrier_speed::length_hi`, which cuts the speed of every span into pieces
on a carrier that was just lifted to the interval scalar, so no clone
holds them.

It is taken once an edge and not once a count. On a torus united with a
block tilted by 0.05 rad (callgrind, 10⁹ instructions):

| | the reader | of it, `length_upper_bound` | the process |
|---|---|---|---|
| main's sections | 5.19 | 3.15 | 50.45 |
| `sect/fitted-spans` at `a3562ee921e` | 0.85 | 0.50 | 9.64 |

A loop that a person can see has an area many orders past `ε·P`, so there
a loose length answers alike. The tight one is still owed near the bar:
`spline_rows::a_wide_weight_arc_past_a_fast_start_is_decided` holds a loop
that a loose one refuses.

A length that costs nothing: a curve's control polygon is at least as long
as the curve wherever the weights are positive (a plane meets the curve no
oftener than the polygon), so it would bound the whole carrier, and the
tight one be read only where that one does not settle the turn.
