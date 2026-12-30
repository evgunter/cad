---
id: a-rod-and-what-it-was-cut-from-refuse-to-unite-in-the-join
kind: issue
title: A rod united with the body it was cut from stops in the join, on a tilted ball, a cylinder and a cone
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found by the unit of `work/sectarms/a-ball-cut-by-a-rod-combines-with-neither-again.md`.
Before it these refused earlier, at a corner.

## What

A is a ball with its poles off the rod's axis, a cylinder or a cone's frustum,
and B is a rod across it. The poses are `ball(TILTED)`, `cylinder` and `cone`
of `crates/sweep/tests/a_body_cut_by_a_rod_combines_again.rs`. At 1e-9:

| Operation | Ball | Cylinder | Cone |
| --- | --- | --- | --- |
| `B ∪ (A ∖ B)` | `Escalated`, ±2.0e-8 | `Escalated`, ±2.0e-8 | `Escalated`, ±2.2e-8 |
| `(A ∖ B) ∪ B` | `NullPairForeignLoop` | `RingHomingAmbiguous` | `RingHomingAmbiguous` |
| `B ∪ (A ∪ B)` | `Escalated` | see below | `Escalated` |
| `(A ∪ B) ∖ B`, `(A ∪ B) ∩ B` | `NullPairForeignLoop` | see below | `RingHomingAmbiguous` |

`Escalated` is `BooleanJoin`'s, on a face the join made. Its margin encloses
zero from both sides, so it says nothing of the body. The ball with its poles
along the rod's axis builds all of these.

On the cylinder every operation of `B` with `A ∪ B` stops earlier, at
`Coincidence(SectorSide)` on `EntersRead::Enters`, margin 1.17e-9. Neither
`sectors::one_edge` nor the glue's record at a corner
(`one_section::BoundsOnOne`) reaches that reading: it stops there with both.

Not traced.

## Done when

The table's operations build with the right volumes at 1e-6, 1e-9 and
1.37e-12, or have rows that say what stops each.
