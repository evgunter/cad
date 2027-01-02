---
id: a-ball-with-a-pocket-at-its-pole-refuses-to-unite-with-the-whole-ball
kind: issue
title: A ball with a pocket whose corner is on the ball's pole refuses to unite with the whole ball
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [a-wedge-of-270-degrees-with-a-side-on-a-balls-seam-refuses-in-one-operand-order]
---


## What

The unit ball about `y` (one face, its seam on `+x`), less the block
`0 < x < 0.25`, `y > 0.5`, `0 < z < 0.3`. The block has an edge on the ball's
axis, so the pocket has a corner on the pole, and its side `z = 0` lies in the
seam's plane. The cut builds. Its union with the whole ball refuses:

    JoinDesync { what: "every chord arc separates a loose scaffolding pair" }

at ε 1e-9, 1e-6 and 1.37e-12. Its union with the piece that was cut out builds
in both orders at the ball's volume. Found by the review of PR 12234, on its
base as on its head.

## Relation

`work/borders/a-wedge-of-270-degrees-with-a-side-on-a-balls-seam-refuses-in-one-operand-order.md`
has the same words from a wedge with a side on a ball's seam. The cause may be
one. Neither is traced.

## Done when

The union above is the ball, at its volume, in both orders at the three ε.
