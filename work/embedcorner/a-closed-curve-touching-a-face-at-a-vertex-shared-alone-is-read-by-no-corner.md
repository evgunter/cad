---
id: a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner
kind: issue
title: A closed edge whose one vertex another face touches alone (a plane touching a bore's rim at its seam) is read by no corner: the vertex-alone pair refuses Departure
status: dispatched
opened: 2026-12-04
priority: P1
cost: M
branch: embedcorner/closed-curve-vertex-alone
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
