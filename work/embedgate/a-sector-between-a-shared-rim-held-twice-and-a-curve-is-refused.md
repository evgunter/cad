---
id: a-sector-between-a-shared-rim-held-twice-and-a-curve-is-refused
kind: issue
title: The question refuses a chart face at a sector between a rim it holds twice and a curve
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

At the end of a rim that a chart face holds twice and the pair shares,
`injective::present_two_sides` cuts the cell along the rim's line, a part for each side.
`sector_on_its_side` first decides that the sector of the loops' visit lies on its side, from
the visit's other edge. It reads that edge's coordinate line (`Use::iso`). Where the edge is a
curve in the chart it has none, and the vertex is `Structural`: the pair is refused at every
depth. The row is
`injective::presentation_rows::every_visit_at_a_tied_edges_end_is_read_by_its_own_edges`.

A sector between two curves, which does not pass the rim, is not refused by this.

**A body that would have one, not built:** a blind bore whose sloped floor closes on a square
hole's corner. The bore's wall is tied along the hole's corner ruling, and at the ruling's end
its rim is the sloped floor's ellipse, a curve on the wall's chart.
`a_pierce_held_in_a_curved_face::a_bore_closing_on_a_square_holes_corner_builds` is the same
body with a level floor, and builds.

## Next

Build the body. Then decide the sector from the curve's own direction at the vertex, as the
corner readers do (`tangent_away`), and hold the curve to its side over the cell
(`leaves_line`).
