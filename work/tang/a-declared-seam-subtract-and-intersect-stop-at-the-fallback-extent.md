---
id: a-declared-seam-subtract-and-intersect-stop-at-the-fallback-extent
kind: issue
title: The sphere-capped tube declared a Seam builds its union, and its subtract and intersect stop at the fallback extent
status: closed
closed: 2026-11-29
opened: 2026-10-02
priority: P1
cost: M
---


## What

The sphere-capped tube, walls declared `Seam` and discs `Rest`, builds
its union in both orders
(`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`,
`the_sphere_capped_tube_builds_with_its_walls_declared_a_seam`). Its
`tube ∖ cap`, `cap ∖ tube` and `tube ∩ cap`, under the same
declarations, refuse `FallbackExtentUnsupported`: "the sphere's section
circle runs near the plane face's boundary — whole-circle membership
cannot be certified from the enclosures, and no crossing layer saw an
event". The row pins it.

## Why it is wrong

The answers are closed-form: the tube, the half ball, and empty (the
two share only the disc and the rim). The ops take the no-crossings
fallback, and its containment read of the sphere's section against the
disc lands on the rim itself, which is the disc's boundary. The union
never asks that question, because the declared-REST zip removes the
discs first.

## A declared sphere `Rest` stops at the same question (`reach/rest-mate-intersect-diff`)

A ball of radius 0.5 seated in a hemispherical cup (the profile
`(0, −1) → (1, 0)` arc, `→ (0.5, 0)`, `→ (0, −0.5)` arc, revolved a
full turn about `y`), the cup's inner sphere face × the ball's declared
`Rest`: the union builds at `π/6 + 7π/12 = 3π/4`, and `∩`, `cup ∖ ball` and
`ball ∖ cup`, in both operand orders, refuse `FallbackExtentUnsupported`
with this item's sentence ("the sphere's section circle runs near the
plane face's boundary"), operand the ball. Before
`ops.rs` `Exempt::Rest` answered the sphere pair they refused `SpheresMeet`
(nested margin zero) one arm earlier. The ball's equator lies in the
cup's rim plane, on the boundary of the rim annulus, so the plane arm
meets exactly this item's circle-on-a-boundary read; a ball filling a
spherical cavity has no plane face and builds every op.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: the no-crossings fallback (ops.rs face_boundary_meets) is reached only because the declared Rest/Seam cover takes the rim events away; stage 4's Zero glue replaces that cover. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## Released by INTENT stage 4 E (`intent/s4-e-glue-on-zero`) (2026-10-09)

E glues the discs and the seam walls undeclared as the declared scene does (`crates/topo/src/boolean/glue.rs:40`). The tube's union is now the declared union bit for bit (`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`, `a_dome_abutting_on_the_rim_undeclared_is_the_declared_union`). The no-crossings path is unchanged. `tube ∖ cap`, `cap ∖ tube` and `tube ∩ cap` still refuse `FallbackExtentUnsupported`, which the row pins (`pi_seam_and_kiss_through_the_boolean.rs:338`–`:349`). The defect stands: the fallback's containment read of the sphere's section lands on the disc's rim.

## Parked on INTENT stage 4 (2026-10-12)

This row acts on declared contacts: a declared `Seam` / `Rest` pair, or a declared tangency. D10's stage 4 retires the declared pairs, the undeclared refusals and the stored tangent-joint flags, so widening it now would widen a path D10 is removing. It is parked on `intent-stage4-is-built` and is re-read against the built code when that row closes (TANG orchestrator).

## The D10 hold has lifted (2026-11-03)

`intent-stage4-is-built` closed on 2026-10-24, and INTENT closed on
2026-10-30 with D10's umbrella row (#6103,
`docs/doc-ledger/intent-leaves-the-tracker.md`), so the parking above
no longer stands. Dispatchable: the first step is the re-read against
the built code that the section above names.

## Closed (2026-11-29)

Re-measured on `origin/main` at `20dc54cd7`, both fixtures, every op,
both orders, at ε 1e-9, 1e-6 and 1e-12 (the same at each row):

- **The ball in the cup** already answers every op at its closed form,
  moved since this row was written (PR 7602's plane arm, as INSIDE's
  note guessed): `∪` 3π/4, `∩` empty, `cup ∖ ball` 7π/12,
  `ball ∖ cup` π/6, in both orders.
- **The sphere-capped tube**'s `∖` and `∩` still refused
  `FallbackExtentUnsupported`, but no longer at the plane arm: the
  sphere scan now passes the disc, and the section pass refused the
  wall × sphere pair R-tan on `cs_wall_reach`. The ball is coaxial with
  the wall at its radius, so the carriers are tangent along the rim
  circle, which `of_pair_section` reads R-tan; the glue door had glued
  that pair a rim junction (`RimJunction` rows on both walls), which the
  crossings path exempts and the no-crossings path did not read.

Fixed at that reader: the no-crossings section pass answers a glued
junction whose held section is the one parallel the carriers are
tangent along, read by the pair's own coaxial pose
(`geom_brep::PairPose::tangent_parallel`, through
`section_cert::lone_tangent_parallel`; `ops::Exempt::NoCrossings`). A
tangent pose's one listed component is no count on its own
(`work/secttorus/torus-torus-tangent-arm-counts-a-stand-in-loop.md`),
so the G1 torus chain of `mate7a_torus_rest` keeps refusing.
`tube ∖ cap` is the tube (2π), `cap ∖ tube` the half ball (2π/3), and
`∩` empty in both orders, aligned and at every turn of
`the_sphere_capped_tube_builds_with_its_hemisphere_turned`. Pinned in
`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`
(`tube_and_cap_part`, read by both capped-tube tests, and
`a_ball_seated_in_a_hemispherical_cup_answers_every_op`).
