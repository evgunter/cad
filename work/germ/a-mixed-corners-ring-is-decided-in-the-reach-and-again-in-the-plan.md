---
id: a-mixed-corners-ring-is-decided-in-the-reach-and-again-in-the-plan
kind: issue
title: A mixed corner's ring is decided twice per corner, once in the reach and once in the plan, so the convention's rows land twice in the decision trail
status: open
opened: 2026-12-01
priority: P3
cost: E
---


Filed by GERM's S2 lane (`germ/sizes-s2`), from the S2 review (R2).

## Measured

Ruled Q8 (`docs/GERM-SIZES-BUILD-SPEC.md` §3) mints a mixed corner's
torus as `Size(r + r)` and then `RingTorus::of` on the run's band, and
says no second decision is added. The decision is made in
`open::planar::mixed_corner_geometry`, which two callers reach for one
corner: `reach::mixed_corner_reach` (predicate 2's reach) and
`open::planar::mixed_corner_plan` (the carve's plan). So the
convention's rows `torus_tube_positive` and `ring_torus_convention` land
twice per mixed corner in the decision trail. The two decisions read
the same numbers on the same band, so they agree. The trail still
records two.

`BlendError::CornerRing` is not reachable from a request before
predicates 1 and 2: a ring inside the band is a radius inside the band,
which the battery's levered predicates escalate first. The in-crate row
`open::planar::tests::a_mixed_corners_ring_is_minted_on_the_runs_band`
reaches it by calling the plan directly.

## What a fix has to supply

One decision per corner: the reach and the plan sharing one minted
geometry, or the plan reading the ring the reach decided.
