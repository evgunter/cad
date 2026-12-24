---
id: a-plane-and-its-own-wall-refuse-across-their-edge-at-a-node-at-interval
kind: issue
title: At Interval, a plane face through a rods' node and the wall beside it refuse Uncertified across their edge, in one of two mirror solids
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: M
---


## Finding

Found by EMBEDGATE's `embedgate/cylinder-node` (PR 9903), by its body row
`self_intersection_proves_injectivity::a_node_of_one_shared_arc_is_parted_by_its_pencil`.

**The body**: `one_arc_node_bodies(1.0, π/2)`'s "the rod less the foot". A
unit rod about `z`, turned a right angle about `x`, less a plate with a unit
rod standing on it, whose top face `z = 0` runs through both nodes
`(±1, 0, 0)`. It is two mirror solids of six faces.

**At `Interval`**, as built, the second solid refuses

    Uncertified { a: 12v3, b: 13v3, shared: Edge(27v1), arm: Departure }

in 2 to 5 s, alike at ε 1e-6, 1e-9 and 1e-12. `13v3` is a plane face of three
edges and `12v3` a cylinder wall. The first solid is `Embedded`, and so are
both at `f64`.

The same operation off the right angle (radius 0.7, 1.1 rad) and the other
three operations of the grid hold at `Interval` as built.

**Main refuses it too.** On main `43bd13e5df`, before PR 9903, the same pair
asked alone at `Interval` gives the same refusal: the same two faces, the same
edge. It is also what main's question answers for the whole solid. So it is
not PR 9903's, which reads two cylinders alone.

At `f64` the pair does not refuse: with PR 9903's reading on
`embedgate/merge-main` this body builds through the at-rest gate and both
solids are `Embedded`.

**Not traced**: which edge `27v1` is, what separates it from the mirror
solid, and why only the enclosure scalar refuses.

Not `a-turned-horn-and-a-face-across-its-edge-refuse-across-it-at-interval-at-1e-12`,
which holds at the default ε. The shape may be the same: tier 3 keeps a tie
at each node here too.

Pinned: `ACROSS_THE_PLANES_EDGE` names the bodies and poses that refuse, and
the body row is red when that list is not exact.

## Closed

ONEROUND's corner-readings unit: the walk meets an enclosure with a cell's
side as it is, and the body holds at `Interval` at ε 1e-12, 1e-9 (the
default), 1e-6 and 1e-5. Its body row now asks every solid of the grid to
hold at both scalars and passes at the first three; the list
`ACROSS_THE_PLANES_EDGE` is gone. Not traced: which of the unit's readings
decides it.
