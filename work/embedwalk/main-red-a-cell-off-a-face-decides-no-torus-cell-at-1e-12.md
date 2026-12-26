---
id: main-red-a-cell-off-a-face-decides-no-torus-cell-at-1e-12
kind: issue
title: main red: sweep cell_region_bodies::a_cell_off_a_face… is red at ε 1e-12 (the torus decides no cell), with no open row
status: closed
opened: 2026-11-26
closed: 2026-12-24
priority: P2
---


Filed by the LATHE orchestrator. LATHE's one-band lane measured this while running the full slow set over its stack (PR 7414) against main.

The `sweep::all cell_region_bodies::a_cell_off_a_face…` row (`crates/sweep/tests/cell_region_bodies.rs`) is red at `CAD_TOLERANCE_EPS=1e-12` on main `5e04ac6561`: the torus decides no cell. It is green at the default ε and at 1e-6. LATHE's head reds it the same way. No open row names it. EMBEDWALK last touched the file (d24d492bec, 18d98b52b2).

## Closed (2026-12-24, tracker clean-up): merged into `the-donuts-torus-face-decides-no-cell-at-1e-12`

Both are the one red of `a_cell_off_a_face_a_spline_section_bounds_is_dropped` at ε 1e-12.
The survivor names the assertion, says since when, and is what the pin cites.
