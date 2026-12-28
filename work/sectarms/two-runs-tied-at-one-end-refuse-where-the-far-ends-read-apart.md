---
id: two-runs-tied-at-one-end-refuse-where-the-far-ends-read-apart
kind: issue
title: A plate with an edge through the kiss of two joined tubes refuses at every angle but square: two runs tied at one end, unread, whose other ends read apart
status: open
opened: 2026-12-24
priority: P2
cost: E
---


`tied_held` (`crates/topo/src/boolean/insert.rs`) refuses
`ClassificationInvariant` ("a limit, not a broken invariant: two runs tied
at one end, unread, whose other ends the tie's reading orders"). Its doc
argues the answer, that the runs nest and neither holds the other's cut,
and refuses because no pose was known to reach it. This one does.

The pose: two unit tubes about `(±1, 0)`, one tall, joined along their
kiss, against a plate `[-5, 5] × [-4, 0]` of the same height turned about
the kiss. The tubes' cap corners are cut along the plate's top only when
the plate is square to the line of the kiss, and there the two runs' ends
lie at corners' bounds. Turned, they lie inside one sector and tie.

Measured at ε 1e-9 over 83 turns and six ops (498 ops): main builds 262
and refuses 236. With `CutOrder::Tied(_) => Ok(false)` there, the argued
answer, 116 of the 236 build and none is lost; every volume is the closed
form (`40 ± π`, `π`) and every body validates at tier 3. PR 10478 leaves
the arm as it was.

What would close it: that answer, with the pose as its row.
`work/cleavetail/a-fate-cut-placement-limit-refuses-in-the-voice-of-a-kernel-bug.md`
names the same arm.
