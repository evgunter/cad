---
id: a-plane-tilted-45-degrees-against-a-torus-refuses-its-march-at-limb-three
kind: issue
title: A plane tilted exactly 45° against a torus's axis refuses its plane × torus march at limb 3 with an unclassifiable margin, in all six ops at every ε
status: closed
closed: 2026-12-20
opened: 2026-12-17
priority: P0
cost: H
refs: [c5-plane-torus-cone-cylinder-arms]
---


Filed by SECTTORUS's c5 survey (2026-12-17, main `8bb750d9d5`), which measured what `c5-plane-torus-cone-cylinder-arms` still carried.

## Measured

The donut is `sweep::revolve` of a circle of radius 0.5 centred at `(2, 0)` (two half-circle arcs, vertices at `(2, ±0.5)`) about the `y` axis, `Revolution::Full`. The partner is a half-space: a square bar 12 wide and 12 deep extruded from a frame at `o` along the unit normal `n = (sin a, cos a, 0)`, so its near face is the plane `n·(p − o) = 0`.

With `a = 45°`, every op in both member orders (∪, ∩, both ∖) refuses, at ε 1e-6, 1e-9 and 1e-12:

`GermSectionUnbuilt { Torus × Plane, why: Carry(March(TubeNotOneArc { rungs: 16, cause: Undecided(Indeterminate { MarginDiag(Invalid), band 1e-9..1e-8, "ssi_tube_one_arc" }) })) }`

The same holds through the centre, through `(0, 0.05, 0)`, `(0.05, 0, 0)` and `(0, 0.1, 0)`, and on a fatter torus (`R = 1`, `r = 0.6`). The union at 44.9° and 45.1° builds at every ε, as do 30°, 40°, 44°, 46°, 50°, 60° and 70° through the centre, and every op's volume matches an independent quadrature of the torus past the plane to about 1e-6. So the refusal is tied to the angle, not to the plane passing the centre.

## Where it is raised

`geom_brep::ssi::certify` `limb_three`, its `Shortfall::Undecided` arm. The `MarginDiag::Invalid` is not a measurement: that arm builds it from `Margin::of(NaN)` on purpose (corrected 2026-12-17; the survey read it as a NaN decided).

**Cause (measured, the lane's 2026-12-17 report):** every rung's `one_arc_r3` stops at `face_roots(..) == None`: `face_walk` on one box face reaches `EXIT_DEPTH` at a piece whose section crosses the box boundary transversally, exactly on a box edge. The cover's boxes are carrier hulls grown by one pad on every axis (`Box3::pad`), so for a section in a plane with normal (a, b, 0) the hull's (x_max, y_min) edge lies on that plane when |a| = |b|. The ℝ³ walk isolates a root only strictly inside a face piece, so a root on a face's edge belongs to no piece. Near-ties (44.99999°) build; moving the edges off the plane in a throwaway experiment built 45° union with volume matching quadrature to ~1e-12.

**Decision (2026-12-17):** two designers, weighing the question blind (`docs/DESIGN-FORK-PROTOCOL.md` dispatch; analysis branch `analysis/design-fork/a-crossing-on-a-box-edge`), agreed on one final state: the ℝ³ one-arc walk counts every simple crossing of a box's boundary once, wherever it falls (inside a face, on an edge, at a corner, on a cut of the walk's own), and refuses only a touch or an arc along the boundary; the cover is unchanged. Moving the cover off the tie (per-axis pads, nudged retries, oriented boxes) was rejected by both: it moves the tie rather than removing it, or breaks "the region banked is the region proved". The ratified claim (README C2, two simple solutions on the boundary) stands; only its means clause ("ℝ³ faces by Krawczyk") is re-worded with the code. Not put to Ev: one answer, no ratified principle changed (CLAUDE.md, a detail is the current means). The mechanism (an edge cell read by the section direction's signs, or a fold piece across the edge with a hulled Jacobian) is the lane's.

## Why P0

A plane at 45° to a torus's axis is normal geometry, and union, intersect and subtract all refuse it.

## Done when

The six ops build at 45° at the three ε, on both tori, with their volumes checked against the quadrature, and the cause is named and fixed where it lies rather than skirted for this pose.

## Closed (2026-12-20, PR 9541)

The ℝ³ one-arc walk now counts a simple crossing of a box's boundary on an edge, at a corner or on a cut of its own (a fold of the boundary across it), and one root once. The donut and the (1, 0.6) torus at exactly 45° build all six ops at 1e-6 and the default ε, through the centre and off it, with volumes against quadrature. At 1e-12 the donut builds; the (1, 0.6) torus stands down at ring homing past a certified march, which is `a-tilted-plane-against-a-donut-refuses-ring-homing-uncrossable-at-1e-12` (P2), not this row. The walk's remaining residue (a crossing a hair off an edge it does not cross stalls) is on ssiarith's slate.
