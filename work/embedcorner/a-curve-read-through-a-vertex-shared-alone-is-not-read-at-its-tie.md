---
id: a-curve-read-through-a-vertex-shared-alone-is-not-read-at-its-tie
kind: issue
title: At a tied vertex two faces share alone, a face presented by a curve read through the vertex (Zero::Curve past it) is not read by tied_side, and the pair refuses at that vertex
status: closed
opened: 2026-12-04
priority: P1
cost: M
closed: 2026-12-06
---


## Finding

Found by the two-shared-arcs unit (`embedcorner/two-shared-arcs`), once the
bore wall and the section plane, which share both arcs of the section
ellipse, are read as the one conic (`corner_of`'s `Corner::both`,
`both_arcs` in `injective.rs`). The walk then reaches the next pair: the
cap's segment against the bore wall, at the touch vertex `P` they share
alone, where the cap's chord is tangent to the wall's ellipse. No reading
parts the faces there: before main's PR 8129 the pair walked to the depth
budget, and since it the asks refuse at once at that vertex (Evidence).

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

**Since main's PR 8129 (re-measured 2026-12-06 on PR 8195's head, after it
merged 8188 at `ff91ae2bc` and main):**
- The asks no longer walk to the depth budget. They refuse at once, after
  5 or 6 discharges, typed `Uncertified { Vertex, Departure }`.
- Each stops on a pair at a vertex the two share alone, at the touch
  point or its copies. The cap `4v1` is in most of them: `4v1` × `9v1` at
  `7v3`, `4v1` × `9v3` at `6v3`, `4v1` × `10v3`, `4v1` × `8v1` at `2v1`,
  `9v3` × `10v1` at `6v3`, and `2v7` × `11v3` at `12v1`.
- Per test:
  - `a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order`,
    half 0: `4v1` (cap) × `9v1` (section) at `7v3`, after 5 discharges, in
    every pose. The row pins that refusal.
  - `…::a_plane_touching_a_bore_rim_keeps_the_lens_ties`: 5 asks, the same
    pair.
  - `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`:
    49 E and 32 Vertex/Departure.
  - `…_at_its_seam_splits_alike…`: 7 E and 4 Vertex/Departure.
- 8188 merged with main gives the same verdicts and discharge counts
  without PR 8195.
- The census, before and after, is on `embedcorner/two-shared-arcs-measure`.

**Before 8129 (2026-12-04, PR 8195's first head):** the same asks walked
to `Budget { Depth { 40 } }` after 1070–1437 discharges, on the cap ×
bore wall at `P`. There the wall was presented as `Zero::Curve` past `P`,
and the cap as `Pair(Point(P), Point(P))`.

## What a fix needs

The fix is PR 8191's `[ev]` question, the crease fork. The cap's
`Pair(Point(P), Point(P))` against the bore wall at `P` is that fork's
pair. Both designers recommend the carrier outcome: the cap's point
corner read against the wall's cylinder, levered at the tie's arm, with
`tied_parted` retired. That needs no wall presentation, so the wall's
`Zero::Curve` past `P` does not matter to it. This row closes with that
reading. PR 8195 (two-shared-arcs), which brought these asks to this pair,
merges after it lands.

## Closed (PR 8191)

`tied_side` reads a curve read through the tied vertex (`tied_curve`),
its edge on its tie's edge's conic (`on_its_tie`): the tie at the touch
point is on the conic's next arc. With the same-side case, the cap ×
bore-wall pairs at `P` asked alone are `Embedded` in every half and pose
(`a_bore_rims_cap_and_wall_asked_alone_are_embedded_at_their_touch`).
The whole-body asks named above do not move on this base: they stop
first at the cap × section pairs, which this row does not concern
(measured in the PR).
