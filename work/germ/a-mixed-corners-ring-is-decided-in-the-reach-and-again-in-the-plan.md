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

Ruled Q8 (the `[sizes]` build spec (`docs/GERM-SIZES-BUILD-SPEC.md`, deleted when its last stage merged; read it at `358240c112`) §3) mints a mixed corner's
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

## The corner sphere, the same way (S3a)

Filed by GERM's S3a lane (`germ/sizes-s3a`). A convex or concave
corner's sphere takes `corner_ball`'s minted radius, and S3a mints its
radius witness (`geom::Radius::of_size`, `surface_radius_positive`)
where each of the two callers states the sphere: `reach::corner_reach`
and `open::planar::corner_plan`, through `arms::ball_radius`. One
corner's radius is so decided twice on the same band, as its ring is.
The mint's refusal is likewise reached by no request: predicate 1
escalates a radius in the band first, so S3a's fix pass types it as the
surgery's invariant (`BlendError::SurgeryInvariant`, its detail
`sweep::blend::arms::BALL_PAST_THE_BAND`), and a mutant minting the
ball on `Band::least()` stays green through the door. The same fix
serves both: the plan reading the geometry the reach minted.

## S3b: `CornerRing` becomes the invariant it is

Filed by GERM's S3b lane (`germ/sizes-s3b`). The torus now holds its
ring (`geom::RingTorus`), and the corner's is minted by
`arms::corner_ring` (`RingTorus::of_sizes` over `Size(r + r)` and the
ball's size, the tube under `torus_tube_positive`). As the measurement
above says, no request reaches its refusal past predicate 1, so S3b
types it as the sphere's is: `BlendError::CornerRing` retires into
`BlendError::SurgeryInvariant` (`arms::RING_PAST_THE_BAND`), its
`pncad-py` tag `corner_ring` with it. The in-crate row reaching it by
calling the plan directly
(`open::planar::tests::a_mixed_corners_ring_is_minted_on_the_runs_band`)
now reads that invariant. The double decision per corner stands as
above, for the ring and the sphere alike.
