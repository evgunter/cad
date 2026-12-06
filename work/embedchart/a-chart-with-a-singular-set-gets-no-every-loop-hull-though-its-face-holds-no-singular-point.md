---
id: a-chart-with-a-singular-set-gets-no-every-loop-hull-though-its-face-holds-no-singular-point
kind: issue
title: The every-loop hull is gated chart-wide: a cone frustum or sphere zone holding no apex or pole, and a posed sphere band, never get it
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
nothing to a face with a ring (`Boundary::outer` is `None`), so a posed
band between two latitudes of the pose is placed by the cell alone.

What a fix needs, for both: a decided "the face holds no singular point
of this chart" (no vertex at it and no loop winding round it), in place
of the chart-wide gate. `Boundary::chart_extent`'s reading of each met
corner off the singular set (`vertex_at_singular_point` at the band) is
the nearby prior art. A row each: a cone frustum's cell past its rim,
and a sphere zone's, reading `Missed`. No body row is known to refuse on
it today.
