---
id: a-chart-with-a-singular-set-gets-no-every-loop-hull-though-its-face-holds-no-singular-point
kind: issue
title: "The every-loop hull is gated chart-wide: a seamless cone frustum or sphere zone holding no apex or pole, and a posed sphere band, never get it (a seamed one is bounded by its closed outer hull)"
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
