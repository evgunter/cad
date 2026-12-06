---
id: the-factored-plane-side-decides-on-the-partner-wall-by-raw-plane-distance
kind: issue
title: The factored read's plane side decides a point on the partner wall by its raw distance from a bisector plane, with no lever
status: open
opened: 2026-12-01
priority: P2
cost: E
---


## Finding

From the GERM U4c review (PR 7818); the code predates U4c.

`plane_side` (`crates/topo/src/boolean/factored_crossing.rs:445`,
`FACTORED_PLANE_SIDE`) decides an end's or a vertex's distance from a
bisector plane, and its zero band is read as "on the partner wall"
(`on_face` raises it as `Coincidence(VertexOnCurvedFace)`; callers at
`:346` and `:618`). It reads the raw plane distance `(p − centre)·n̂` with
no lever.

A point of wall A at height `h` off the plane stands up to
`h · |â₁ ± â₂| = 2h|â₁×n̂|` off the partner wall: `2h·cos(θ/2)` on the
`â₁ − â₂` plane, `2h·sin(θ/2)` on the `â₁ + â₂` plane. That is the lever
U4c's fix pass gives `bool_factored_in_bisector`. So at a narrow angle
on the first plane a point read in the zero band of the plane can stand
up to almost `2ζ` off the partner, and at a wide angle a point within ζ
of the partner can escalate on the plane. Every fixture today sits at
`θ = 90°`, where the lever is `√2`.

## What is needed

The side decided on the partner, in metres, as `bool_factored_in_bisector`
is (`lying_in_bisector`, the same file): the plane distance times the
plane's lever, with the axis brought to `plane_side`. Its sign is
unchanged by a positive lever, so only the band's reading moves. Rows at
`θ = 40°` and `120°` as for the in-bisector lever
(`crossing_equal_rods::the_bisector_lever_is_the_other_planes_factor…`).
