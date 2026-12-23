---
id: the-end-arm-refuses-a-rim-at-once-for-a-face-stuck-at-a-vertex-off-the-rim
kind: issue
title: The end arm refuses a tangent rim at once when a face is stuck at a vertex off the rim, so a plane disc against a horn sheet refuses SecondOrder at the root
status: review
opened: 2026-12-23
priority: P1
cost: E
pr: 9876
refs: [a-horns-cusp-is-a-zero-angle-apex-no-certificate-parts, the-depth-floor-names-departure-where-a-face-is-stuck-at-an-unread-corner]
---


## Finding

Four rows of `sweep::all the_football_revolves` are refused at every ε
on the gate tip `9053a00a6d`. Each is
`Uncertified { a, b, shared: Edge(rim), arm: SecondOrder }` on a plane
face against a horn's spindle sheet across their shared rim circle:

- `a_horn_reached_at_its_cusp_from_one_side_is_a_needle_tip`
  (`2v1` plane × `3v1` spindle, rim `3v1`);
- `a_sheet_faces_boundary_encodes_its_side_where_a_rim_closes_it`
  (the needle; the bullets build);
- `the_wide_apples_and_the_lower_needle_mesh_and_measure` (the lower
  needle, `2v1` spindle × `3v1` plane);
- `a_horns_cusp_turns_on_the_faces_side_from_above_and_below` (the lune
  revolved through `θ = 2`, `3v1` plane × `4v1` spindle, rim `4v1`).

The bodies are valid. Each builds and measures on main, and passes with
the gate logged and passed
(`probes/landing-census/reds.tsv` on `embedgate/landing-census`). At the
rim the disc and the sheet meet tangent: the horn's meridian leaves the
rim radially, in the disc's plane, so the rim is an `EdgeClass::End`
(tier 3 reads `End(Cusp)`).

## Diagnosis

The refusal is the end arm's at the root cell, not the cusp's. A probe on
`injective::departure`'s end branch reads, in all four bodies, one call:
`classes [(rim, Some(End(Cusp)))] read Undecided stuck true`. The plane
is `Local(None)`, and the spindle sheet is
`Structural(Vertices([cusp]))`, stuck at its cusp vertex (`3v1` or
`1v1`), which is not an end of the rim.

`end_exit` (`crates/topo/src/injective.rs`) refuses an `Undecided` end
where a face is stuck, and the end branch counted any `stuck(..)` at
all. Its premise was that a stuck face is one "no smaller cell near the
edge changes". A face stuck at a point of the edge is stuck again in the
sub-pair holding that point, at every depth, so no split presents the
whole pair. A vertex off the edge gives no such sub-pair at the edge: a
cell near the rim and clear of the cusp is not stuck. So the pair is
refused at the root, naming the rim, before any split could part the rim
from the cusp.

## The local fix (ruled local by the orchestrator, built)

Count a face stuck at the end only where what it is stuck at touches the
edge: the edge itself, one of its ends, an edge sharing an end, or the
whole face (`injective::stuck_at_edge`, `Stuck::at_edge`).
This decides the same premise more tightly and adds no reading. A
refusal becomes a split, so no certificate moves. It touches neither
`sign_on` nor `tie_between`.

