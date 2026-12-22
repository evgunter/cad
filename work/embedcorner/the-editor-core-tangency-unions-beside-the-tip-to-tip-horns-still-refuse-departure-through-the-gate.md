---
id: the-editor-core-tangency-unions-beside-the-tip-to-tip-horns-still-refuse-departure-through-the-gate
kind: issue
title: Two editor-core tangency rows still refuse a union at the Departure arm through the at-rest gate after the tip-to-tip horns are parted, untraced
status: open
opened: 2026-12-20
priority: P2
cost: M
---


Found by `embedcorner/horns-tip-to-tip` (PR 9617). Its unit row's
section "Beside it in editor-core" measured these tests through the
at-rest gate on 2026-12-17 and was not re-taken after the fix; this
re-takes it, row by row.

## Measured

`editor-core`'s `intent_s6_d_tangency` and `intent_s6_e_traced_on_a_face`
(24 rows, the slow set with them), on MEASUREMENT ONLY merges of PR
9617's head `ca743cb4dd` (main `770ef2e487` with PR 9614) into the gate
measure `embedcorner/horns-tip-to-tip-gate-measure` (`origin/embedgate/gate`
`10dca666b7` merged with main):

- with the fix, `embedcorner/horns-tip-to-tip-fix-gate-measure-ec`
  `21d5bcd189`, probe run 50573201818: 22 pass, 2 red:
  `intent_s6_d_tangency::a_tangent_arc_leaving_the_trace_proves` and
  `intent_s6_e_traced_on_a_face::a_boss_traced_on_a_hole_drilled_through_the_same_chart_proves`;
- with the fix's two changes off (the wedge, and the tied corner left to
  its tie), `…-gate-measure-base-ec` `ba53e422f0`, probe run
  50575395921: 15 pass, 9 red, the two above among them.

Every red is the union refusing at `Departure`, "whether the boundary
meets itself is undecided" (none `Crosses`). The rows stop at their
first refused union, so this counts rows, not unions; the 2026-12-17
count of unions and the shared cells (`5v5×11v1` at `10v1`, `10v1×11v1`
at `11v1`, …) came from a traced measure branch, `318e7949da`, and were
not re-taken.

## What to do

Trace the two rows' refusals on the gate measure (which pair, which
shared cell, which reading refuses) and say whether either is the
tip-to-tip shape or another. Both block the at-rest gate's landing as
the unit's witness did.
