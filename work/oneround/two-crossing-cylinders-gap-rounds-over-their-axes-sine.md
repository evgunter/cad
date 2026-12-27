---
id: two-crossing-cylinders-gap-rounds-over-their-axes-sine
kind: issue
title: Two crossing cylinders' gap is divided by their axes' sine and read uncharged, so near parallel its rounding passes the admission floor
status: closed
opened: 2026-12-24
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
closed: 2026-12-26
branch: oneround/crossing-lines-gap
pr: 11767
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
sine.

**The pose's own decision answers on the wrong side** (the review of
`oneround/world-differences`). Read against the stored walls at 1e-9,
`CcDecision::CrossingNest` does so in 74 of 29,996 poses at an axes' sine
of 1e-6, and in at least one at 1e-8, all inside the stored-extent bound;
in none of 29,998 at a sine of 1e-2 or of 1e-4. The same 74 were wrong
with the ruled side's charge in place. In one, the exact gap less the
radii's difference is +220.17ε (80 digits), and it reads `Negative` at
−286.5ε (`f64` bits):

```
r1 0x40ca62b9fa8a7cd8  r2 0x40ec41981b76a11a
o1 [c1001e1eaa9912fc, 40fcd58e6e219d97, c0ec9b2013b038bf]
u  [bfed805938318153, bfbdf0f63d144a12, 3fd7a2c0a5d23556]
o2 [40c90598b91af360, 40fe46f41233e47e, c0f0a9bb143976b3]
v  [bfed8058f4a00b1b, bfbdf106e1e53aa2, 3fd7a2c0a5d22859]
```

These carriers stand past the session box (origins at 1e5 m), so a
finished body holds none like them, and no wrong section or body was
shown. The search did not run at 1e-6 or at the least ε.

## What would close it

The gap read in a form whose rounding does not grow with the sine (`w`'s
part along `a₁` taken off first, so that what is left is short beside the
crossing), or the near-parallel pose decided first; then `crossing_gap`
held.

## Closed

Read by `UnitVec3::cross`: at a point scalar `(u + v) × (v − u) / 2`, which
is `u × v` over the reals and cancels nothing between unit vectors, so the
common normal is good to a few roundoffs at any angle. The gap is read
between the axes' stored origins. `crossing_gap` is held against exact
arithmetic, with the directions apart and down to the least admitted sine: at
most 5 u·D of 32.

The defect was in the session box too, and not only past it. The row
`a_nest_at_a_small_sine_is_read_on_its_side` pins one such pose: the walls
read nested by 236ε where they stand clear of nesting by 31ε.
