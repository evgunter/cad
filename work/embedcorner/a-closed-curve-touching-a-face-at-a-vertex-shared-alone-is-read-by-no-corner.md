---
id: a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner
kind: issue
title: A closed edge whose one vertex another face touches alone (a plane touching a bore's rim at its seam) is read by no corner: the vertex-alone pair refuses Departure
status: open
opened: 2026-12-04
priority: P1
cost: M
---


## Finding

Found tracing the lens unit (`a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner`)
through the census door (`embedcorner/lens-second-order-measure`, `TMP_LENS`).

A plane touching a bore's rim splits the tube. On the half away from the cap:
- the bore wall's section ellipse is one closed edge (`16v1`, `6v3→6v3`, or
  `15v1` at `2v1`) at the touch point `P`;
- the wall's seam line (`1v1`) ends at `P`;
- the cap's segment touches the wall at `P` alone.

The pair of the wall and the segment, near `P` alone, refuses
`Uncertified { Vertex(P), Departure }` after 260 discharges. The segment is
presented with its corner at `P` (`Zero::Point`, or a `Pair` of them). The
wall is `Local` at every depth: `corner_of` makes no corner of a closed edge
(`re.ends[0] == re.ends[1]`), and no vertex-alone corner reading reads a
closed curve's join against the seam line.

## Evidence

`split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`
and `…_at_its_seam_…`:
- 8 and 4 asks refuse `Vertex(6v3)` / `Vertex(2v1)` `Departure`;
- unchanged by the lens reading;
- e.g. `1v9` (cylinder: `1v1` `1v1→6v3`, `16v1` `6v3→6v3`) against `4v1`
  (plane: `11v5`, `13v5` at `6v3`).

## What a fix needs

A vertex-alone corner of a closed curve's join and a line: the closed curve
read through its own vertex by its closed form (the join's reading in
`present_curved`), the line the corner's other wall, as `present_vertex_corner`
reads a line and a curve.

## Since PR 8469 (2026-12-06)

`a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order`'s
bore-rim half 0 now walks this shape to the depth floor:
- the cut face `4v1` against the bore's wall `7v1`, tangent at the vertex
  `7v3` the two share alone;
- `Budget { Depth 40, 4v1, 7v1 }` after 1252 (as built, a hundred out), 1569
  (turned) and 1695 (mirrored) splits.

8469 narrowed `unsigned_against`, so the cut face is no longer typed stuck
there. PR 8188's lens reading does not change it: the face's two pieces at the
vertex against the wall's curve run through it is no lens. The row pins half 0
at that budget refusal. A reading of this touch, or its typing as unread at the
vertex alone, would end the walk.
