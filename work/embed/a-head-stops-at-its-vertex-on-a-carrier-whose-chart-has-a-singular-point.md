---
id: a-head-stops-at-its-vertex-on-a-carrier-whose-chart-has-a-singular-point
kind: issue
title: An edge's head stops at its vertex's reach on a sphere, a torus or a cone, because the placement of a set about a piece stands down on every chart with a singular point
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
---

Found by the rest-ask lane (`embed/rest-ask-wired`). It blocked the wiring of the rest ask on valid curved bodies.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a mistake is a silent wrong verdict, in one function with a short argument.

**The defect.** An unshared edge that leaves a face from a shared vertex is read as a head while it is within the level (`K·ε + ε`) of the face, and past that as a rest. The head's surface stratum (`within_by_surface`, `crates/topo/src/clearance/part_distance.rs`) asks `near_region_lifted` (`crates/topo/src/cell_region.rs`) whether the carrier near a piece is all in the face. That answered `Undecided` at once where the carrier's chart has a singular point, wherever the piece was. `placement_band` stood down the same way, so a station near the vertex was placed at the band.

**The witness.** `surface_stratum_rows::a_head_reaches_its_leave_on_each_carrier_at_f64`: an edge leaving a corner of a sphere, torus or cone face at sine 0.5 passes the level at chord 2.2e-8. With the stand-down restored its head stops short on all three, on main and on the rest-ask wiring.

**The body it was found on is not cured by this alone.** `a_reflex_corner_on_a_cells_side::the_coaxial_seam_is_embedded_at_f64` (`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`), with `embed/rest-ask-wired` and `embed/rest-head-edge-any-carrier` merged: `A ∪ B` turned and mirrored refuse `HeadFloor` at 1.1e-8, on the circle edge of radius 0.05 that leaves a torus face. They refuse the same with this mend in. The other eight op and pose pairs are embedded. Traced on the turned pose: each stop of that face reads the bare band, so the three beside the vertex do not clear. Two more gaps cause that:
- `placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe`
- `one-stop-with-no-certified-error-puts-its-whole-faces-placement-at-the-band`

With both removed in a scratch build, on top of this mend, the two poses are embedded.

**What the stand-down protected.**
- **A sphere, a ring torus: nothing.** Each is smooth throughout, a pole is a singular point of the chart alone, and the point doors read their regions in space.
- **A cone: its apex.** A ball that reaches past the apex holds points of the other nappe with no trim between. `cuts_in_one_piece` now asks that the piece stand farther than the reach, past the band, from the apex plane, and argues that the cut is then one piece.
- **A foot near a sphere's pole** had no station (`foot_station`), so an edge leaving a sphere from a pole stopped the same way.

**Mended** on `embed/near-region-singular-charts`: `surface_stratum_rows` holds the rows. What is left has its own rows: the two above, `an-edge-leaving-a-cone-from-its-apex-has-its-head-stop-at-the-apexs-reach` and `an-edge-leaving-a-spindle-or-spline-face-over-its-interior-has-no-surface-stratum`.

**Each condition of the cone, and the row that goes red without it** (all in `surface_stratum_rows`):

| Dropped or changed | Red |
|---|---|
| The height is held to the reach asked, not to the station's where that is farther | `a_singular_point_in_the_set_is_read_on_each_carrier`, its short piece |
| The height is read from above | the same row, its piece up a ruling |
| The height is read at the piece's middle alone | the same, and `a_pieces_distance_from_a_plane_is_from_below` |
| A spline's slope at its middle stands for its slope along the piece | `a_pieces_distance_from_a_plane_is_from_below`, its creased spline |
| The height is held to no reach | `a_singular_point_in_the_set_is_read_on_each_carrier`, and `no_sampled_point_of_a_placed_set_lies_across_the_trim` |
| A cone's face is placed at the verdict's band | `a_cell_near_a_flat_cones_apex_plane_is_placed_on_its_nappe` |
| No set is placed | all three rows that place a set |
