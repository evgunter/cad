---
id: a-pair-with-a-mouth-on-each-sheet-is-unread
kind: issue
title: Two tangent sheets that each run on past the other's edge are not paired, so a foot less a rod steeper than the rod's ellipses is unread where the seams stand at the nodes
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
cost: M
---

## Finding

The foot on a slab cut at `z = 2y` less a unit rod about `y` over `y ≥ 0`,
every operand as extruded: one solid touching itself at `±x̂`.
`validate_pseudomanifold` answers `BoundaryCrossesItselfUndecided`,
`Curved(Unreadable)`, at both nodes. With the seams off the nodes no vertex
is left at either and the two rims' edge–edge records pass.

At `+x̂`, in degrees from `+y` toward `+z`:

| sheet | from | to | its seam |
|---|---|---|---|
| the rod's wall | −90 | 90 | 0 |
| the foot's wall | 63 | 243 | 90 |

They share 63 to 90, and each runs on past the other's edge: the rod's
below 63, the foot's above 90. So the wedge is a mouth at both ends, one on
each sheet. `second_order::pair` asks that one of the two be a single corner
that the other holds whole, and here neither holds the other.
`second_order::joined` reads the foot's wall across its seam, and changes
nothing in this.

Pinned at `crates/sweep/tests/rim_star_nodes.rs`,
`a_rod_on_a_steep_slab_through_the_nodes_builds` (`unread_at_seams`). On
`embedgate/gate` the same test is red for this once the seams are read
across, so the gate's landing waits on it.

## Repair shape

Cut both sheets, each at the other's edge (`Link::cut_at`), and leave a
remainder of each. `second_order::kind` already reads a wedge with no pinch
from its two ends and the middle. What is new is a second remainder, and an
argument that the two remainders and the lune's two open ends bound one
material.

A wedge both of whose ends lie inside one sheet is the other shape with two
mouths: `a-pair-is-found-only-from-an-edge-of-the-running-sheet`.

Done when the pin reads as a pass, with a sheet across the lune, and across
each remainder, a crossing.

## 2026-12-24: read (EMBEDGATE)

`second_order::overlap` finds the wedge from an end of each fan and cuts both
sheets, so the lune leaves two remainders. The argument is in
`crates/topo/src/link/README.md`, "A mouth on each sheet". The foot less the
rod passes tier 3′ with the seams at the nodes. Fans that share two such
wedges, one at each end, still refuse.
