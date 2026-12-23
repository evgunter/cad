---
id: the-lift-lists-no-walk-of-a-ringed-or-tie-cut-face-so-a-plane-vertex-passed-twice-refuses
kind: issue
title: A plane vertex the rim passes more than once is read only on an uncut, ringless face's two visits: a ring, a tie's cut or a third visit refuses Structural
status: closed
closed: 2026-12-23
pr: 10023
branch: embedgate/plane-slit-end
opened: 2026-12-23
priority: P1
cost: M
---

## Finding

Traced on `embedgate/merge-main` `eb80d42a8` (default ε, `f64`). `injective::present_plane`'s `sectors` reads a plane vertex the face's rim passes more than once as one two-line corner per visit, but only for exactly two visits read off `Boundary::outer`. A cell with more than four line edges at the vertex never reaches it. So a valid face refuses `Uncertified { Departure }`, `Structural` at the vertex at every depth, in three cases:

- **The vertex is on a ring.** `clearance::boundary_of` keeps no walk once a ring has edges. Faces: the plate's top in `three_solids_on_one_line`'s four slit-end tests (two visits, both on the ring; four edges, two of them shared) and in `the_recourse_of_a_prism_crossing_a_face_beside_a_resting_corner_builds` (`1v1` at `25v1`, visits `40v1>36v1` and `15v5>25v19`, no edge shared).
- **A tie cuts the rim**, so no walk is listed. Face `17v3` of `the_line_less_the_moved_bridge…` and `an_edge_crossing_both_wedges…`: see `the-question-refuses-a-slit-whose-edge-runs-on-through-a-rim-vertex`, "Two edges tied on one face".
- **Three visits**, the walk listed. `join_pierce_runs_sweep::a_cube_less_a_pinched_operand…` (`14v9` at `19v1`, six edges) and `holes_meeting_at_a_vertex::every_four_hole_grid_configuration…` (`19v3` at `31v1`, six edges). No edge at the vertex is shared.

**On main too.** `present_plane`'s `sectors` is the same text on main `e5f99b3d48`, and main's lift drops the walk at a ring as well. Only the tie's cut is the gate's.

## Next

Keep every loop's walk in the lift, a cut rim's pieces in their order, and let `sectors` read any number of visits. It is the same reading, separators and refusals: each visit is a two-line corner, and the visits are read off the walk, not decided. A prototype (`probes/plane-vertex-many-edges/` on `embedgate/plane-vertex-many-edges`) does this. The pinched cube passes with it alone, and so do the four slit-end tests, whose other face is then not needed.

## Closed

The lift keeps every loop's walk, with a cut rim's pieces in order, and the sectors read every visit. The ring and the third visit are main's PR 10014.
