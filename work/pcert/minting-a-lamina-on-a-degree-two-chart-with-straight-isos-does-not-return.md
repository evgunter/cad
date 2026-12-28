---
id: minting-a-lamina-on-a-degree-two-chart-with-straight-isos-does-not-return
kind: issue
title: Minting a lamina's pcurves on a degree-2 spline chart whose isos are straight and collinear does not return in 270 s
status: open
opened: 2026-11-25
priority: P2
cost: M
---



## Finding

Reported by the review of PR 7787 (lane `embedwalk-trimmed`), not
reproduced in the lane. Building a seamed or folded trimmed spline
fixture, the reviewer found that `topo::mint_pcurves_of` on a lamina
over a degree-2 spline chart whose isos are straight and collinear did
not return within 270 s in a debug build.

A mint that does not return is no refusal, and so no caller can type
it. It also leaves the seamed trimmed spline face, whose own pairs the
injectivity engine reads across its seam, without a test fixture.

## What is needed

Reproduce it, bound the mint's work, and answer: a pcurve, or a typed
refusal.

## Read 2026-12-26 (nothing run)

Is the mint's image work bounded now? The building of the image is, by
reading. `nurbs_iso_derive` sends a carrier with no exact class to
`FittedLane::general_image`, and `geom-brep`'s `carrier_image.rs` caps its
loops: `IMAGE_ROUNDS` (24), `IMAGE_KNOTS` (4096 added) and
`FOLLOW_HALVINGS` (16), ending in `ImageRefusal::Spent`, a typed refusal
that says the rounds or the knots ran out. The caps allow a good deal of
work, so a bounded mint can still take very long in a debug build. The row's
report is of a run stopped at 270 s, which does not tell the two apart.
Not checked: whether the caps are newer than the report, the cost of
`admit_fit`'s certificate, and the loop-lift walk after the image. Next
step: the reproduction, in a release build first.
