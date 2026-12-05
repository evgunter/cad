---
id: the-glue-doors-pairs-come-from-box-overlap-so-what-is-held-depends-on-the-frame
kind: issue
title: The glue door's pairs come from box overlap with no touch test, so what is held, chained and moved depends on the frame
status: parked
opened: 2026-12-05
priority: P1
cost: M
blocked_on: [8351]
---

Found on 2026-12-05 by the lane building `one-record-per-set-of-faces-is-built` (PR 8330), measuring the walled body for PR 8351. Parked on PR 8351: what a set is at the door, and whether a pair chains only where its faces meet, is that PR's question to Ev. Nothing here is fixed before the answer.

## The defect

`boolean::glue::decided_glue` takes its candidate pairs from `overlapping_pairs(GLUE_PAIRS, a, b, ..)`, which admits two faces whose boxes overlap within the band. It then holds a pair on the rule's Zero reading of each face against the other's record over that face, with no test that the two faces touch. So what the door holds, chains and moves depends on the frame the bodies are written in, through their axis-aligned boxes.

## The body (measured, PR 8330's `-wip` head, a scratch in-crate probe `boolean::q_probe::q_head`)

- **A:** the walled body. A slab x in [-50, 1] whose top leans 0.3 eps per unit (A1), united with a wall [1, 2] x [0, 1] x [-1, 1], united with a level slab x in [2, 53] (A11).
- **B:** the block [1.2, 2] x [0, 1] x [0, 1]. Its bottom B2 is 0.2 short of A1, so B2 touches A11 along x = 2 and does not reach A1.
- **Axis-aligned:** the door holds five pairs, (A11, B2) Rest among them, and not (A1, B2). The union builds: 10 faces, tier 3 green.
- **Both bodies turned 45 degrees about z** (`RigidMotion::turned(origin, z, Turns::new(1, 8))`): the door holds (A1, B2), whose faces are 0.2 apart. That pair chains with (A11, B2) through B2, and the door refuses `NoRecordHolds { faces: [[1v1, 11v9], [2v1]], undecided: true }`. So does the union.

The other half, read by a designer on PR 8351 and not measured here: where a record does hold such a chain, a face that touches nothing of the other operand can be moved onto its record.

## Pinned

`one_record_per_set_probes::a_turned_cut_holds_a_pair_whose_faces_never_meet` (topo) pins the turned body as it stands: the union refuses `NoRecordHolds` turned and builds axis-aligned. It changes when PR 8351 is answered.
