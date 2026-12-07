---
id: a-planes-four-walls-at-one-vertex-are-read-by-no-presentation
kind: issue
title: A plane face pinched at a vertex, four walls there, is read by no presentation: its two sectors lie on both sides of each shared curve, so rims crossing on tangent walls refuse at the both-stuck return
status: dispatched
branch: embedchart/plane-four-walls
opened: 2026-12-03
priority: P1
cost: H
refs: [a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart]
---

## Finding

Left by `embedchart/both-shared` (the both-shared corner unit), which read the
corner of two shared arcs on the partner's side. A plane face pinched at a
vertex `V` holds four walls there: two arcs of one curve shared with one
partner, two of another curve shared with another. `curved_walls` asks
`corner_of` of two walls only, and `beside_wall` of three, so the cell is
`beside_curve`'s unread corner at `V`, `Structural`, at every depth.

Witness: `sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op`
(18 refused asks of 180). On main they refused at depth 0 against the
cylinder's both-shared corner; with that corner read (one conic, no `past`)
the pair splits and refuses at depth 4, both stuck, where the cylinder's
cell holds one of the two arcs and is read past it, against the plane's
four walls. The same plane side is the `Interval` refusal of
`a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold`, with the
wall's corner (`a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run`).

## Why no corner reading takes it

Read from the rims' geometry, not traced at a presentation: the face's two
sectors at `V` lie on both sides of each shared curve (inside the first rim
and outside the second, and the reverse), so no presentation
whose zero is one curve with the face on one side of it holds the cell, and
the corner readings' step 1 (every wall in reach decided strictly on the
read edge's face side) refuses the other sector's walls, which meet the
curve at `V`.

A reading would present the cell as a `Pair`: the rectangle on each side of
the shared curve, each piece with the curve as its zero. That is a superset
of the face in the cell whatever the walls do, but it is a new promise for
a curved zero (the face no longer on one side of it), and the corner
readings' argument that the run in the rectangle lies on the shared cell
would have to be made without `beside_of`'s walls. Each piece pair is then
asked under its own graph.
