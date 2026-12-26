---
id: a-loft-whose-sections-part-only-in-their-tangents-loses-the-hinges-wall
kind: issue
title: At a dual, a loft hinged on a side that its sections move apart has no wall there, so its faces' volume derivative misses the wall's part
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Found by SPLINEWALL while making a collapsed side readable at a dual
(`splinewall/a-spline-walls-collapsed-side-is-not-read-at-a-dual`), which
is what lets such a loft finish there.

## The finding

A side that is one curve in two sections of a loft has no wall between
them (`crates/sweep/src/loft.rs`, the void walls of `assemble`), and the
two caps share its one edge. That is decided on the values, as every
verdict is. Where the two sections carry it at different tangents, the
side is one curve at this parameter and two beside it, with a wall
between them whose area opens at first order. The body has no face to
hold that motion.

Measured at ε 1e-9: the square `sweep::test_support::PINNED_SQUARE` under
itself turned 0.5 about its side `x = −1`, one section sliding along its
own `x`. The volume summed over the dual body's own faces (each wall by
Gauss's rule, each cap by the fan of its edges' ends) against the central
difference of the family, both sections slid and the fourth wall in:

| which section slides | over the body's faces | the family |
| --- | --- | --- |
| the upper | 0.7990 | 0.9589 |
| the lower | 0.7990 | 0.9589 |

A corner alone that the sections part is right: the walls beside it carry
each section's own motion (`skin::pin_strips`,
`a_pinned_corner_moves_as_each_section_does`). Its vertex holds one of
the two motions, the first section's. So does a revolved wall's pole
whose row opens.

No measurement of the kernel reports the wrong number today, because a
spline wall's volume refuses at a dual (`QuadratureUnsupported`). A door
that measures one would.

`a-revolved-cylinders-sensitivity-reads-one-end-of-its-leg` is the same
class: one description kept for two that agree only in value.

## What would settle it

Either the loft refuses at a dual where the held side's two copies carry
different tangents, naming the side, or the reader of a volume's
derivative adds the void wall's part. The first is a refusal read off a
tangent, so it is a refusal of the sensitivity and never of the body.
