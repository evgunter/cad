---
id: a-fold-at-an-edges-end-shorter-than-rounding-reads-seam
kind: issue
title: A flush edge reads as a seam where its wall lies the wrong way at one end over less of it than rounding holds
status: open
opened: 2026-12-29
priority: P3
cost: E
---

Found by a fuzz of `contact::sides_along` (`crates/geom-brep/src/contact.rs`), the only
such pose in 120,000.

## What

A flat wall in the floor `z = 0`, of degree 1 along its edge and across it, beside
the plane of the floor. The edge runs along the x axis from 0 to 1, and the wall's
next row is at `(x, y, 0)`:

| `x` | Edge's weight | Next row's weight | `y` |
|---|---|---|---|
| 0 | 1 | 0.9489047023906798 | 1.0424727724617384 |
| 1 | 4.3136647359121185e-5 | 2.816993778285597e-9 | -2.227093604751522e-9 |

At `x = 1` the next row lies the wrong way by 2.2e-9, which is 2.2 ε at 1e-9 and
some 1600 ε at 1.37e-12. It does so over the last 1.5e-13 of the edge, or 6e-18 of its
parameter, which no `f64` beside 1 tells from the end. At both ε the edge reads
`Seam`, where it should be unread. At 1e-6 the turn is within the band.

## Why, as far as known

Not traced. The coefficient at that end is some 1e-17 of its neighbour's, so a sum
of the two in `f64` keeps nothing of it: a blend such as `a + (b - a)` gives exactly
zero, and a zero at the end is divided out as a point's is.

