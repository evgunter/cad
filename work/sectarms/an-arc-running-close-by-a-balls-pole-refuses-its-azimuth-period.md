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

| ε | post first | ball first |
|---|---|---|
| 1e-6 | 51 to 1000 ε build | the same |
| 1e-9 | 51 to 130 ε refuse, 160 ε builds | 51 ε refuses, 55 ε builds |
| 1.37e-12 | every tilt measured refuses, 51 to 1e4 ε (1.4e-8) | the same |

The table is of tilts toward the wall's normal. Turned the other way, 300 ε
builds in three of the six at 1.37e-12 and refuses in three; 300 ε at the
other two ε is as in the table.

The post cut by a ball tilted 1e-3 builds at all three. The margins at 1e-9
are in the band (-2.8e-9 to 1.03e-9). At 1.37e-12 the margin is an enclosure
with its low end under zero (-1.6e-6 at 51 ε).

The gate and why the projected lane keeps it are in
`work/pcert/projected-period-gate-stands-in-for-a-winding-bound-a-spline-carrier-has-none.md`.
Why the order changes its reading is not looked into.

## Done when

The table's poses build in both orders at their volumes, held by rows.
