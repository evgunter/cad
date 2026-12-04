---
id: a-crosss-cap-and-wall-refuse-across-their-rim-at-interval
kind: issue
title: The equal rods' cross (∪, meeting axes) holds at f64 but refuses at Interval away from the nodes, at a rod's cap against its own wall across the rim, or (mirrored) between the two walls by distance
status: open
opened: 2026-12-02
priority: P2
cost: M
---

## Finding

Found by `embedchart/node-corner` (its body row
`self_intersection_proves_injectivity::a_nodes_corners_hold_and_its_lens_refuses`,
which pins it). Two equal rods with meeting axes (`node_operations`:
radius `r`, half-length `4r`, `A` about `z`, `B` about `z` turned
`θ` about `x`, each profile's arcs meeting at azimuth `0.4`) united
hold at `f64` in every pose, on the dyadic grid (`r = 1`, `θ = π/2`) and
off it (`r = 0.7`, `θ = 1.1`). At `Interval` every pose refuses, and
not at a node: on the grid `Refused(Budget { Depth 40 })` between `A`'s
cap (`z = 4`, face `1v1`) and `A`'s own wall face reaching that rim
(`5v3`), the distance walk's cells at the same rim point (cap chart
`(−0.92, −0.39)`, wall `u ∈ [π, π + 0.003]`, `v ≈ 8`); off the grid a
hundred units out `Uncertified { Departure }` across the cap's rim
edge (`6v1`); mirrored across a generic plane, `Refused(Budget { Depth
40 })` between the two walls (`3v1`, `A`'s, at `u ≈ π + 0.14`,
`v ≈ 3.75`; `10v5`, `B`'s, at `u ≈ π + 0.15`, `v ≈ 4.25`), a distance walk
near the node `N₋` but not at it. Each operand alone holds at `Interval` in the same
poses, so the union's rebuilt cap and wall faces, not the rods, are
what refuses.

The walk stopped at the node before `embedchart/node-corner` read its
corners, so this was masked, not introduced: the node's corner refused
at depth 0 first.

Not traced further: whether the pair is walked by distance because its
shared rim edge is not found near the cell (`Near::of`), or because the
`Interval` wall's window or presentation at the rim drops it. Probe
(`MEASUREMENT ONLY`, `embedchart/node-corner-measure`):
`self_intersection_proves_injectivity::tmp_node_classes` prints every
pose's verdict at both scalars, `tmp_node_operands` each operand alone
and the union's faces; run with `TMP_GATE=1` for each refusal's site.

## The difference too (embedchart/lens-pencil, 2026-12-04)

Once the lens's pencil reads `∖`'s nodes, `∖`'s two solids, each asked
alone, hold at `f64` in all eight poses (on and off the grid); at
`Interval` a solid holds or refuses `Uncertified { Departure }` across a
cap's rim (on the grid edge `6v1`, cap `1v1` against wall `8v3`; turned or
off the grid also edges `1v1`, `2v1` of the other solid's cap `2v1`). The
row `self_intersection_proves_injectivity::a_nodes_corners_hold_and_its_lens_is_parted_by_its_pencil`
(renamed from `…_and_its_lens_refuses`) pins it.
