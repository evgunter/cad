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

## Beside the knot (2026-12-26)

A cut a few ε to either side of a knot, which leaves a sliver of a span in one
half, reads in line with the cut on it. The lower half of the same loft on main
at fd78c439ef6, ε 1e-9, against the closed form:

| cut at z = 1.5 | below | miss |
|---|---|---|
| ± 10 ε | 8.018224040, 8.018224128, each ± 4.33e-6 | −1.4e-8 |
| ± 500 ε | 8.018221897, 8.018226271, each ± 4.33e-6 | −1.4e-8 |
| ± 2000 ε | 8.018215335, 8.018232833, each ± 4.33e-6 | −1.4e-8 |

At 1.37e-12, ± 10 ε: each ± 8.4e-9, 3.4e-12 off the closed form.

Both halves of a second round loft, radii 1, 1.4, 1.4, 1 in three arcs, its one
knot at the middle, cut at the same six places and on the knot, at both ε. Its
volume reads 16.145989249 ± 1.32e-5 at 1e-9 and 16.1459893112 ± 1.29e-8 at
1.37e-12. The halves add up to it well inside those pads at every cut. A half
cut beside the knot is ± 7.30e-6 at 1e-9, at every distance, and one cut on it
± 6.43e-6; at 1.37e-12, ± 1.43e-8 and ± 1.27e-8.

No test holds these: each cut takes the boolean some 50 s at 1e-9 (test build),
and `a_round_loft_cut_on_its_walls_knots_holds_its_halves` holds the knot
itself, a float beside it and 1e-14 beside it.
