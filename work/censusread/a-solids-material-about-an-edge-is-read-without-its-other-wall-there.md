---
id: a-solids-material-about-an-edge-is-read-without-its-other-wall-there
kind: issue
title: A solid's material about its upright edge is read from that edge's two walls alone, so a wall of its own that the edge lies in is missed and two disjoint solids are named TouchInterference
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: M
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

## What a lane found (2026-12-29): the scenes are not sound

Neither notched prism is a solid at rest, by itself. Its tip's edge lies in its
own wall, and the wall runs on through the edge's wedge of material. The design
says that no face does (`docs/DESIGN.md` [topology], and tier 3 in
`crates/topo/README.md`: each creased sector is one edge, the sectors are
disjoint). Each prism alone, with its own touches on record, is refused at the
gate with `FaceThroughEdgeWedge`, at ε 1e-9, 1e-6 and 1.37e-12. Without them it is
refused for the records. It is the keel in the floor of
`a_face_inside_an_edges_wedge_refuses_at_tier_3_prime.rs`.

- **Which reading answers.** `TouchSite::along_a_line`, in every scene: for the two
  slivers as an edge in the other's face (`edge_in_face_sides`), for the slab and the
  wedge as two edges (`ee_wedges`). `TouchSite::links` answers only for their vertices.
- **Records cure nothing.** The solid's own touches on record add its own
  `FaceThroughEdgeWedge`, and `TouchInterference` stays. With the touches of the
  two solids on record as well, the slab and the wedge read
  `CoincidentWedgesOverlap`.
- **What the review saw read rightly is another body.** The slab with a V cut
  through it by operations is two solids, each with its own edge at the tip.

**Along a line, the walls of one edge are enough for a solid at rest.** Its cells
there have disjoint wedges, which are together all of its material about the line.
So two solids share material there just where some cell of one and some cell of the
other do, and each such pair is a site of its own. This is an argument, for planar
walls. A sweep agrees: at ε 1e-9, 121
solids at rest, each of two or three sectors about one line under one cap, 24 of
them with a sector of half a turn, whose wall runs on through the line; and beside
each a wedge on that line, 726 assemblies in both orders. All 578 that share
nothing are clean, and none of the 148 that share material is. A smaller sweep
with no half turn (102 solids, 612 assemblies) says the same at 1e-6 and 1.37e-12.

So what is left here is a name: beside a solid that is refused in any case, the
census also says that its neighbour interferes.

**The defect that this row describes is real across an edge**, where a solid at
rest may hold a point in two cells whose wedges overlap:
`a-point-read-from-some-of-its-faces-can-be-called-a-crossing` has the scene.

## Closed (2026-12-29)

The scenes are of bodies that are refused by themselves. Their row,
`prisms_notched_to_where_their_walls_cross_share_no_face_area`, says so now, and
holds each prism alone, with its touches on record, to `FaceThroughEdgeWedge`.
