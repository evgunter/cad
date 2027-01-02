---
id: a-bend-notched-through-its-walls-own-seam-refuses-its-union-at-the-notchs-corner
kind: issue
title: A pipe's bend notched through its walls' own seam refuses the union with the piece: an arc at the notch's corner is Unplaced
status: open
opened: 2026-12-29
priority: P0
cost: M
---

Found 2026-12-29 by the lane on
`an-elbow-cut-across-its-joint-refuses-the-union-on-a-contact-of-no-margin`.

## What

A bend is cut by a tool that takes the half `y > 0` of it between two planes
through its own axis, so that every cut edge in its walls is a circle, and
`y = 0` runs through the two seams of the tube. Both parts build. **Their union
refuses** `LineMaterialUnread { why: Unplaced }`, at ε 1e-9 (the others were not
run on the bend alone):

| tube radius on ring | notch, rad | `y > 0` | `y > 0.4 r` |
|---|---|---|---|
| 0.25 on 1 | 0.3 to 0.6, 0.3 to 0.5, 0.4 to 0.7 | refuses | unites |
| 0.1 on 1 | 0.3 to 0.6 | refuses | unites |
| 0.01 on 0.13 | 0.1 to 0.3 | unites | unites |

An elbow notched so over its joint refuses on some sizes and unites on others,
at the notch's corner in the bend and not at the joint: 0.25 on 1 unites with
the far plane at 0.2 rad and refuses with it at atan 0.2. There it is the same
at 1e-6, 1e-9 and 1.37e-12, in both operand orders. A straight bar notched at
its seam unites.

## Where

`boolean::recl::resolve_edge_edge`, in `membership`: the line cone answers
`Unread::Arc { sector: Some(1), why: Unplaced }`. At that vertex the uncut part
has the torus three times (its seam and the notch's circle), and the two planes
of the notch, and the piece has the torus once and the same two planes. The
representative is the notch's circle, along `y`, and the two parts' copies of it
differ in direction by 1e-16. One size passes and another does not, so I would
look first at a tie that rounding breaks. That is not traced.

## Done when

The bends of the table unite in both orders at the three ε.
