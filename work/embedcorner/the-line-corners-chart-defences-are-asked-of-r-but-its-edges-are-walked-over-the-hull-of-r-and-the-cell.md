---
id: the-line-corners-chart-defences-are-asked-of-r-but-its-edges-are-walked-over-the-hull-of-r-and-the-cell
kind: issue
title: the line corner asks wraps and chart_regular of R alone, while its edges and walls are read over hull(R, cell)
status: closed
opened: 2026-12-04
priority: P2
cost: E
branch: embedcorner/coordinate-line-corner
pr: 8159
closed: 2026-12-04
---


## Finding

Review B's delta on PR 8126 (`embedcorner/short-shared-edge`,
`review/short-shared-edge-delta.md` at `d75678cd19`), NOTE, unsure. The
fix pass made `present_line_corner` walk `O` and `O′` (`leaves_line`,
`FarCorner::leaves`) and read its walls (`wall_past`) over one domain,
`hull_of((reach.x, reach.y), cell)`, because `R` stops at the line. The
defences that guard that walk are still asked of `R` alone, in `rect`:
`if wraps(periodic_axes(surface), [x, y]) || !chart_regular(surface, y)`
(`crates/topo/src/injective.rs`, `present_line_corner`'s `rect`, :8532).
It is the same domain mismatch as that review's MAJOR-1, one level down.

## Whether the hull can fail where `R` does not

- **Wrap: likely harmless.** On the held axis the hull is
  hull(cell, line), and on the moving axis it is `R`'s range, which holds
  the cell's. Its held range spans a turn only if the cell's does. A walk
  over a wider rectangle only scans more copies (`walk_from_vertex`,
  `wall_told` through `copies`), and any copy but the vertex's that meets
  it refuses, so a wrap can cost a read but not admit one.
- **Regularity: not shown.** On a cone or a sphere whose line is a
  parallel (held axis `v`), the cell's part across the line can reach the
  apex or a pole while `R` does not. The walk then reads `speeds()` over a
  rectangle holding a collapsed side.
  - `leaves_line`'s rise is levered by the held axis's speed, `v`'s,
    which does not collapse.
  - `on_vertex` levers the gap by both speeds, and the moving axis's
    speed is 0 at the apex or pole. So a start off `V` along the parallel
    could read as on it.
  - Whether a cell reaching the apex or pole ever reaches the line
    corner, rather than a collapse reading first, was not traced.

## What a fix needs

Ask `wraps` and `chart_regular` of the same `hull_of(R, cell)` the walk
reads. Alternatively, show that a cell reaching a collapsed side is
presented before `present_corner`, and say so at `rect`. Then add a row
on a cone with a parallel corner whose cell reaches the apex across the
line.

## Resolution

`embedcorner/coordinate-line-corner` (PR 8159): `present_line_corner`
asks `wraps` and `chart_regular` of hull(`R`, cell), the domain its
edges and walls are read over. The regularity guard is load-bearing:
`focal_rows::a_cones_rim_corner_reads_no_cell_reaching_the_apex_across_the_rim`
(a cone face above a rim, its cell run down through the apex across the
rim, `R` clear of it) is red with the defences asked of `R` alone.
