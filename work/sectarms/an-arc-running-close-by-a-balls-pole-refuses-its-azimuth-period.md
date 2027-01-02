---
id: an-arc-running-close-by-a-balls-pole-refuses-its-azimuth-period
kind: issue
title: a spline arc that runs by a ball's pole within some 1e-8 refuses at the azimuth's period gate, and which operand comes first decides it
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by `sectarms/a-loop-on-a-spline-chart` (PR 10689, 2026-12-24). A post
of radius 1 and height 2 about `y`, and a ball of radius 0.2 centred on its
wall at `(1, 0, 0)`, its pole tilted from the ruling toward the wall's
normal; all three operations, both orders.

Past a tilt of 50 ε the ball's vertex is off the wall, and the section arc
runs by the pole at `0.2` of the tilt. The body refuses `ResultInvalid`,
`Certify`, `Escalated { check: AzimuthPeriod }`:

| ε | tilt | the gate | what is built |
|---|---|---|---|
| 1e-6 | 51, 130, 1000 ε | passes | builds and meshes |
| 1e-9 | 51, 55 ε | refuses in both orders | |
| 1e-9 | 100, 130 ε | refuses with the post first | ball first, `∪` and `∖` mesh and `∩` does not |
| 1e-9 | 160, 1000 ε | passes | builds and meshes |
| 1.37e-12 | 51, 300, 1e3, 1e4 ε | passes | builds, and none meshes |
| 1.37e-12 | 1e-7 | passes | builds, and three of the six mesh |
| 1.37e-12 | 1e-6, 1e-4, 1e-3, 1e-2 | passes | builds and meshes |
| 1.37e-12 | 1e-5 | not reached | refuses earlier, at a sector side |

Measured at `e31cb30b31b`, 2026-12-29. At 1.37e-12 the gate refused every
tilt from 51 to 1e4 ε on 2026-12-24, and refuses none now; what changed that
is not looked into. The poses that do not mesh are
`work/tesslane/a-cap-whose-pole-is-a-micron-inside-its-rim-chords-the-rim-too-finely-to-wind.md`,
and the tilt of 1e-5 is
`work/sectarms/a-ball-tilted-1e-5-off-a-posts-ruling-refuses-a-sector-side-at-the-least-eps.md`.

The table is of tilts toward the wall's normal. Tilts turned the other way
were last measured on 2026-12-24.

## Why it refuses, and why one order alone

The section is one closed loop round the ball's axis, cut at one vertex, so
its azimuth turns once and its true headroom `2π − sweep` is zero. Both ends
of the arc stand beside the pole, at a lever of 1.0e-8 (51 ε) to 2.6e-8
(130 ε). The headroom computed there is 2e-9 to 1.4e-8 rad, under 1e-15 m
where it lies, and the gate turns it into metres at the ball's widest lever,
0.2: 1.07e-9 to 2.7e-9, in the band.

The arc's end parameter is one rounding apart in the two orders
(0.41839703693962627 and 0.4183970369396262), and beside the pole one rounding
is some 6e-9 rad. So the two headrooms differ by about a factor of two and
fall either side of ε.

A gap in azimuth is a length only at the lever where it lies. Two readings
keep to that, neither built:

- the record says that the loop's two ends are one vertex, so its whole turn
  is known, and what is left to measure is whether another stretch of the arc
  comes over the ends, at that stretch's own lever;
- the headroom is read at the greatest lever over the parts of the arc whose
  azimuth comes within the headroom's size of the sweep's least or greatest.
  `ProjectedImage::sweep_box` cuts the ends finely enough.

The gate and why the projected lane keeps it are in
`work/pcert/projected-period-gate-stands-in-for-a-winding-bound-a-spline-carrier-has-none.md`.

## Done when

The table's poses at 1e-9 build in both orders at their volumes, held by rows,
and a net whose arc comes over its own ends still refuses, held by a row and a
mutant. The meshing and the sector side are the other two rows'.
