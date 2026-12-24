---
id: two-crossing-cylinders-gap-rounds-over-their-axes-sine
kind: issue
title: Two crossing cylinders' gap is divided by their axes' sine and read uncharged, so near parallel its rounding passes the admission floor
status: open
opened: 2026-12-24
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
---


`CylinderCylinderPose::decide` reads two crossing walls' gap as `w·n̂`,
`n̂ = a₁ × a₂ / ‖a₁ × a₂‖` (`Reach::common_perpendicular`,
`crates/geom-brep/src/extent.rs`), and decides `CcDecision::CrossingGap`
and `CrossingNest` on it uncharged. As the axes near parallel the cross
product's rounding is divided by their sine, so the gap's rounding grows
without bound, outside the form the admission floor covers
(`crates/geom-core/README.md`, "Float rounding").

Measured by the family row `crossing_gap`
(`crates/geom-brep/src/admission_family_rows.rs`, printed and not held):
the `f64` gap stands up to 1,081 u·D from its enclosure at random
directions a diagonal apart, against the floor's 32.

The ruled side's discriminant and slope (`RuledCylinders`) are read off
the pose's gap. Their own chain from it holds the floor (at most 5 u·D),
and the charge they carried was sized to the radii and the gap, not to the
sine. No wrong side was seen: over about 1,300 poses at each of 1e-9, 1e-6
and the least ε, sines down to 1e-6, the discriminant and slope at the
pose's own numbers had none, and no section that moved when that charge
went counts a component exact arithmetic does not.

## What would close it

The gap read in a form whose rounding does not grow with the sine (`w`'s
part along `a₁` taken off first, so that what is left is short beside the
crossing), or the near-parallel pose decided first; then `crossing_gap`
held.
