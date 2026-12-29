---
id: a-loop-on-an-oblique-chart-refuses-its-tube-at-a-coarse-eps
kind: issue
title: A rod through a loft leaning 8 or more is refused at 1e-6: limb 3 straddles on the oblique chart
status: open
opened: 2026-12-25
priority: P0
cost: M
---

The solid is a barrel lofted through three rectangles (half-widths 1, 1.3, 1
in `x`) that leans `lean` along `y` a unit of height, so its two spline walls
have charts as oblique (`Host::leaning`,
`crates/sweep/tests/a_rod_through_a_lofted_wall.rs`). A round rod along `x`
goes into one wall. At ε = 1e-6 the pocket (`subtract`) and the boss
(`union`) refuse alike, and build at 1e-9:

| `lean` | rod radius | at 1e-6 | at 1e-9 |
|---|---|---|---|
| 1, 2, 4 | 0.05, 0.11, 0.2 | build | build |
| 8 | 0.05, 0.11 | refuse | build |
| 8 | 0.2 | build | build |
| 16 | 0.05, 0.11, 0.2 | refuse | build |

A rod of 0.2 that goes on through the second wall refuses at 1e-6 too, leaning
8. Each with the rod's axis at the wall's middle and at (0.03, 0.07) off it. The
refusal is `Escalated { Coincidence(Section, Moot) }`, its predicate
`SectionLimbRead::TubeTransversalityStraddle`, with margins such as
`[-1.20, 24.9]` and `[-0.05, 24.3]`.

**Cause.** Limb 3's enclosure of the crossing, over a box about one stretch
of the carrier, holds zero where the stretch is long and the chart oblique.
The march's step goes as `ε^¼`, so a stretch at 1e-6 is 5.6 times as long as
at 1e-9. Taking the march's fit rung (`SSI_STEP_DEVIATION`) ten times finer,
so its steps 1.8 times shorter, builds all four poses at `lean = 8`, and none
at 16. Nothing asks for the shorter stretch: `refine_by_certificate`
(`crates/geom-brep/src/ssi/refine.rs`) adds samples where limb 1 or 2
refuses, and returns a refusal of limb 3 as it is.

PR 10732 works on limb 3's tube.

**Fix, to be weighed.** Refinement answers limb 3's straddle with samples
too, where the box that straddled lies, as it answers limb 2's residual; or
the tube cuts a stretch finer than the carrier's own spans.
