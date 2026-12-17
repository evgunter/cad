---
id: exits-behind-the-lens-once-its-pencil-reads-it
kind: issue
title: Once the pencil parts the lens, 41 node asks exit elsewhere (Departure across an edge, the distance walk's depth floor) and 14 still refuse SecondOrder at a node
status: open
opened: 2026-12-04
priority: P2
cost: M
---


## Finding

Filed by `embedchart/lens-pencil` (PR 8236) on 2026-12-04, from its census
door (`TMP_GATE`, every solid at rest asked alone, dev opt-level 1) over
`bisector_nodes::`, `verbs_germarms2` and `node_probe_rows`, before (main
`d2ab214363`) and after. All moves are at `f64`:

- 288 asks `Uncertified { SecondOrder }` at a node → `Embedded`.
- 23 → `Uncertified { Departure }` at an edge: `a_rod_against_a_bore_builds_every_operation` 8,
  `an_oblique_seam_near_a_node_builds` 8, `a_seam_builds_from_twice_root_band_off_a_node` 5,
  `an_arc_beside_a_far_node_refuses_as_itself` 2.
- 17 → `Budget { Depth }` (the distance walk's floor): `a_rod_against_a_bore…` 6,
  `slanted_bores_build_every_operation_one_difference_pinched_to_itself` 6,
  `a_seam_builds_from_twice_root_band_off_a_node` 3, `an_arc_beside_a_far_node…` 2.
- 1 → `Uncertified { Departure }` at a vertex (`an_arc_beside_a_far_node…`).
- 14 still refuse `SecondOrder` at a node: `a_rod_against_a_bore…` 8,
  `verbs_germarms2::every_pose_of_the_family_builds_at_its_closed_form` 5,
  `seams_off_the_pinch_build_every_operation_at_the_closed_form` 1.

The 41 were hidden behind the lens's refusal at depth 0, which ended each
walk first. Not traced: which pair each exit is, and whether the 14 are lenses
the pencil does not read (a cell on the node's corner alone whose one-arc
presentation is structural, a residual or sagitta in the band) or lens pairs
split to the floor. No ask moved from `Crosses` or any other refusal to
`Embedded`.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

CHANGED. The seven tests the row names, through the census door of `embedchart/run-junction-measure-final` `a9195069a8` (clearance.rs and validate.rs only), dev opt-level 1, on `embedchart/p2-triage-measure`, `f64`. The
before column is the row's refusals, after PR 8236:

| test | before | now |
|---|---|---|
| `bisector_nodes::a_rod_against_a_bore_builds_every_operation` | 8 `Departure` (edge), 6 `Budget(Depth)`, 8 `SecondOrder` | 55 E, 6 `Budget(Depth 40)`, 4 `Crosses` |
| `bisector_nodes::an_oblique_seam_near_a_node_builds` | 8 `Departure` (edge) | 52 E, 4 `Departure` (vertex) |
| `bisector_nodes::a_seam_builds_from_twice_root_band_off_a_node` | 5 `Departure` (edge), 3 `Budget(Depth)` | 48 E, 8 `Departure` (vertex) |
| `bisector_nodes::an_arc_beside_a_far_node_refuses_as_itself` | 2 `Departure` (edge), 2 `Budget(Depth)`, 1 `Departure` (vertex) | 29 E, 1 `Departure` (vertex `26v1`) |
| `bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself` | 6 `Budget(Depth)` | 88 E, 5 `Budget(Depth 40)`, 1 `Crosses` |
| `verbs_germarms2::every_pose_of_the_family_builds_at_its_closed_form` | 5 `SecondOrder` | 358 E, 2 `SecondOrder` (vertices `17v1`, `20v1`) |
| `verbs_germarms2::seams_off_the_pinch_build_every_operation_at_the_closed_form` | 1 `SecondOrder` | 18 E |

Refusals across the seven: 55 before, 26 now. No `Departure` across an
edge is left. The `Departure` refusals now are at a vertex the pair
shares alone (`22v1`, `23v1`, `25v1`, `26v1`). The 4 `Crosses` on the rod
are `Coincidence` at 2.4e-13 (`3v1` × `16v5`, `8v9` × `12v11`). The before
column has no count of `Crosses` to compare them with. None of this was
traced to a pair or a cell. What moved it was not bisected. The other
`bisector_nodes` and `verbs_germarms2` tests behind the row's 288 were
not re-run.
