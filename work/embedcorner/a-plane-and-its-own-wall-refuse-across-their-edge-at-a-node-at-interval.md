---
id: a-plane-and-its-own-wall-refuse-across-their-edge-at-a-node-at-interval
kind: issue
title: At Interval, a plane face through a rods' node and the wall beside it refuse Uncertified across their edge, in one of two mirror solids
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: M
branch: embed/plane-and-wall-at-a-node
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

## The cause (EMBED, 2026-12-24): the wall's cell stands a rounding past its rim, and nothing reads it

Printed on main `d89e1b5780`, the pair alone. In both poses it is the pair
above.

**The refusing cell**, as built: the wall over `v ∈ [1.0000000000000129,
1.0000000074505935]`, beside its rim `v = 1`, where the wall lies at `v ≤ 1`.
The cell holds none of the face, and is presented by nothing
(`Unpresented::Local`). The plane is presented by the circle both its edges
at the node lie on, read on through the node, which the wall's carrier does
not sign. The plane's carrier has no presented wall to sign, and no other
separator is offered an unpresented face.

**Why nothing reads it.** `vacuous` reads a cell as off the face only where a
line touches it, to `few_ulps`. The walk cuts a cell on a reflex corner's own
line (`corner_cut`), but only where the line is enclosed within that touch.
- At `f64` the rim's line is a point, so the cut is `v = 1` and the cell
  touches. Handed `Interval`'s cell, `f64` does not read it either.
- At `Interval` the line is `6.9e-15` wide, so the walk halves the cell
  instead. The rim is at a quarter of this wall's height, so the halving lands
  beside it: `1.3e-14` past as built, `1.15e-14` turned. Every smaller cell on
  that cut stands there too, down to the floor.

A hundred units off, the pair holds. PR 10538 moved the wall's window by a
rounding, and the cut with it.

**It needs no node.** A rod with half its top cut away, turned about a generic
axis before the cut, refuses the same way at `Interval`.

## Closed

By ONEROUND's corner-readings unit, PR 9588. The body holds at `Interval` at
ε 1e-12, 1e-9 (the default), 1e-6 and 1e-5. Its body row asks every solid
of the grid to hold at both scalars and passes at the first three; the
list `ACROSS_THE_PLANES_EDGE`, which named both poses, is gone.

**What refused**, as built. `27v1` is the arc the wall `12v3` shares with the plane
face `13v3`: in the wall's chart the line `v = 1`, enclosed as
`[0.999999999999997, 1.0000000000000038]`, the face below it. The wall
has a reflex corner on that line. The walk cut a cell there only where the
line was enclosed no wider than `few_ulps` (`1.8e-15`), so it halved the
window at its middle instead, at `v = 1.0000000000000102`. The part above
holds none of the face, but its side stood `6.4e-15` past the line, further
than the touch reads. No deeper cut closes that gap, so every cell there
beside the arc went to the depth floor.

**What answers now.** The corner is cut at the line's own bounds, whatever
its width (`corner_cut`). The part above starts at `1.0000000000000038`:
every value of the line is at or below its side, away from the face, so it
holds none of the face. The part below ends at `0.999999999999997`, where
no value of the line lies inside it. The thin part between is read with the
line on its side.

**What was measured.** With the width limit put back on that cut alone, the
same two faces refuse again. With both allowances the empty reading still
carries taken away (the touch's and the cover's), the answer and the
walk's counts are the same, so the answer does not rest on them.
