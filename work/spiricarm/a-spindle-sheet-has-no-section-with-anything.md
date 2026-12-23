---
id: a-spindle-sheet-has-no-section-with-anything
kind: issue
title: A spindle torus sheet has no section with any surface and no crossing with any span, so no boolean takes one
status: open
opened: 2026-12-23
priority: P3
cost: X
points: 24
refs: [a-spindle-chart-has-no-pcurve-lane, an-outward-ring-offset-past-the-spine-could-mint-a-spindle-sheet]
---

## What

`intersect::route`'s last arm (`crates/geom-brep/src/intersect.rs:471`)
and `curve_face::route`'s `Door::Sheet`
(`crates/geom-brep/src/curve_face.rs:152`) both answer *not implemented*
for every partner. The design pages disclose both in
`crates/geom-brep/README.md:298`. Images of curves on the sheet are
`a-spindle-chart-has-no-pcurve-lane`, and its offset is
`an-outward-ring-offset-past-the-spine-could-mint-a-spindle-sheet`.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

A plane, then each other kind, cuts a spindle sheet, one arm at a time
(C5).
