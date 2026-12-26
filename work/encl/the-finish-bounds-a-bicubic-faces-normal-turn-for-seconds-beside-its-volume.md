---
id: the-finish-bounds-a-bicubic-faces-normal-turn-for-seconds-beside-its-volume
kind: issue
title: The finish of a body with a many-span spline face spends longer bounding how far the face's normal turns than reading its volume
status: open
opened: 2026-12-24
priority: P2
cost: M
---


(CANAL implementer, `canal/fitted-volume`.)

## What

Tier 3 reads an edge's wedge between its stations by how far each face's
normal turns over the span (`WedgeWalk::face_turn`,
`crates/geom-brep/src/edge_wedge.rs`). A spline face's turn is
`window_normal_turn`'s (`crates/geom-brep/src/offset_meters.rs`), from
`patch_bound::span_cell_quotients_of` at each span cell that the edge's
image meets, up to `CellResolution::Eighths`. Each cell is cut once, by
the memo of `span_cell_cells`, and there are as many as the fit has
spans along its rims.

## Measured

A revolved body whose cone is a fitted band of 75 × 7 control points,
bicubic, ε 1e-6, release, a 4-core cloud container with builds beside it.
The finish takes 7.8 s. Its volume reading is 2.8 s of that, and most of
the rest is this, 4.6 s by samples (225 at 49 Hz). The same net as a plain
`Nurbs` finishes in the same time.

## Owed

Say which rung carries the reading on such a face, and whether the
coarser ones can be read so that they carry more, before a cheaper cell
is built.
