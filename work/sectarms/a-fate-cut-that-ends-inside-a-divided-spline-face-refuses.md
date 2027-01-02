---
id: a-fate-cut-that-ends-inside-a-divided-spline-face-refuses
kind: issue
title: A fate cut that ends inside a spline face the join has divided refuses CurvedBooleanUnsupported
status: open
opened: 2026-12-29
priority: P1
---

## The document

The square loft (half widths 1, 1.2, 1 at z 0, 1, 2, degree 2) with a notch cut
from its wall (x > 0.3, y −0.6 to 0.55, z 0.3 to 1.7), and a ball that swells
into the notch's mouth united with what is left (centre (1.25, 0, 0.8), radius
0.2, poled on x). The whole loft united with that body, and that body met with
the whole loft, refuse. Pinned by
`a_spline_face_shows_its_inside::a_ball_across_a_divided_wall_refuses_typed`
(`crates/sweep/tests/`).

## Why

The cut's end is placed among the pieces of the wall that the join divided
(`crates/topo/src/boolean/fate.rs`, `lies`). The pieces' new edges have no chart
image until the body is finished, so the trim of a piece is not read and gives
no word on the point.

## What a cure may be

The piece read on a copy with its images filled in
(`pcurves::completed_copy`), as the witness ladder reads one. The cut then goes
on to its corner's normal and its chord, which on a spline wall refuse in turn
(`a-loft-does-not-meet-or-unite-with-a-part-cut-from-it`).

## Done when

Both operations build, or refuse for a cause with a row of its own.
