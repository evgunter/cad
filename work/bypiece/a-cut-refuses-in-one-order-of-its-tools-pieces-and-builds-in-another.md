---
id: a-cut-refuses-in-one-order-of-its-tools-pieces-and-builds-in-another
kind: issue
title: A cut by three or more flush pieces that rest or overlap refuses in one order of the pieces and builds in another
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Finding

`t − (p ⊔ q ⊔ r)` unites the pieces in the tool's order, two at a time, and a
step of that union can refuse where another order's steps do not. No two orders
give two answers. Over a reviewer's lattice of flush bricks, six orders a pose,
2 poses of 150 differ (16 of 500 before two other causes were cured):

- target [0, 4] × [3, 5] × [1, 5], pieces [0, 3] × [3, 6] × [3, 5],
  [1, 6] × [3, 5] × [2, 4], [3, 5] × [3, 4] × [1, 2] and
  [0, 2] × [2, 3] × [0, 5]: builds 11 in that order. With the third and fourth
  first, a step refuses `ResultInvalid` (a flat face's boundary runs the wrong
  way round).
- target [1, 6] × [0, 1] × [0, 4], pieces [4, 6] × [3, 5] × [2, 3],
  [3, 4] × [0, 6] × [3, 5] and [1, 4] × [1, 6] × [1, 4]: refuses in that order,
  since a step cannot carry a record (`CarryRefused`, stale). With the third
  first and the first last it builds 19.

Main refuses every one of these four orders, so the ones that build are new.

The second pose is the union's own: the same pieces united two at a time, in the
same order, refuse with the same `CarryRefused`. The first is not. United two at
a time in the refusing order the four pieces build. The cut's fold differs from
that in being given every verdict beforehand, and by the group: the two pieces
that come first in that order do not meet.

## What a fix needs

The two refusals cured where they arise: the carry of a record in the union, and
the fold's step where its verdicts are given (`run_members`,
`crates/topo/src/boolean/nary.rs`). Trying another order where one refuses would
hide them, and would make the cost of a cut turn on its refusals.

## Measured again, 2027-01-02 (`f563aab9b16`)

**The first pose is cured**: it builds in all 24 orders. Its cause was that of
`four-boxes-of-a-cuts-tool-refuse-to-unite-in-five-orders-of-twenty-four`, which
PR 11556 mended.

**The second still refuses** in the same way, and so do smaller ones. Three boxes
that overlap or rest, and no cut: [3, 4] × [0, 3] × [3, 4],
[2, 4] × [1, 3] × [3, 4] and [1, 3] × [3, 4] × [2, 4]. Their `Union` refuses
`CarryRefused` (`Stale`) where the second comes last, and builds in the four
other orders. The cut by the three does as the union does. In about 1,500 random
arrangements of three boxes this was the one refusal of a union, and it always
came in two orders of six. What is left here is that carry.
