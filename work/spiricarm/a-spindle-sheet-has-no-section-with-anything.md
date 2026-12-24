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

## Update (2026-12-23, `boxes/one-chart-window`)

"No boolean takes one" holds of a pair whose faces may meet. A spindle
face whose cover stands clear of every face of the other operand passes
the gate and the extent scan, and the operation answers with the face
whole. The section this row asks for is still what any meeting pair
needs.
