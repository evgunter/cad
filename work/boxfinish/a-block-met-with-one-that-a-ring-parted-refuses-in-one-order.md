---
id: a-block-met-with-one-that-a-ring-parted-refuses-in-one-order
kind: issue
title: A plate met with a wider one that a V-ring cut a disc free of refuses GermOrderRead in one order, and builds in the other
status: open
opened: 2026-12-27
priority: P1
cost: M
---

**Found** counting the drawn chains of PR 11920's review, once a line parallel to a cone's generator had its
root. `f64`, default ε. Main at 19e6194f885 has it too.

**The least document.** A plate `[-2, 2] × [0, 1] × [-2, 2]`, and a wider one `[-3, 3] × [0, 1] × [-3, 3]` less a V-ring:
(radius, height) (1, 1), (0.85, -0.5), (1.2, -0.5), revolved about `y`. The ring cuts a disc free of the wider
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

**Not cured by** `boxfinish/probe-og` at 57a2ec3b2f9, where a zero between two opposite germs is an answer: each line of the
table reads the same there.

**Not known**: which vertex asks for the order. By the numbers it is where the two circles' seam vertices are at
one place.

**Done when** both orders answer alike, with a row.
