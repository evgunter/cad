---
id: a-chart-with-a-singular-set-gets-no-every-loop-hull-though-its-face-holds-no-singular-point
kind: issue
title: "A face whose loops bound it on the axis with no period does not always get that bound: a seamless frustum, sphere zone or posed band, and a face whose wide outer row leaves its extent Unknown"
status: open
opened: 2026-12-06
priority: P3
cost: M
---


## Finding

Found in review A of PR 8424 (`embedchart/cylinder-window-strip`,
MINOR-3 and NOTE-7), filed as one class.

That unit gives a face whose outer loop wraps the periodic axis the
hull of every loop on its axis with no period (`Boundary::loops`), and
`injective::face_extent` reads it only where
`injective::chart_has_no_singular_set` holds: chart-wide. A cone face
that is a frustum (no apex on it) or a sphere zone (no pole on it) lies
between its loops on `v` all the same, but never gets the hull: its
wrapping extent leaves `v` free, and a cell a rounding past its rim
refuses fail-closed the way the cylinder's did before that unit.

The same premise decides the posed half. `injective::posed_boundary`
sets `loops: None`, so a pose's chart (a sphere chart, singular at the
pose's poles) gets no per-axis reading, and `posed_extent` grants
nothing to a face with a ring (`Boundary::walk_alone` is `None`), so a posed
band between two latitudes of the pose is placed by the cell alone.

What a fix needs, for both: a decided "the face holds no singular point
of this chart" (no vertex at it and no loop winding round it), in place
of the chart-wide gate. `Boundary::chart_extent`'s reading of each met
corner off the singular set (`vertex_at_singular_point` at the band) is
the nearby prior art. A row each: a cone frustum's cell past its rim,
and a sphere zone's, reading `Missed`. No body row is known to refuse on
it today.

## 2026-12-06: the seamed half is read (EMBEDCHART, `embedchart/shallow-seam-vertex`)

A face whose outer loop's lift closes in the chart (a seamed sphere cap
or cone face: the seam's two uses and the run along the pole or apex)
now has its outer hull read on the axis with no period on a chart with
a singular set (`Boundary::closes`, `injective::face_extent`), the
singular latitudes it holds a vertex at put in. That was the P0 shallow
dome's refusal. What this row names is untouched: a face whose loops
WIND (a seamless frustum or zone, a seamless cap) still gets no `v`
bound, and the pose still sets `loops: None` and `closes: false`. The
decided "holds no singular point" reading is still what it needs.

## Merged from `a-wrapping-face-whose-outer-hull-is-dropped-leaves-its-axis-with-no-period-free` (2026-12-24)

`face_extent`'s `Extent::Unknown` arm (`crates/topo/src/injective.rs`) is the
other place that drops a known hull. `clearance::extent_of` answers `None`
where a wide row makes the unmet hull span a whole turn: a cylinder face
bounded by a slanted plane's ellipse is one. `sheets` then leaves `v` free,
though `Boundary::loops` holds the face there as it does for `Wraps`. On a
chart with a singular set (a seamed sphere or cone face with a tilted
circle), the hull to read is the outer loop's met hull where
`Boundary::closes` holds, taken before `wide` drops it, under the `Wraps`
arm's checks.

Fix: read the hull on the axis with no period in the `Unknown` arm too, with
`lines_within`'s check, and a row where a cell past such a rim on `v` reads
`Missed`. It costs pruning and not soundness, and no body is known to refuse
on it.
