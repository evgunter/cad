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
refs: [a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth]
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

## Closed (2026-12-24): the wall's cell stood a rounding past its rim, and nothing read it

Printed on main `d89e1b5780`, the pair alone. In both poses it is the pair
above.

**The refusing cell**, as built: the wall over `v ∈ [1.0000000000000129,
1.0000000074505935]`, beside its rim `v = 1`, where the wall lies at `v ≤ 1`.
The cell holds none of the face, and was presented by nothing
(`Unpresented::Local`). The plane is presented by the circle both its edges
at the node lie on, read on through the node, which the wall's carrier does
not sign. The plane's carrier had no presented wall to sign, and no other
separator is offered an unpresented face.

**Why nothing read it.** `vacuous` reads a cell as off the face only where a
line touches it, to `few_ulps`. The walk cuts a cell on a reflex corner's own
line (`corner_cut`), but only where the line is enclosed within that touch.
- At `f64` the rim's line is a point, so the cut is `v = 1` and the cell
  touches.
- At `Interval` the line is `6.9e-15` wide, so the walk halves the cell
  instead. The rim is at a quarter of this wall's height, so the halving lands
  beside it: `1.3e-14` past as built, `1.15e-14` turned. Every smaller cell on
  that cut stands there too, down to the floor.

A hundred units off, the pair held. PR 10538 moved the wall's window by a
rounding, and the cut with it.

**What reads it now.** A cell apart from a line it is outside of is grown to
the line, and its boundary is read afresh. Where the grown cell holds none of
the face, neither does the cell (`off_the_face_to_a_line`). The gap is not
measured, so where the cut fell does not matter. It is the line's twin of what
PR 8032 did beside a curve.

**It needed no node.** A rod with half its top cut away, turned about a
generic axis before the cut, refused the same way at `Interval`.

**Rows**: `presentation_rows::off_a_line_rows` (`topo`), and
`a_half_cut_rods_floor_holds_wherever_its_wall_is_cut` (`sweep`, slow set). `ACROSS_THE_PLANES_EDGE` is
gone: every body of `a_node_of_one_shared_arc_is_parted_by_its_pencil` holds
at both scalars.

**Beside the rule of PR 9588** (ONEROUND, "What an enclosure lets a reader
claim"). Its code, read at `1f3cb68e80` without this mend, holds every body of
the node's row at ε 1e-9 and the half-cut rod at 1e-9 and `1.37e-12`: it cuts
a cell on a line's bound however wide the line is, so these gaps do not arise.
The cell itself, a gap past a line, is still read by nothing there, and the
mend reads it there too: the unit rows pass on that code with it, and two of
the three fail without it.

**Beside PR 10463** (EMBEDGATE, a notch at a cone's apex): it widens a cell
to a line in the same way, only where the cell holds a vertex its chart
collapses to. One reading can serve both.

**What growth costs**: nothing where it is not needed. The slow rows of
`self_intersection_proves_injectivity` under 30 s print 880 receipts, at both
scalars, and each is the same with growth and without: 265,246 splits in all.
