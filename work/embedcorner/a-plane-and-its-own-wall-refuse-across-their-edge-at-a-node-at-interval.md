---
id: a-plane-and-its-own-wall-refuse-across-their-edge-at-a-node-at-interval
kind: issue
title: At Interval, a plane face through a rods' node and the wall beside it refuse Uncertified across their edge, in one of two mirror solids
status: open
opened: 2026-12-23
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

## A second pose (EMBEDGATE, 2026-12-24)

The same body, turned about a generic axis, refuses at `Interval` too since
PR 10538: the row passes at `5ff96f7bb73` (PR 10499), the merge to the kernel
crates before it, and names this pose at `c48ad44fc11`. Main at
`2c639f2277`, with PRs 8537 and 8634 in, reads the same. Its `f64` twin
holds, as every `f64` body of the row does. All at the default ε.

It refuses `Departure` across an edge between a plane face and a cylinder
wall. That it is the pair above, `12v3` and `13v3` across `27v1`, is expected,
since a rigid turn keeps the keys, and was not printed.

PR 10538 reads how far a region runs from a point from that point and not
through the world's origin, so what it changes here is rounding. **Read off
that, not traced:** the pair already stands at the edge of what is decided at
`Interval`, and rounding settles which pose falls. Why a plane face and its
own wall come so near it is this row's question.
