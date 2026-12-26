---
id: stl-normals-and-degenerate-triangles-are-read-on-f64-and-the-boundary-on-f32
kind: issue
title: The STL writers decide a facet's normal and DegenerateTriangle on the f64 mesh while the boundary read decides on the f32 file
status: closed
opened: 2026-12-14
priority: P3
cost: M
closed: 2026-12-26
branch: export/easy-stl
---


Found by both reviews of PR 9299 (claim 14 of each), and not covered by another export row (grepped `work/export/` for `f32`, `narrow` and `DegenerateTriangle`).

## What

`mesh::read_bounds` reads the f32 coordinates a file holds; the STL writers (`crates/stl/src/lib.rs`, `facets`) compute each facet's normal from the f64 positions and refuse `DegenerateTriangle` where that f64 cross product is zero or not finite. So the two disagree where narrowing moves a triangle's area:

- a triangle whose three corners are distinct and collinear in f64 (or two of them identical in f64) has no area in either; the read passes it (no area, no winding) and the writers refuse it (`stl/tests/export.rs`, `a_collinear_triangle_passes_the_read_and_the_writers_refuse_it`; `review_m2_pr7.rs`, `coarse_cone_apex_fan_refuses_typed`);
- a triangle with area in f64 and none in f32 (an apex fan's sliver) is written with its f64 normal beside vertices that cannot reproduce it, as the crate's docs say.

## What closing it takes

Deciding which mesh a written facet answers to. If the file's (f32), a triangle with no area there is either written with no normal the format allows, or dropped with the read's licence (it changes no winding), and the normal is the f32 one where it exists.

## Closed

2026-12-26, branch `export/easy-stl`. A written facet answers to the file: the normal, and whether there is one, are read on the f32 coordinates written beside it (`facets`, `crates/stl/src/lib.rs`), as the boundary read's are.

A triangle with no area there is refused, not dropped. Dropping one whose three corners are distinct would leave its neighbours' edges unbalanced in the file.

The reason the crate's docs gave for the f64 normal, that apex-fan slivers go collinear in f32 at every practical δ, no longer holds. Measured over the 13 acceptance bodies at δ = 1e-3, 2e-4 and (nine of them) 5e-5, at the origin and moved 100 and 1,000 units out along x: no triangle loses its area. A model cannot go further, since its coordinates stop at the 1,000 m session box.

The refusal is still reachable: a wall 10 µm wide at 998 m, where f32 values stand 61 µm apart, has area in the mesh and none in the file (`crates/pncad-py/tests/test_mesh.py`, `TestATriangleWithNoAreaInTheFileIsNotWritten`).
