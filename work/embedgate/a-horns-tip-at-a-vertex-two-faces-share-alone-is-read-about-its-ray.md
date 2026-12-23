---
id: a-horns-tip-at-a-vertex-two-faces-share-alone-is-read-about-its-ray
kind: issue
title: A face's horn of two arcs at a vertex the pair shares alone is read by no corner, so two plane caps meeting there refuse Structural
status: closed
opened: 2026-12-23
priority: P1
cost: E
closed: 2026-12-23
---


## Finding

The measured half of `embedcorner/a-plane-horn-of-two-arcs-is-read-by-no-corner`
(the four `rim_star_nodes` bodies): two plane caps share the node's vertex
alone, and a cap's two ellipse arcs leave it along one ray, the face between
them. `curves_corner_in` reads a corner of two curves only where they lean
apart by a decided amount, so a horn has no reading and `unread_corners`
types it `Structural`.

## The fix

`present_quadrant` reads a corner in a quadrant about the vertex and decides
all it needs for whatever axes it is given: both curves inside the quadrant,
no copy of either and no other boundary in its reach. A corner at an angle
takes its axes off the two tangents. A horn takes them either side of its one
ray (`horn_axes`), at the same two leans.

**The zero** is the vertex alone, as at any corner shared alone. No arc is
shared, so nothing runs on past the vertex.

**What parts two caps.** Each cap is presented as a narrow quadrant about its
ray, so two whose rays differ are parted at first order by a plane through
the vertex between the rays. Two along one ray are not, and stay refused.

**Horn or complement.** The loop's traversal of the first arc names the side
of it the face is on, and tier 3's tie the side the second arc is on. The
same side is the horn. The other is the face all round the two, which no
quadrant holds, and it is not read.

**What it could wrongly certify**, and what stops it: a face reaching outside
the quadrant within the cell. The boundary in reach is the two arcs, both
decided strictly inside it, so the rest of the reach holds no boundary, and
beside the vertex it is outside the face by the side above.

## Measured

With the reading on, no refusal at an unread cap corner is left in the four
`rim_star_nodes` bodies. No test turns green by it alone. What each refuses on
next (`f64`, default ε, on a probe that also has the arc horn's reading and the
stall change of PR 9959):

| test | refuses next on |
|---|---|
| `a_rods_steep_end_…` | cylinder pairs, two at a vertex and the rest along the node's ellipse |
| `a_seam_near_a_node_…` | cylinder pairs, at a vertex and along the ellipse (cut off at 700 s) |
| `a_trace_between_two_edges_…` | 12 cylinder pairs at a vertex, and 12 plane pairs whose rims run straight through it |
| `the_steep_foot_off_the_node_…` | 3 cylinder pairs, and 1 plane pair of the same kind |
