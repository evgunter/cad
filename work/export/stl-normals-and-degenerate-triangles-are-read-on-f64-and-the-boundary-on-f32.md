---
id: stl-normals-and-degenerate-triangles-are-read-on-f64-and-the-boundary-on-f32
kind: issue
title: The STL writers decide a facet's normal and DegenerateTriangle on the f64 mesh while the boundary read decides on the f32 file
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found by both reviews of PR 9299 (claim 14 of each), and not covered by another export row (grepped `work/export/` for `f32`, `narrow` and `DegenerateTriangle`).

## What

`mesh::read_bounds` reads the f32 coordinates a file holds; the STL writers (`crates/stl/src/lib.rs`, `facets`) compute each facet's normal from the f64 positions and refuse `DegenerateTriangle` where that f64 cross product is zero or not finite. So the two disagree where narrowing moves a triangle's area:

- a triangle whose three corners are distinct and collinear in f64 (or two of them identical in f64) has no area in either; the read passes it (no area, no winding) and the writers refuse it (`stl/tests/export.rs`, `a_collinear_triangle_passes_the_read_and_the_writers_refuse_it`; `review_m2_pr7.rs`, `coarse_cone_apex_fan_refuses_typed`);
- a triangle with area in f64 and none in f32 (an apex fan's sliver) is written with its f64 normal beside vertices that cannot reproduce it, as the crate's docs say.

## What closing it takes

Deciding which mesh a written facet answers to. If the file's (f32), a triangle with no area there is either written with no normal the format allows, or dropped with the read's licence (it changes no winding), and the normal is the f32 one where it exists.
