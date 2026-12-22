---
id: a-plane-tilted-45-degrees-against-a-torus-refuses-its-march-at-limb-three
kind: issue
title: A plane tilted exactly 45° against a torus's axis refuses its plane × torus march at limb 3 with an unclassifiable margin, in all six ops at every ε
status: dispatched
opened: 2026-12-17
priority: P0
cost: H
refs: [c5-plane-torus-cone-cylinder-arms]
branch: secttorus/tilt-45-march
---


Filed by SECTTORUS's c5 survey (2026-12-17, main `8bb750d9d5`), which measured what `c5-plane-torus-cone-cylinder-arms` still carried.

## Measured

The donut is `sweep::revolve` of a circle of radius 0.5 centred at `(2, 0)` (two half-circle arcs, vertices at `(2, ±0.5)`) about the `y` axis, `Revolution::Full`. The partner is a half-space: a square bar 12 wide and 12 deep extruded from a frame at `o` along the unit normal `n = (sin a, cos a, 0)`, so its near face is the plane `n·(p − o) = 0`.

With `a = 45°`, every op in both member orders (∪, ∩, both ∖) refuses, at ε 1e-6, 1e-9 and 1e-12:

`GermSectionUnbuilt { Torus × Plane, why: Carry(March(TubeNotOneArc { rungs: 16, cause: Undecided(Indeterminate { MarginDiag(Invalid), band 1e-9..1e-8, "ssi_tube_one_arc" }) })) }`

The same holds through the centre, through `(0, 0.05, 0)`, `(0.05, 0, 0)` and `(0, 0.1, 0)`, and on a fatter torus (`R = 1`, `r = 0.6`). The union at 44.9° and 45.1° builds at every ε, as do 30°, 40°, 44°, 46°, 50°, 60° and 70° through the centre, and every op's volume matches an independent quadrature of the torus past the plane to about 1e-6. So the refusal is tied to the angle, not to the plane passing the centre.

## Where it is raised

`geom_brep::ssi::certify` `limb_three`, its `Shortfall::Undecided` arm: the one-arc walk (`ssi/one_arc.rs`, `four.rs`) returns no classifiable margin (a `MarginDiag::Invalid`, a NaN decided). A tie in the walk's chart or side choice at `|n_x| = |n_y|` is the suspect, not yet traced. The raising file is SSIARITH's and SSIEDGE's ground; the pose and its march (`ssi::plane_torus_ssi`) are this track's.

## Why P0

A plane at 45° to a torus's axis is normal geometry, and union, intersect and subtract all refuse it.

## Done when

The six ops build at 45° at the three ε, on both tori, with their volumes checked against the quadrature, and the cause is named and fixed where it lies rather than skirted for this pose.
