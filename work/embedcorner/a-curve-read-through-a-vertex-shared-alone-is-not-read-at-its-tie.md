---
id: a-curve-read-through-a-vertex-shared-alone-is-not-read-at-its-tie
kind: issue
title: At a tied vertex two faces share alone, a face presented by a curve read through the vertex (Zero::Curve past it) is not read by tied_side, and the pair walks to the depth budget
status: open
opened: 2026-12-04
priority: P1
cost: M
---


## Finding

Found by the two-shared-arcs unit (`embedcorner/two-shared-arcs`), once the
bore wall and the section plane, which share both arcs of the section
ellipse, are read as the one conic (`corner_of`'s `Corner::both`,
`both_arcs` in `injective.rs`). The walk then reaches the next pair: the
cap's segment against the bore wall, at the touch vertex `P` they share
alone, where the cap's chord is tangent to the wall's ellipse. Tier 3 keeps
a tie there, so the pair splits rather than refusing at once, and walks to
the depth budget.

Both faces are presented in every cell near `P`:
- the cap (plane) as two quadrants with their corner at `P`
  (`Pair(Point(P), Point(P))`);
- the bore wall (cylinder) by the alone corner's conic reading
  (`corner_of`'s `alone`, `Reading::Conic`): `Zero::Curve` read past `P`
  (`past = Some(P)`).

No arm parts them:
- `tied_apart` → `tied_side` reads a face only where its zero is
  `Zero::Point` at the vertex, so the wall's curve is not read;
- the carrier arm reads no past curve (`past_read` with no partner);
- `graph_of` at a vertex shared alone builds the wall's curve as a graph,
  which the cap's chord meets tangent at `P`, so no first-order sign holds.

`P` is one vertex key on these pairs (`7v3`, `6v3`), so `vertex_alone` and
`one_shared_vertex` apply; the gap is the presentation `tied_side` takes.

## Evidence

Measured on `embedcorner/two-shared-arcs-measure` (`TMP_LENS`, `TMP_GATE`):
- `a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order`
  and `…::a_plane_touching_a_bore_rim_keeps_the_lens_ties`, half 0:
  `Refused(Budget { Depth { 40 }, 4v1, 7v1 })` after 1070–1437 discharges
  in every pose (5 asks each). Before the unit they refused
  `Uncertified { Edge, Departure }` after 6. The first row is pinned at
  that refusal.
- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`:
  12 asks at `Budget { Depth }` after 1070–1176 discharges (`4v1` × `7v1`,
  `1v9` × `4v1`, `1v9` × `9v3`, `2v7` × `8v1`), and 4 more refusing
  `Uncertified { Vertex, Departure }` after 335–402; all 16 refused
  `Uncertified { Edge, Departure }` after 6 before.
- The census, both sides, on `measure/two-shared-arcs/` of the measure
  branch.

## What a fix needs

Accept a curve read through the tied vertex in `tied_side`, as
`a-vertex-shared-alone-presented-through-the-vertex-is-not-read-at-second-order`
asks for a side (`Zero::Through`): read the curve's height along the tie's
parting as a graph over its ray, on both sides of the vertex, its slope at
the vertex and its second derivative over each run. The sibling row
`a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner`
is the same pair where the ellipse is one closed edge, which no corner
reads yet; once it is, it meets this gap too.
