---
id: a-loft-does-not-meet-or-unite-with-a-part-cut-from-it
kind: issue
title: A loft cut in two by a plane refuses to meet either half
status: open
opened: 2026-12-26
priority: P0
---

## What

A loft and a half cut from it share the half's walls, and the half lies inside
the loft: their meet is the half, their union the loft, the loft less the half
is the other half, and the half less the loft is empty. Measured 2026-12-28 on
main at 0a429e6f53a, the same at ε 1e-6, 1e-9 and 1.37e-12, on three lofts (stations at z 0, 1 and 2,
degree 2: square with half widths 1, 1.2 and 1, the same with its sides
bulged, and square with each station turned 0.2 rad past the last). *W* is the
whole loft; each line reads the same for the three lofts and for either half:

| cut | operands | union | less | meet |
|---|---|---|---|---|
| level, z > 1.3 | W, half | builds | builds | `CurvedBooleanUnsupported` |
| level, z > 1.3 | half, W | `PointSplitCarrierUnsupported` | the same | the same |
| upright, x > 0.3 | W, half | builds, with 4 edges and 4 vertices more than the loft | builds | `CurvedBooleanUnsupported` |
| upright, x > 0.3 | half, W | `CurvedBooleanUnsupported` | empty, rightly | `CurvedBooleanUnsupported` |

What builds has the right volume. A cylinder by revolution cut level answers
all of them, in both orders.

## A notch in place of a cut

Measured 2026-12-26 on a branch, at ε 1e-6, on the square loft and the bulged
one. The notch is `x > 0.3`, `−0.4 < y < 0.35`, `0.5 < z < 1.1`; "piece" is
what it took and "rest" what it left:

| operands | union | less | meet |
|---|---|---|---|
| W, rest | `ShellWitnessExhausted` | builds | `CurvedBooleanUnsupported` |
| W, piece | builds | builds | `CurvedBooleanUnsupported` |
| rest, W | `CurvedBooleanUnsupported` | `ShellWitnessExhausted` | `ShellWitnessExhausted` |
| piece, W | `CurvedBooleanUnsupported` | empty, rightly | `Euler(DescriptionUncertified)` |

## Why

Not traced. `CurvedBooleanUnsupported` is raised in many places; it is not
`boolean::join::choose_roles`'s ring closed along an edge, which none of the
notch's lines reaches. That the level cut depends on which operand comes first
is a defect of its own, whatever the cause.

## Done when

Each line builds or refuses for a cause with a row of its own.
