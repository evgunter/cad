---
id: a-mugs-handle-cannot-be-filleted-where-it-meets-the-cup
kind: issue
title: A mug's handle cannot be filleted or chamfered where it meets the cup: a torus and a cylinder that share no axis have no band
status: parked
priority: P1
cost: M
opened: 2026-12-24
blocked_on: [a-blend-against-a-cone-or-a-torus-is-not-fitted, a-fillet-along-two-crossing-cylinders-refuses]
---

## Witness

Found by the review of PR 10527 (BORDERS), which made the mug itself build:
a cylinder of radius 40 mm and height 90 mm, united with a whole ring of
major radius 25 mm and minor radius 5 mm, upright and centred on the wall
at (40, 0, 45), then hollowed by a cylinder of radius 37 mm from 4 mm up.
`Node.fillet` of 1 mm on one of the edges where the ring meets the wall
refuses:

> … non-(plane–plane / plane–sphere / sphere–cone / … /
> cylinder–cylinder)). Recourse: use plane, sphere, cylinder or cone
> supports; they must be coaxial surfaces of revolution sharing a rim, or
> planes or cylinders sharing a ruling; other pairs need the
> canal-surface approximating blend (not implemented)

A chamfer there refuses too, by the review's report; only the fillet was
run again here. The review reports that main refuses it too. It is the next step of whoever draws a mug.

It is the band that `a-fillet-along-two-crossing-cylinders-refuses` asks
for, on another pair of supports.

