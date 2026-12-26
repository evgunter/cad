---
id: a-face-narrower-than-its-row-step-still-splits-delta-as-if-it-were-not
kind: issue
title: A sphere, spheroid or torus face spanning less than one row step still gives the rows half of delta, so its columns are up to 1.4 times too many
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Found by `tesslane/spline-wall-rows`, sweeping for other lanes with the
defect that it fixed on spline walls (`nurbs_cert`,
`NurbsFaceBound::steps_within`). Read off the code, **not measured**.

## The finding

`sizing::sphere_grid_steps`, `spheroid_grid_steps` and `torus_grid_steps`
(`crates/mesh/src/sizing.rs`) each choose the two steps of a full cell, with
delta shared between the two axes. A face whose height is under one row step,
or whose rows the angular cap `MAX_ANGULAR_TURNS` makes shorter than the step,
spends less than its rows' share, and the columns are still sized on theirs
alone.

The usual such face is a thin fillet's strip of torus: its minor radius is
small beside delta, so its rows spend almost nothing.

Where the rows spend nothing, a sphere's columns could be `sqrt(2)` times as
wide, and a torus's `sqrt(2(1 + b))` with `b = sqrt(r/(R + r))` the share of its
mixed term: 1.4 for a thin tube, and under 1.85 for any ring torus. That is the
most there is to gain, on a face that has few triangles already, hence P3. The
aspect that keeps a Delaunay triangle inside one cell (`sphere_grid_steps`' doc)
may allow less.

## What would settle it

Solve the column step against the row that the face has, as `steps_within`
does, inside each lane's own theorem, and keep the chords of its rims at the
step that results. First measure how many of the tour's torus and sphere faces
span less than their row step.
