---
id: an-l-whose-inner-wall-moves-leaves-two-segments-gap-open
kind: issue
title: A sketch of an L whose inner wall is a variable leaves the gap between two of its segments open over a box of a millimetre
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
pr: 11024
---

Row 7 of `a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`, which has the harness. It is the sketch's own
gate: the same outline extruded would stop there too (read, not run).

**The document.** An L with corners `(0,0) (2,0) (2,1) (x,1) (x,2) (0,2)`, `x = 1 ± 1e-3` or
`x = 1.2 ± 1e-3`. Two segments move: `(2,1)–(x,1)` changes length, and `(x,1)–(x,2)` slides sideways.

**The reading.** `profile::Gate::SegmentGap`, once in the profile's validation:

| `x` | leaf | margin |
|---|---|---|
| 1 | ±6.25e-5 about the nominal | `[-3.907e-8, 3.907e-8]` |
| 1 | the outer tenth, 1e-4 wide | `[-2.503e-8, 2.503e-8]` |
| 1.2 | ±6.25e-5 about the nominal | `[-4.884e-8, 4.884e-8]` |
| 1.2 | the outer tenth, 1e-4 wide | `[-3.129e-8, 3.129e-8]` |

It closes at ±1e-7. The margin is about 6e-4 of the leaf's width, and zero is inside it wherever `x` is,
though no two segments of the L that do not touch come nearer than 1 m. So two that share a corner are
the likely pair, and the two that move share `(x,1)`: which pair it is was not traced.

**Done** when the L reads its segments' gaps over a millimetre as it does at `f64`.

## Closed

A pair of segments is one question of validation (`profile::Gate::SegmentsMeet`), and the record holds its answer and not the readings that settled it. The gap is still asked first. It is a screen that leaves nothing behind, so its sign bounds no range and an undecided one splits no leaf.

The pair was not the two segments that share `(x,1)`, whose gap is never asked. It was the shelf `(2,1)–(x,1)` and the top `(x,2)–(0,2)`, which share no corner and end level at `x`, 1 m apart.
