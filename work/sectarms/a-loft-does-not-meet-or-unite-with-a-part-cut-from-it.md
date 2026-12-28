---
id: a-loft-does-not-meet-or-unite-with-a-part-cut-from-it
kind: issue
title: A loft refuses to meet, and mostly to unite with, a part that was cut from it
status: open
opened: 2026-12-26
priority: P1
---

## What

A loft and a part cut out of it share the part's walls, and the part lies
inside the loft, so their meet is the part and their union the loft. Measured
2026-12-26 at ε 1e-6 alone, on `sectarms/side-end-one-ladder` at 2c17b22452d,
on the square loft (stations at z 0, 1 and 2, half widths 1, 1.2 and 1,
degree 2). "Piece" is what the tool took and "rest" what it left. *W* is the
whole loft:

| tool | operands | union | less | meet |
|---|---|---|---|---|
| the notch | W, rest | `ShellWitnessExhausted` | builds | `CurvedBooleanUnsupported` |
| the notch | W, piece | builds | builds | `CurvedBooleanUnsupported` |
| the notch | rest, W | `CurvedBooleanUnsupported` | `ShellWitnessExhausted` | `ShellWitnessExhausted` |
| the notch | piece, W | `CurvedBooleanUnsupported` | empty, rightly | `Euler(DescriptionUncertified)` |
| z > 0.6 | W, either part | builds | builds | `CurvedBooleanUnsupported` |
| z > 0.6 | either part, W | `PointSplitCarrierUnsupported` | the same | the same |
| y > 0.13 | any | `Escalated` (`Coincidence(Sectors)`) | the same | the same |

What builds has the right volume and area. The loft with bulged sides did the
same for the first six lines. The notch is `x > 0.3`, `−0.4 < y < 0.35`,
`0.5 < z < 1.1`.

## Why

Not traced, and not compared with main before that branch. The
`CurvedBooleanUnsupported` is one of several places that raise it: whether it
is `boolean::join::choose_roles`'s, a ring closed along an edge that its two
halves do not stand either side of, is the first thing to ask.

## Done when

Each line builds or refuses for a cause with a row of its own.
