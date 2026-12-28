---
id: a-loft-cut-exactly-at-a-knot-has-a-volume-pad-as-wide-as-itself
kind: issue
title: A round loft cut exactly at an inner knot has halves whose volume pad is as wide as their volume
status: closed
closed: 2026-12-26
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

## Closed (2026-12-26)

PR 10736 (425caefb740) closed it, on the evening of the day that this row
was filed. A cut on a knot has edges that run along the knot to within
their rounding, so a piece of one is in no one knot span of the chart, and
the trimmed lane bounded its whole column to first order. The lane now reads
the column up to the knot, and charges only the strip between.

Read again on main at 4ac905217d9, ε 1e-9, against the closed form
(`round_below` in `crates/sweep/tests/a_cut_loft_unites_again.rs`):

| cut at z | above | miss | below | miss |
|---|---|---|---|---|
| 1.4999 | 11.557602866 ± 4.3e-6 | +1.4e-8 | 8.017786622 ± 4.3e-6 | −1.4e-8 |
| 1.5 | 11.557165403 ± 4.0e-6 | +1.3e-8 | 8.018224085 ± 4.0e-6 | −1.3e-8 |
| 1.51 | 11.513686464 ± 4.3e-6 | +1.4e-8 | 8.061703025 ± 4.3e-6 | −1.4e-8 |
| 2.5 | 8.018224115 ± 6.6e-6 | +1.7e-8 | 11.557165373 ± 6.7e-6 | −1.7e-8 |

A float to either side of a knot reads the same.
`a_round_loft_cut_on_its_walls_knots_holds_its_halves` holds these, and the
slab from 1.4 to 1.5, to the closed form and to the resolution asked for.
