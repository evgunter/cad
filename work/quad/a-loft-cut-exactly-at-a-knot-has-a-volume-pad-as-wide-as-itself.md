---
id: a-loft-cut-exactly-at-a-knot-has-a-volume-pad-as-wide-as-itself
kind: issue
title: A round loft cut exactly at an inner knot has halves whose volume pad is as wide as their volume
status: open
opened: 2026-12-24
priority: P1
cost: M
---

A round loft of radii 1, 1.4, 1, 1.4, 1 at z = 0, 1, 2, 3, 4, degree 2, has
an inner knot at z = 1.5 and one at 2.5. Its own volume reads
19.57539 ± 6.2e-6. Its halves, at ε 1e-9:

| cut at z | above | below |
|---|---|---|
| 1.4999 | 11.5576029 ± 1.9e-6 | 8.0177866 ± 4.3e-6 |
| 1.5 | 13.4720 ± 6.468 | 6.4062 ± 6.190 |
| 1.51 | 11.5136864 ± 1.9e-6 | 8.0617030 ± 4.3e-6 |
| 2.5 | 10.2520 ± 11.788 | 9.0396 ± 15.235 |

The boolean's half with a box is the same number, bit for bit, so the
fault is the measure's (`topo::mass_properties`) and not either cut's. The
enclosure holds the volume, and the at-rest gate passes it: a further cut
of the half at z = 1.4 leaves a slab that reads −0.64 ± 3.63.
