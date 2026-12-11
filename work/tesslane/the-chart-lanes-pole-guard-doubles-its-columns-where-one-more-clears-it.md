---
id: the-chart-lanes-pole-guard-doubles-its-columns-where-one-more-clears-it
kind: issue
title: the chart lane's pole guard doubles its columns where one more clears it
status: closed
opened: 2026-12-05
priority: P1
cost: E
parent: rectangle-faces-move-to-the-chart-lane
branch: tesslane/pole-least-count
pr: 8606
closed: 2026-12-06
---


Found by the rectangle measurement (2026-12-05, `tesslane/rectangle-measure` @ `d320a346190`, `measure/rectangle-lanes/`). A condition of unit 6 (`rectangle-faces-move-to-the-chart-lane`). On main no row of the suites or the tour holds a face where the guard raises the count (the implementer's probe, over the mesh suite with its slow set, the mesh, sweep, topo and editor-core gate sets and the tour). Main does mesh such faces: `sphere_wedge(θ)` cut by the plane `x = 0.8` keeps both poles on a sphere face the chart lane takes, with a pole side across its whole `u` box, and at θ 0.6, 1.0 and 1.5 its mesh moves from 4 columns to 3, sound at every δ tried. The pole rectangles unit 6 routes to this lane are the rest.

## What it is

Both curved lanes guard one condition, the shape of #678's non-manifold fan: no mesh id held at two chart places may have exactly one lattice column strictly between two of its `u`s. They cure it two ways. The curved lane takes the least column count that clears it (`curved::pole_columns`). The chart lane doubles its count until it clears (`trimmed::repeat_columns`). `[mesh.sizing]` asks for the coarsest step the bound allows, and the guard is not a bound: where one more column clears it, doubling lays columns nothing asks for.

Measured, with the measurement's switch sending rectangles to the chart lane: of the sphere faces the curved lane takes, 85 pole faces at δ come out at 4 columns on the chart lane against 3 (1.33 times the triangles), and every other sphere face is equal. With the count stepped by one where `repeat_columns` doubles (the measurement's `CAD_MESH_POLE_LEAST` switch), every sphere face equals the curved lane's.

## The fix

`repeat_columns` returns the least count at or above the one it is handed that clears the guard. Its doc's argument for doubling ("doubling keeps every column it had, so a span's count never falls") is an argument about a search order, not about the mesh: the count it returns is the only thing a caller reads. Termination is the doc's own bound, restated for a step of one: once the spacing is under half the shortest span every span holds at least two columns, so the least clearing count is at most the first count that small, and `ceil_count`'s cap stands.

The row that pinned a doubled count is `repeat_columns_answers_the_least_count_that_clears`, and `repeat_columns_holds_every_pole_side` holds that the answer leaves no pole side one column. `a_cut_sphere_wedge_meshes_at_the_least_column_count` meshes the cut wedge through the public doors and pins its sphere face's triangles at three columns where the guard fires. No golden, budget row or frame moves.

Tier: single review on Fable 5.2, FULL (three claims: the returned count clears the guard; no smaller count at or above the one handed in does; no face that meshed refuses). Reason: a small change that can be read, on a guard whose failure is a non-manifold mesh.
