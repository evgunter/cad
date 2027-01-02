---
id: a-block-met-with-one-that-a-ring-parted-refuses-in-one-order
kind: issue
title: A plate met with a wider one that a V-ring cut a disc free of refuses GermOrderRead in one order, and builds in the other
status: parked
opened: 2026-12-27
priority: P1
cost: M
blocked_on: [a-run-between-two-vertices-at-one-point-is-refused]
---

**Found** counting the drawn chains of PR 11920's review, once a line parallel to a cone's generator had its
root. `f64`, default ε. Main at 19e6194f885 has it too.

**The least document.** A plate `[-2, 2] × [0, 1] × [-2, 2]`, and a wider one `[-3, 3] × [0, 1] × [-3, 3]` less a V-ring:
(radius, height) (1, 1), (0.85, -0.5), (1.15, -0.5), revolved about `y`. The ring cuts a disc free of the wider
one, so it is two solids that touch along the circle where the ring's tip lies in the top.

| operation | answer |
|---|---|
| the ringed one met with the plate | builds, 2 solids |
| the plate met with the ringed one | `Escalated`, `GermOrderRead::Order`, margin 0 |
| the plate less the ringed one | the same |
| the plate united with the ringed one | builds, 1 solid |
| the ringed one united with the plate | the same escalation |

The margin is zero, or 5.5e-17 with the ring turned 0.3. The two tops lie in one plane there, and the ringed
one's holds two edges along one circle.

In the review's 250 drawn documents every meet with the drawn plate first refuses so, 121 of them where main
refused `SolidsOverlap` before it came to this.

## Traced 2026-12-28, by run at 6ba8b882678

1. **Two vertices at one point.** The disc and the plate round it each have a cone seam that ends at the same point
   of the plate's top. Two vertices pierce the top there, and the kernel hangs both pierces in one ring.
2. **Each tie rests on the other.** Each pierce has one run, whose two germs are the circle's tangent both ways: run 0
   is (−t, +t), run 1 is (+t, −t), and their bends are equal. `tie_breaks_after` (`vtxfac.rs`) orders two tied germs by
   their partners, which here are the other tie: sine 0, and nothing to order it by.
3. **The other order never asks.** With the ringed one as B, its sectors at the vertex read `[Out, In, Out, Out]`, a run
   at each vertex. As A the same two vertices have no run: the flat sector in the shared plane reads `Out` for B and
   `In` for A. A union is the mirror.
4. **The tie is not the cause.** Answered by hand, neither way builds. Where an arc ends before the next one starts, all
   three operations refuse in the join, `LoopTurn`, `Together` of two edges: the one circle twice. The other way round
   they escalate there, `Together(Edge, Closing)`, 3.3e-16.
5. **Not cured by** PR 11973 (a zero between two opposite germs is an answer) and PR 11970 (whole corners), both merged
   in: the same refusals, with the tie answered or not.
6. The order that builds has the right volume, `16 − 0.2π`. `validate_pseudomanifold` answers `CensusUndecidable` on
   it, the cross-solid backstop (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).

**Waits for** `a-run-between-two-vertices-at-one-point-is-refused`, step 4 of `what-a-point-holds`: the one point's two
vertices fused, and the run between them contracted.

**Done when** the plate `[-2, 2] × [0, 1] × [-2, 2]` met with the ringed one builds in both orders, at the volume
`16 − 0.2π`, with a row, and the less and the united answer in both orders too.
