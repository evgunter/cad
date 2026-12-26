---
id: a-turned-vertex-beside-a-spline-face-with-no-row-is-not-read
kind: issue
title: Tier 3 does not read whether a turned vertex folds, where a spline face stands beside a curved analytic one or stores no certified image of the edge
status: open
opened: 2026-12-26
priority: P3
---


Tier 3 asks a vertex where the corner between two faces turns from convex to
concave whether the faces lie flat there (`turned_vertex_errors`,
`crates/topo/src/validate.rs`), and refuses a fold and a pinch. It takes both
normals from `geom_brep::WedgeWalk::stands_at`, which answers `None`, and so
gives no finding, where

- one face is a spline and the other is analytic and no plane; or
- a spline face has no certified image of the edge that runs along a row of
  its chart: a derived image that nothing certified, or one that crosses the
  chart.

The walk already evaluates a spline face's normal off its jet at such an
image, for check 4's stations (`WedgeWalk::faces_at`). What it does not give
is how far the chart leaves the edge there, which tells a pinch from a normal
that is only small.

No body that passes so is known. The loft makes none: it reads each edge
before it cuts.

**Done when** both pairs are read, with a fold of each refused.
