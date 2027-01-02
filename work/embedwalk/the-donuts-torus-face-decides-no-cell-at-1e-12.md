---
id: the-donuts-torus-face-decides-no-cell-at-1e-12
kind: issue
title: The ball ∪ donut's torus face decides no cell either way at ε 1e-12, so a_cell_off_a_face_a_spline_section_bounds_is_dropped has been red there since it landed (PR 7772)
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Filed by GREEN (lane C, `green/ten-rows-1223`, 2026-12-23) from nightly run 51255719130 (main `d35fffba5b`). No open row held it.

## What

`sweep::all cell_region_bodies::a_cell_off_a_face_a_spline_section_bounds_is_dropped` (slow set, `crates/sweep/tests/cell_region_bodies.rs:1458`; its body is `spline_section_faces_decide_cells_both_ways` at `:1470`) stops at ε 1e-12 on its torus face, at the assertion at `:1495`:

    FaceKey(3v3) (torus): the face decides cells both ways: inside=0 outside=0

The row reads the ball ∪ donut's spline-bounded faces on a 16 × 16 grid of each carrier's window (`grid_f64`, `:1391`), and wants each face to decide some cell `Inside` and some `Outside`. At 1e-12 the torus face decides none: every cell it is asked is undecided. No decided cell contradicts the oracle (that assertion comes first and passes). The row passes at the default ε and at 1e-6.

## Since when

Born red. A hosted probe (`probe.yml`, sweep, ε 1e-12, slow set) reads the same stop on PR 7772's merge `b7a002ed24` (EMBEDWALK, `embedwalk/share-nothing-region`), which added the row; probe.yml was added to that tree for the probe only. Main `8ede41aa2c` reads the same stop. The nightly's 1e-12 legs show it red on every night that reached it from 12-11 on. The PR gate runs slow rows at the default ε only.

## What it asks

Find why the torus face's cell region (`topo::cell_region`, `crates/topo/src/cell_region.rs:132`) decides no cell at 1e-12: whether the spline section edge's enclosure grows past a cell at that band, or a cell's reading stalls, and either decide the cells or say which ones that ε cannot decide. Until then the row is pinned at this stop at 1e-12 (GREEN), and goes red the day the face decides a cell there or stops otherwise.

Reproduce:

    CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --profile ci --ignore-default-filter \
      -E 'test(=cell_region_bodies::a_cell_off_a_face_a_spline_section_bounds_is_dropped)'

## Merged from `main-red-a-cell-off-a-face-decides-no-torus-cell-at-1e-12` (2026-12-24)

LATHE measured the same red on 2026-11-26, on main `5e04ac6561` and on PR 7414's head alike.

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424, `a_cell_off_a_face_a_spline_section_bounds_is_dropped` passes
under its pin: the torus face decides cells both ways, and none against the oracle. What
is left is to take the pin off. 1e-12 itself was not run.
