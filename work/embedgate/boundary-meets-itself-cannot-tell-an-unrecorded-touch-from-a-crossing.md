---
id: boundary-meets-itself-cannot-tell-an-unrecorded-touch-from-a-crossing
kind: issue
title: BoundaryMeetsItself cannot tell an unrecorded touch from a crossing, so a door's dropped record reaches the user as their geometry crossing itself
status: open
opened: 2026-12-06
priority: P3
cost: M
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---


## Finding

Named by both designers of the self-contact fork (PR 8574,
2026-12-06). The engine's `Crosses` reads two faces meeting off every
tie; where a door built a touch and wrote no record (the ~135 slit,
keel and pinch rows of the gate's census), the user is told their
boundary meets itself, when the fault is the door's. Once doors record
(PR 5967's decisions 2 and 3), a cheap improvement: on a `Crosses`
witness, ask the census's self-touch reading at the witness, and where
it reads a rest name `UnrecordedContact` (the census's own finding)
instead.
