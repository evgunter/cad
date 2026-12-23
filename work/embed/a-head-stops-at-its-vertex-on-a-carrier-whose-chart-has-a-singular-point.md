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

**The witness.** `a_reflex_corner_on_a_cells_side::the_coaxial_seam_is_embedded_at_f64` (`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`) with the rest ask wired: a circle edge of radius 0.05 leaves a torus face (radii 1 and 0.2) at sine 0.5. It passes the level at chord 2.2e-8, and its head stopped at 1.1e-8.

**What the stand-down protected.**
- **A sphere, a ring torus: nothing.** Each is smooth throughout, a pole is a singular point of the chart alone, and the point doors read their regions in space.
- **A cone: its apex.** A ball that reaches past the apex holds points of the other nappe with no trim between. `cuts_in_one_piece` now asks that the piece stand farther than the reach, past the band, from the apex plane, and argues that the cut is then one piece.
- **A foot near a sphere's pole** had no station (`foot_station`), so an edge leaving a sphere from a pole stopped the same way.

**Mended** on `embed/near-region-singular-charts`: `surface_stratum_rows` holds the rows. What is left has its own rows: `an-edge-leaving-a-cone-from-its-apex-has-its-head-stop-at-the-apexs-reach`, `an-edge-leaving-a-spindle-or-spline-face-over-its-interior-has-no-surface-stratum`, and, for a moved body, `placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe`.
