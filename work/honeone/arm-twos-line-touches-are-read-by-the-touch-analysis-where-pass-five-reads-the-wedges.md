---
id: arm-twos-line-touches-are-read-by-the-touch-analysis-where-pass-five-reads-the-wedges
kind: issue
title: Two solids' coincident line edges, and an edge in another solid's face, are read by rest::meet where unrecorded and by the wedge reading where recorded
status: open
opened: 2026-12-19
priority: P1
cost: M
---


Found by `coincident-edge-and-edge-in-face-wedges-are-read-by-two-readers`'s
lane (branch `honeone/one-wedge-reader-on-a-line`), in its re-census of
the readers of "do two materials meeting along one line overlap there".

## What

That lane put tier 3′'s own-solid questions on one reading: pass 5's
two coincident edges (`census.rs` `ee_overlap_sides` → `line_wedges`)
and pass 4's edge lying in a face of its own solid, planar or curved
(`census.rs` `edge_in_own_face`), both read through `census::wedge`
and `census::strictly_inside` (names `LINE_WEDGE`); the Boolean's result
gate (`boolean/ops.rs` `coincident_wedges_disjoint`) reads `line_wedges`
too. Between two solids the same question is still read a second way:

- Pass 5 runs over every edge pair, whatever its solids
  (`census.rs` `sweep_edge_edge` → `pair_edge_edge`), and reads a
  certified collinear overlap's sides by `line_wedges`.
- Arm 2 reads an UNRECORDED overlap between two solids as a touch site
  (`census.rs` `TouchSite::of`: `EdgeEdgeOverlap` → `TouchSite::EdgeEdge`,
  `EdgeFaceOverlap` → `TouchSite::EdgeInFace`), by `rest::meet` over two
  `Link::touch_on_edge` links at the overlap's midpoint, or the edge's
  link and the face's at each cell's middle (`TouchSite::links`), under
  the touch analysis's names (`LINK_PLANE`, `LINK_WEDGE`, …).

So whether two solids' coincident line edges overlap is read by the
wedge reading where the pair is recorded and by the touch analysis where
it is not, and the two can disagree in band. Pass 4's
`edge_in_own_face` answers `None` for an edge of another solid, "whose
touch arm 2 reads"; arm 2's records (`sweep_cross_solid_backstop`'s
`recorded`) are vertex–face and vertex–vertex rows only, so whether a
RECORDED edge–face overlap between two solids is read for sides anywhere
is unverified.

## Owed

One reading for the line touch sites, own solid or two: arm 2's
`TouchSite::EdgeEdge` and `TouchSite::EdgeInFace` verdicts through the
wedge reading (`edge_in_own_face`'s reading without its same-solid
gate, and `line_wedges`' per pair), the touch analysis keeping the
points (vertex links, `EdgeCross`), with an agreement test on the
existing arm 2 witnesses; and the recorded edge–face case above checked
and, if unread, read.
