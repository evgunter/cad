---
id: a-solids-material-about-an-edge-is-read-without-its-other-wall-there
kind: issue
title: A solid's material about its upright edge is read from that edge's two walls alone, so a wall of its own that the edge lies in is missed and two disjoint solids are named TouchInterference
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: censusread/solid-cells-at-an-edge
---

## Finding

An upright edge of a solid may lie in another wall of the same solid: a prism
notched to its own far wall has the tip's edge there. What the solid holds about
that edge is bounded by both. Where two solids meet along such an edge, the
census reads each side from the edge's own two walls, and names two solids that
share nothing `TouchInterference { Edge, Edge }`. All at ε 1e-9.

- **Two prisms, each notched to its own wall, side by side** over z 0 to 1. One
  has the outline (-3, 0), (3, 0), (3, 1), (0, 0), (-3, 1), and the other is that
  turned by a quarter about the origin. They touch along x = y = 0 and share
  nothing. The same of two wider pieces. Pinned, as what the census says today, in
  `prisms_notched_to_where_their_walls_cross_share_no_face_area`
  (`crates/topo/tests/a_solid_whose_faces_meet_themselves_is_cut_and_stood_on.rs`).
- **A slab and a wedge behind its wall** (the review of PR 11369). The slab is
  (-3, 0), (3, 0), (3, 3), (0.5, 3), (0, 0), (-0.5, 3), (-3, 3), and the wedge
  (0, 0), (-0.3, -1), (0.3, -1) stands beside it over z 0.2 to 0.8.

Main names the first pair `SameSideInterference` of their tops. PR 11369 ends
that, and this finding is what is left.

## Where

The finding is pushed for `Blocked::Crossing` (`crates/topo/src/census.rs`). By
reading, both ways that a site of two edges is read take the edge's own faces and
no other: `TouchSite::along_a_line` through `ee_wedges`, and `TouchSite::links`
through `Link::touch_on_edge`, which gives each side the link of `f_plus` and
`f_minus`. Which of the two answers in these scenes is not traced.

A touch at a vertex is not read so: `gather` takes every pass that the keys and
the ties put at the point. The review found that a wedge beside a tip on a slab built
by operations, whose own touches are on record, reads rightly. Whether records
cure the scenes above is not known.

## Repair shape

The solid's cells at the place (`solid_cells_at`), and the walls of each, as a
face's cone is now read from every cell of the face (`contain::face_cells_at`).

P1: a sound assembly is said to interfere, and the reading that does it takes one
cell for a solid, which is the defect that PR 11369 mended for a face. The refusal
is loud and the shape is narrow, so it is no P0.
