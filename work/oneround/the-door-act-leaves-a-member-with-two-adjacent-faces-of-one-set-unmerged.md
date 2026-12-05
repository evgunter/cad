---
id: the-door-act-leaves-a-member-with-two-adjacent-faces-of-one-set-unmerged
kind: issue
title: The glue door's act leaves a member with two adjacent faces of one set on one record and unmerged: the one-key surgery the settled mechanics owe is not built
status: open
opened: 2026-12-05
priority: P1
cost: M
---



Found on 2026-12-05 by the lane building `one-record-per-set-of-faces-is-built`, stage 1 (PR 8330).

## What

`the-one-record-rule-leaves-its-mechanics-at-seven-sites-unsaid`, "Settled without a ruling", names a gap the door's act opens: a member with two adjacent faces of its own in one set is not maximal after the act (`reduce::gate_maximal_faces`, `NonMaximalFaces`). The door is to follow the act with the merge's one-key surgery on its working copy.

Stage 1 (`boolean::glue`'s `KeptSet::act`) re-points each set's faces and does not follow with that surgery. The operation then meets such a member at `reduce::gate_maximal_faces` and refuses `NonMaximalFaces`.

## Measured

No test of topo, sweep, editor-core or step-import reaches it: none moves to `NonMaximalFaces` in stage 1's differential against `oneround/ev-one-record-per-set` at `877b48a052` (ci profile, 1e-9 and 1e-12). No body showing it has been built yet. It needs two adjacent faces of one operand, on two records, each read Zero against a record of the other operand's set face.

## Fix

After the act, the door runs the merge's one-key runs on each working copy (`merge_coplanar_faces_one_key`'s run, a run on one key reading nothing). The naming carries what the merge absorbed back to the operand's face keys, so the result's holdings still name every input face. A row: a body that reaches it, building with the member's two faces merged, and red where the surgery is taken out.

Priority P1: the settled mechanics owe it, and PR 7926's branch should not reach main without it or a ruling that drops it.
