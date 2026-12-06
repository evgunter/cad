---
id: three-corner-readings-admit-no-far-end-of-their-other-edge
kind: issue
title: the plane's two-line corner, the vertex-alone quadrant and the spiric wall's corner admit no vertex in reach but the corner's, so a short other edge's far end refuses each
status: open
opened: 2026-12-03
priority: P3
cost: M
---


## Finding

From EMBEDCORNER's lane `embedcorner/short-other-edge` (2026-12-03),
its §5 sweep. That lane admits a corner's other edge's far end in
reach (`far_end`) in the three readings its witnesses reached:
`present_line_corner`, `present_plane_corner` and `graph_read`. The
sweep looked for a corner reading's vertex admission, grepping for
`walls_beside(`, `only(`, `alone(`, `reach_holds_only(`,
`local.vertices` and `&[v]` in the production code. It found three
more readings that admit only the corner's vertex:

- `present_plane`'s two-line corner (`pieces`, "nothing else in the
  cell": `local.vertices` all `vtx`): a corner of two line edges whose
  other line is short. Its argument is a sector cut into two convex
  pieces, not a side of a line, so the far-end argument does not carry
  over as it stands.
- `present_vertex_corner` (`reach_holds_only(.., &[v], ..)`): the
  quadrant at a vertex the pair shares alone, its curve short.
- `present_wall` (`alone`, through a corner whose other edge is a
  parallel): a spiric wall image whose parallel is short. It admits no
  wall beside at all yet (`graph_beside` reads harmonic charts only).

None has a witness: no census row traced to them refuses this way. P3
until one does.
