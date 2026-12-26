---
id: a-profile-director-holds-one-direction2-and-reads-a-straight-pieces-heading
kind: unit
title: A profile's direction reads an earlier piece's heading, a turned direction or a traced face's tangent, and a point slides along one
status: parked
opened: 2026-11-02
priority: P1
cost: H
blocked_on: [a-profile-point-reads-an-earlier-pieces-centre-or-vertex, a-director-holds-one-direction2-written-as-an-angle-or-a-ray]
parent: a-profile-cannot-refer-to-its-own-earlier-parts
---


Unit U4 of `work/selfref/a-profile-cannot-refer-to-its-own-earlier-parts`, the build Ev ruled on `[ev]` PR 6289. The scope, the crossings and the pinned mechanic are in that row's 2026-11-02 cut section, under U4. Its design residue (Q1–Q15) was ruled on `[ev]` PR 6346; see that row's ruled section. Cut by the VSEAM orchestrator.

## 2026-12-26: cut in two, and scoped again (SELFREF orchestrator)

The written forms are now `a-director-holds-one-direction2-written-as-an-angle-or-a-ray`, which does not wait for U3. This row keeps the reads and the moves:

- **`Heading { piece, sense }`, of any drawn piece**, and not only of a straight one: PATHS §1b has "the direction it leaves along", which for an arc or an ellipse arc is its start tangent. `PieceEmission` does not report that yet, and its `on_side` drops the winding that it needs.
- **`Slide`** of a point along a direction by a length (Q10), and **`Spin`** of a direction by an angle. A point turned about a point is `a-profile-point-has-no-2d-spin-move`.
- **The tangent of a traced face.** `AlongTrace` becomes a `Direction2` definition that names its own face and crossing (the longer §1b, from `[ev]` PR 8631, in place of Q12's piece). REPEAT's `the-four-fillet-verbs-and-their-arrival-states-retire` changes the data that the step names, and this unit makes it a definition. `coincide.rs::leaves_along_a_trace` proves tangency by recognising the step, so it moves too.
- The value of a `Heading` is the read piece's ray, bit for bit, and the reverse negates it exactly.
- **`Heading` also reads the loop's entry** (`[ev]` PR 11422): its written bearing, or the first piece's departure where a self-aiming leg left it.

## 2026-12-26: what U3 leaves for this (SELFREF orchestrator)

U3 (PR 11664) built the reads of a point, and a heading's read is an arm beside them: its locator with a key (`PieceRead`), the order rule and its refusals (`PointFault`, asked at both doors, and at evaluation for a count that only it knows), the resolution during the walk (`ProfileProgram::resolve_with`), the report of a dropped step (`Maintenance::StrandedPoint`), an address for a step that the same edit adds (`StepRef::Written`), and the crossing of split and inline (the first seat's image, and the others re-pointed at it). Extend each, and write no second one. `Pose2Def::Along`, a revolve's, already has the key.

`Doc::line_fault` asks the step's verb whether a role is straight, and not the partition, since the doors judge no outline. A heading asks the same question.
