---
id: halves-of-an-egg-cut-through-its-poles-do-not-unite
kind: issue
title: Two halves of an egg cut through its poles refuse to unite
status: open
opened: 2026-12-29
priority: P2
cost: M
---

An egg cut by a plane through its axis comes back as two halves that measure
right. Their union refuses in both orders, typed, at ε 1e-6, 1e-9 and 1.37e-12
(`splice/pole-split`, release):

| egg | cut | the union refuses |
|---|---|---|
| a quarter, one wall | 45° | `PierceLeverUnread { cause: Unbounded }` |
| whole, two walls | 0°, 30°, 100° | the same |
| whole, four walls | 0°, 30°, 45° | `SplineCrossingUnsettled { why: Floor }`, on a meridian edge of one half against a wall of the other |

A spheroid stored as a net does as the egg does.

**Not traced.** By reading: a face's curvature arm has no bound over a wall with
a collapsed side, since the chart's normal vanishes there
(`curvature_arm`'s rows on a wall collapsed at the edge), and a meridian edge
of one half and a wall of the other share both poles, where the crossing search
finds no floor. The halves' own faces in the plane are one plane's, so the
union has coincident faces as well.

**Done when** the two halves unite in both orders to the whole's closed form.
