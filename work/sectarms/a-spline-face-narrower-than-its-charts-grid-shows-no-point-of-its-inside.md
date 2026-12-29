---
id: a-spline-face-narrower-than-its-charts-grid-shows-no-point-of-its-inside
kind: issue
title: A spline face narrower than its chart's grid shows no point of its inside, so a shell or a section loop that only it can side refuses
status: open
opened: 2026-12-29
priority: P2
---

## What

`spline_region::point_inside` tries one fixed grid over each cell of the face's
chart box (`crates/topo/src/spline_region.rs`, `grid_over`) and offers the first
point the trim holds. A face that runs aslant in its chart, or round a closed
wall's seam, can miss every one. The face is then left unread
(`crates/topo/src/stands.rs`, `spline_offer`), and what only its inside can side
refuses typed.

Measured by the review of 999fbaed1fa, at ε 1e-9, on the square loft of
`crates/sweep/tests/a_spline_face_shows_its_inside.rs`:

- A notch 1e-4 wide in y (0.1 to 0.1001) and 0.6 tall shows no point, and all
  six operations of the notched loft and its piece refuse. The same width in z
  shows one and builds. The loft's width varies with z, so the strip likely runs
  aslant in the chart and its box is much wider than it is.
- A strip 0.02 of a turn wide across a closed wall's seam (0.99 to 1.01) shows
  none either.

## What a cure may be

A point beside an edge of the face, a step in from the edge's image along the
chart, as a flat face's third candidate is found.

## Done when

The strip 1e-4 wide unites with what it was cut from, or refuses for a cause
with a row of its own.
