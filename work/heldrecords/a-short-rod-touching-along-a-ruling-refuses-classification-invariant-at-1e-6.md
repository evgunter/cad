---
id: a-short-rod-touching-along-a-ruling-refuses-classification-invariant-at-1e-6
kind: issue
title: Two rods touching along a ruling, the second thirty ε tall at ε 1e-6 with both seams on the ruling, refuse ClassificationInvariant
status: closed
opened: 2026-12-16
closed: 2026-12-24
priority: P2
---


Found in fix pass 2 of PR 9314 (`heldrecords/at-rest-table-reach`), the
delta review's S5: the rods row's pin had skipped ε 1e-6, and pinning it
there read this.

## The pose

`crates/editor-core/tests/union_fold_face_face_touch.rs`,
`two_rods_touching_along_a_ruling_build_at_every_seam_phase`: rods of
radius 0.5 about (0, 2.5) and (1, 2.5), each profile split in two at its
own phase. The first is 1 tall; the second is 3e-5 tall. At ε 1e-6 the
second rod is thirty ε tall, three escalation bands. The union is
`union_over`.

## Measured at ε 1e-6

| seam phases | merge base `35b84a523f` | PR 9314 head |
|---|---|---|
| (0, 0) | refuses `Escalated`, `Coincidence(Contact)`, 1.8e-9 in band | refuses `ClassificationInvariant` |
| (0, π/2) | builds | builds |
| (π/2, π/2) | refuses `Escalated`, `Census(Touch)` | builds |

The base was read by a hosted probe at 1e-6 (throwaway branch
`heldrecords/arr-rods6-base`), and the head locally.

At (0, 0), both rods' seams lie on the ruling, so each half-wall ends on
the line. The base levered the touch's second order at the strip's
length, where its sagitta, 1.8e-9, is in band. PR 9314 levers it at how far
the half-walls run off the line, so the touch no longer refuses there, and
the union goes on.

It then stops at `crates/topo/src/boolean/mod.rs:8313`. The edge–edge
records of the line touch are read off vertex pairs, and the two seam
edges along the line are read at other than their two ends. The strip is
three bands long, so its ends' vertex pairs are within reach of each
other's.

## What it asks

A pose three bands long is a refusal of its own, typed. A
`ClassificationInvariant` names a kernel defect. Either the vertex pairs
of a strip that short should refuse in band where they are read, or the
line touch's edges should be read off their own ends.

The pin holds the head's reading at 1e-6, so this row's fix moves it.

## 2026-12-18 — the pose builds at 1e-6 (`heldrecords/tangent-lump-shared-run`)

With a glued tangency's sector readings levered at the faces' shared
run (`the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach`),
the (0, 0) pose at ε 1e-6 builds: two solids, volume π/4·(1 + 3e-5),
no face–face record, confirmed at `Bar::Tier3Prime`, like the other
phases (the rods row's pin now asserts it at every ε row). The
`ClassificationInvariant` at the line touch's ends does not fire. Why it
no longer does was not traced: the vertex pairs at the strip's ends are
read where they were, and what this row asks of a pose three bands long
(a typed refusal, or the touch's edges read off their own ends) stands
unanswered by this pose.

## Closed (2026-12-24, tracker clean-up): fixed

PR 9565. `two_rods_touching_along_a_ruling_build_at_every_seam_phase` (sweep) holds the thirty-ε rod at the phase of both seams on the ruling, building through tier 3′ at every ε. The generalisation this row also speculates about has no failing pose.
