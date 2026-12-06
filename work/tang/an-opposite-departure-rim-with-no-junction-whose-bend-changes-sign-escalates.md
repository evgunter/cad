---
id: an-opposite-departure-rim-with-no-junction-whose-bend-changes-sign-escalates
kind: issue
title: A seam rim whose faces leave on opposite sides, glued no junction, with a bend that changes sign round it still refuses Escalated
status: open
opened: 2026-11-29
priority: P3
cost: M
---


Filed by the TANG lane on PR 7870 (2026-11-29): the blind spot of that
PR's sweep, not measured.

## The hypothesis

`boolean::verify_distinct` refuses `RimOverlapArmUnbuilt` only on a
nested rim (`nested_rim`: `RimRouting::Seam` and `Departure::Same`). A
rim the routing reads as the seam with the faces leaving on OPPOSITE
sides, which `junction_of` does not glue because an operand's own rim
edge is not a convex crease (a flange), reaches the tangency table; where
its bend changes sign round the rim (the bend-away elbows of
`crates/editor-core/tests/a_pipe_unions_with_its_elbow.rs` do, at their
neutral points), the table rejects on its second-order row and the door
refuses `Escalated` ("ill-conditioned"), which the pose is not.

## What is owed

A fixture that builds the pose (an elbow bent away off a cap whose rim
edge is concave, e.g. off a counterbore's floor), its door row measured,
and the honest answer: the junction's wedge decided another way, or a
typed refusal naming what is not built.
