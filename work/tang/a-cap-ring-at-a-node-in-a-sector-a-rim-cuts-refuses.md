---
id: a-cap-ring-at-a-node-in-a-sector-a-rim-cuts-refuses
kind: issue
title: a rod glued from two pieces refuses EdgesInOneSector where its cap ring passes a node in a sector the partner's rim cuts
status: open
opened: 2026-12-10
priority: P3
cost: M
---



Found by review 1 of PR 8839 (TANG U2e). Review 2 noted that it has no
row of its own.

## What

A unit rod about `y` built of two pieces, as extruded, its seams at the
nodes `±x̂`. Either two rods over `[0, 4]` united with one turned `π`
about its cross axis, or a rod over `[0, 4]` united with one over
`[−4, 0]`. Either way the circle the two pieces' caps meet in (the ring,
in the plane `y = 0`) stays an edge of the union, and passes through
each node, leaving it along `±ẑ`.

Against the steep end (a unit rod about `z` ended at `z = 2y`), whose
rim leaves the node into the sectors about `±ẑ`, the ring lies in a
sector the end's rim cuts. The node pass has no side of the end's cap
for it: it is a circle, not a line, so the sweep's line reading
(`reduce::LineSides`) does not apply. The node refuses
`NodeUnbuilt(EdgesInOneSector)`, naming the rod, in every op, both
orders, as built and re-posed, at ε 1e-9, 1e-6 and 1e-12.

It refuses on main too, and with the seams off the nodes (review 2's
measurement). Against the mouth and the foot at `z = y/2`, whose rims
cut the sectors about `±ŷ` and not the ring's, the same rods build at
their closed forms.

Pinned in
`rim_star_nodes::a_rod_of_two_pieces_through_the_nodes_builds_or_refuses_by_name`.

## What a fix needs

The ring's side of the end's cap where it leaves the node. That is the
sweep's conic × plane crossing at the node, the conic arm of what
`LineSides` records for lines. Whether that arm decides the side there
as a fact the node pass can take, or would need a new read, is not
known.

Done when the pose builds at its closed form (shared `8/3`), or refuses
a reason that names a curved edge in a cut sector.
