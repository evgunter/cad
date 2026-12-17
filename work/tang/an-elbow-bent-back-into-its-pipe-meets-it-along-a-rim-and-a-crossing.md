---
id: an-elbow-bent-back-into-its-pipe-meets-it-along-a-rim-and-a-crossing
kind: issue
title: An elbow revolved off a pipe's cap and bent back into the pipe overlaps it: the rim is a nested touch, the carriers cross beside it, and no overlap arm builds it
status: closed
opened: 2026-11-22
priority: P1
cost: M
closed: 2026-11-29
---


Found by HELDRECORDS' elbow lane (2026-11-22), filed here because the
pair is an overlapping tangency at a rim: the nested-touch side of the
rim routing and the overlap the membership decides, TANG's ground.

## Measured

The pipe of
`crates/editor-core/tests/a_pipe_unions_with_its_elbow.rs` (the ring
`circle(1)`, `circle(0.6)` extruded 2 along z) and the same loops drawn
on a cap and revolved a quarter turn about a line in the cap's plane
three units off the pipe's axis. Four of that file's eight poses bend
the elbow back INTO the pipe, a turn of +π/2 off either cap (the Start
cap's frame faces the other way): off the End cap (z = 2) the elbow
spans z ∈ [−2, 2], off the Start cap (z = 0) z ∈ [0, 4]. For these the
two outer walls leave the shared rim on ONE side, so no junction glues
there, and the bend runs through the pipe's material: its outer torus
crosses the pipe's cylinder beside the rim.

Today each refuses at the glue door, as it did before the junction
lane: the door reads the rim by the tangency table along its turn,
where the bend's relative curvature passes through zero, and that
reading lands in the band (`BooleanError::Escalated`, pinned in
`an_elbow_bent_back_into_its_pipe_refuses_its_rims_at_the_glue_door`).
These poses owe a true answer of their own: the union built by the
overlap lane at its closed form (the pipe's volume plus the elbow's
less their shared region), or a typed refusal naming the unbuilt
overlap arm, with a recourse that can be followed.

## What is owed

The overlap arm for two operands that share a rim as a nested touch
(normals agreeing, one departure side) while their carriers cross
beside it, or the typed refusal that names it. Not measured: where
the membership and the section walk stop on this pair today, behind
the crossing layer's refusal.

## Closed (2026-11-29): the typed refusal landed, the arm filed

The door was not asking the right question of these rims. Its in-band
reading (`BooleanError::Escalated`, "ill-conditioned at this ε") was
the tangency table's second-order row rejecting a margin decided at
−7.07, far outside the band: `|κ_rel|` under its drift bound where the
bend passes through zero. The pose is decided, not ill-conditioned:
`κ_rel` reads definitely positive at some stations of the rim and
definitely negative at others, so the walls cross beside it. The door
now reads that (`contact_verify::bend_changes_sign`) on a nested rim
(`nested_rim`: the seam routing, one departure side) and refuses
`BooleanError::RimOverlapArmUnbuilt`, a limit whose recourse (bend
one part the other way, so that its face leaves the rim away from the
other) the poses bent away follow. Pinned in
`an_elbow_bent_back_into_its_pipe_refuses_its_rims_as_an_unbuilt_overlap`
(the pipe and the rod, every wall pair at the door and the union) and
`contact_verify`'s
`a_rim_whose_bend_changes_sign_reads_both_signs_at_its_stations`.

Behind the door the crossing layer stops twice before the section walk
(measured by local bypass): the overlap arm is an H-sized mechanism,
filed with those stop points as
`a-nested-rim-whose-bend-changes-sign-has-no-overlap-arm`.
