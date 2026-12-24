---
id: the-search-for-a-spline-faces-point-is-not-proved-to-find-one
kind: issue
title: The search for a point clear of a spline face's edges is not proved to find one wherever there is one
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Filed by SCALAR's unit that reads a spline face's side at a point
(2026-12-24).

DESIGN `[topology.operators]` ("Which way a loop turns") owes a reading to
every loop that winds round a point ε or farther from each of its edges.
`topo::spline_trim::side` reads a spline face's side at such a point, and
`topo::clear_point` searches for it. **The search is not proved to find one
wherever there is one.** A face that it misses reads
`ChartSideUnread::Thin`, which today passes check 6 unread.

**None is known.** Seeded thin faces of seven families, each holding a disc
over ε, all read (`side_rows`' `seeded_thin_faces_are_read`), as do the
pockets where 4 to 40 corridors meet and the stars of 5, 9 and 40 points
that `the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge`
names for the planar reader (`a_spot_that_only_corners_touch_is_found`).

## Where one could be missed

A disc is grown from places on the edges: sixteenths of an edge at the
finest, and three ways out of each corner. The widest four are then moved
along their edges.

- **A wide spot whose touching places all fall between those looked from**,
  on edges whose best discs are not among the four that are moved.
- **Past 256 places at a level** (`LOOKED`) they are spread evenly over the
  edges, so on a loop of many edges a spot that few edges bound may have
  none of them looked from.
- **An edge that bends more than its sixteen chords show** can put the
  search's distance off. The certificate is not misled by it, and refuses.

## What would close it

For lines and arcs on a plane, the offset search that
`the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge`
describes misses nothing. On a curved sheet an edge has no such closed
form. A cover of the loops' chart box, each cell dropped once it is shown
within ε of an edge or not wound round, would be a proof either way, at a
cost that grows with the length of the edges over ε, which a thin face of a
metre's length cannot pay.
