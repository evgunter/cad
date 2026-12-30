---
id: a-ball-tilted-1e-5-off-a-posts-ruling-refuses-a-sector-side-at-the-least-eps
kind: issue
title: A ball on a post's wall, its pole 1e-5 off the ruling, refuses a sector side at the least ε, in every operation and order
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found measuring `an-arc-running-close-by-a-balls-pole-refuses-its-azimuth-period`
at `e31cb30b31b`, 2026-12-29.

A post of radius 1 and height 2 about `y`, and a ball of radius 0.2 centred on
its wall at `(1, 0, 0)`, its pole tilted 1e-5 from the ruling toward the wall's
normal. At ε 1.37e-12 all three operations refuse, in both orders:

```
Escalated(AskedReading { decision: Coincidence(SectorSide, Moot),
  diag: Indeterminate { margin: 1.999955756559757e-12, .. } })
```

Tilts of 1e-6, 1e-4, 1e-3 and 1e-2 build and mesh at that ε. Tilts between
those were not run, nor this one at another ε.

Not traced. The margin is `(0.2 · 1e-5)² / 2`, which is how far the round wall
leaves its tangent plane over the pole's distance from the ruling. If that is
what is read, the tilts that refuse are those that put it in the band: some
8e-6 to 2.6e-5.

## Done when

The pose builds in every operation and order at its volume, held by a row, or
the page that states the sector side's reading says why it is not decided.