Measured with the prototype (local, CI's build settings, default ε):

- `a_horn_reached_at_its_cusp_from_one_side_is_a_needle_tip`,
  `a_sheet_faces_boundary_encodes_its_side_where_a_rim_closes_it` and
  `the_wide_apples_and_the_lower_needle_mesh_and_measure` pass (0.7 s,
  0.7 s, 1.0 s). The rim's cells are parted by the second-order arm, and
  the cusp is read by kind (the sheet reaches it from one side).
- **The cusp refuses next** for both lunes revolved part way:
  `a_horns_cusp_turns_on_the_faces_side_from_above_and_below` and
  `a_horns_cusp_revolved_part_way_is_its_lune`. They now spend the
  pair budget (65,536 pairs, about 340 s each) where they refused in
  0.13 s. The budget goes to the two caps (planes through the axis)
  against the sheet, at depths 32 to 55, at the cusp they share. That
  is `a-horns-cusp-is-a-zero-angle-apex-no-certificate-parts`' wedge-0
  cusp, walked the way
  `the-depth-floor-names-departure-where-a-face-is-stuck-at-an-unread-corner`
  describes. So for these two the rim alone frees nothing, and it costs
  their refusal 340 s.
- No other row moves: `topo injective::*` and `clearance::*` (903
  rows) pass alike with and without it, and so do the sweep rows
  matching football, spindle, horn, lune, lemon and apple (79). Their
  reds are the same set less the three freed:
  `a_lune_on_a_cap_reads_at_its_width` ×2, `bool5r1_probes`' dimple lune,
  and `a_kill_across_a_closed_meridian_through_a_horns_cusp_has_no_turn`
  (`Departure` at the cusp vertex, unchanged).

Must-refuse neighbours the prototype does not reach: the football
restored on the other sheet and the flipped sheet bit are refused before
the gate (`revolve`, tier 3 `NegativeVolume`).

Rows (`sweep::all the_football_revolves`):
- `the_needles_disc_moved_into_its_sheet_is_never_embedded`: the
  must-refuse neighbour, the needle's own disc read moved down into the
  sheet, its rim with it, and the rim's key and `End` class kept. The end
  arm splits the pair and must not certify it: at a hundred ε it spends
  4,096 pairs, at 0.01 it is told it crosses. Moving the disc's plane alone
  would not ask this: the disc is then stuck along its own rim, and the
  pair refuses at the root as it did before.
- `a_disc_of_another_solid_crossing_the_needles_sheet_is_never_embedded`:
  a crossing of a plane and a horn's sheet between two solids. They share
  no edge, so it does not reach the end arm. It is told it crosses
  (`Crosses(Coincidence)`).
- `a_horns_lune_revolved_part_way_is_refused_at_rest_never_told_it_crosses`:
  the part-way lune's construction asked directly at a pair budget of
  4096, pinned to spend it, never told it crosses.
- The three freed rows certify their bodies.

Rows in `topo::injective`: which parts are stuck at an edge
(`a_part_is_stuck_at_an_edge_only_where_the_two_touch`), and the end
branch's exit with a face stuck at the edge, off it, and as either face
(`an_end_beside_a_pinched_vertex_splits_where_read_and_refuses_where_not`).

## The cusp's budget (not taken here)

The two part-way lunes spend the pair budget at the cusp. That fix (the
P3 `the-depth-floor-names-departure-where-a-face-is-stuck-at-an-unread-corner`)
was ruled to refuse early only where both faces are stuck at the same
vertex with no reading of the corner. A probe on `first_order`'s stuck
exits shows that condition never holds here:

- In 22,791 departure fallbacks, the caps (`1v1`, `2v1`, planes)
  against the sheet `4v1` at or beside the cusp, the sheet is
  `Structural` at the cusp.
- The cap is presented, and `against` finds no unsigned vertex on it, so
  `stuck_together` does not fire. The pair falls to
  `Split { Departure }` at every depth.

A fix that saves the budget would refuse a presented face against a face
`Structural` at a vertex both cells hold. Its liveness claim needs every
exit that reads a pair with one face unpresented shown never to certify
deeper: the end arm, `notch_apart`, `seam_parted`, the pencil, and on
`embedgate/pinned-two-face-pair` also `grown_to_arc`. That is a new
argument, so it was reported as a fork, not built. The orchestrator
ruled it not wanted (2026-12-23): a faster refusal of a valid body is
no gain, and the lunes need a reading at the cusp, the cusp row's
(`work/embed/a-horns-cusp-is-a-zero-angle-apex-no-certificate-parts.md`,
which has this trace and the lunes' times).
