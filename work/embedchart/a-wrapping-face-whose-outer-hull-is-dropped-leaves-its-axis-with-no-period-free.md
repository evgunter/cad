---
id: a-wrapping-face-whose-outer-hull-is-dropped-leaves-its-axis-with-no-period-free
kind: issue
title: A face whose outer loop's hull is dropped (a wide row wrapping the periodic axis) reads Extent::Unknown and leaves its axis with no period free, though every loop's hull is known there
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P3
cost: C
---


## Finding

Found by `embedchart/cylinder-window-strip`'s sweep (its §5 blind spot).
That unit gives `injective::face_extent` the hull of every loop
(`Boundary::loops`, built in `clearance::boundary_of`) on the axis with
no period, on a chart with no singular set, where the outer loop's hull
wraps the periodic axis (`Extent::Wraps`), and `sheets` clips that axis
by it.

It does not reach the `Extent::Unknown` arm. `clearance::extent_of`
returns `None` for the outer loop where a row read by its box or with no
held axis (`wide`) makes the unmet hull span a whole turn of a periodic
axis: a cylinder face whose outer loop is a slanted plane's ellipse (a
harmonic image, read by its box on `v`) is such a face. `face_extent`
then reads `Extent::Unknown`, and `sheets` sets the periodic axis
`Sheet::Unknown` and leaves `v` `Sheet::Free`, though `Boundary::loops`
(built with no axis read as periodic, so not dropped by that guard) holds
the face on `v` there by the same argument as for `Wraps`.

What a fix needs: read `Boundary::loops` on the axis with no period in
the `Unknown` arm too, with `lines_within`'s check on that axis, and a
row where a cell past such a face's rim on `v` reads `Missed`. No body
row is known to refuse on it; it costs pruning, not soundness (the axis
is left free, a superset).

## 2026-12-06: an instance on a chart with a singular set (review A of PR 8558)

`embedchart/shallow-seam-vertex` reads a closed outer hull on a chart
with a singular set (`Boundary::closes`) in the `Wraps` arm. A seamed
sphere or cone face whose outer loop holds a row read by its box (a
non-coordinate row, such as a tilted plane's circle on a sphere) meets
the same guard: `clearance::extent_of`'s `wide && wraps → None` drops
its hull, `face_extent` reads `Extent::Unknown`, and `closes` is never
read, though the loop closes in the chart and its hull would hold the
face on `v`. The fix named above covers regular charts (`Boundary::loops`).
On a singular chart the hull to read is the outer loop's met hull,
taken where `closes` holds, before `wide` drops it. That needs the
`Unknown` arm to receive that hull, under the same canonical-sheet and
nappe checks as the `Wraps` arm.

## Closed (2026-12-24, tracker clean-up): merged into `a-chart-with-a-singular-set-gets-no-every-loop-hull-though-its-face-holds-no-singular-point`

`a-chart-with-a-singular-set-gets-no-every-loop-hull-though-its-face-holds-no-singular-point` now carries this finding, its evidence and what its fix needs.
