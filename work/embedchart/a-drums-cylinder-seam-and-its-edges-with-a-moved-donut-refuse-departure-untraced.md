---
id: a-drums-cylinder-seam-and-its-edges-with-a-moved-donut-refuse-departure-untraced
kind: issue
title: A drum joined to or cut by a moved donut refuses Departure on three kinds of pair, whose last cells are not traced
status: open
opened: 2026-12-23
priority: P2
---

## Finding

From the torus-line lane (2026-12-23, f64, ε 1e-9), on
`germ_torus_components::a_drum_against_a_moved_donut_passes_the_germ_mint`,
on main with PRs 9967, 9971 and 10029 and the obtuse-corner change. Of the
11 bodies the test reaches in 15 minutes, 8 are `Embedded` and three refuse
`Uncertified`, `Departure`. **None of the pairs is traced**: what is below is
the walk's own count, asked pair by pair.

Two bodies of 8 faces refuse on the same three kinds, with equal counts:

| pair | faces | shared | splits | certified |
|---|---|---|---|---|
| `3v1`, `4v1` | cylinder, cylinder | edge 7v1 | 184 | 49 |
| `9v3`, `11v3` | plane, torus | edge 15v5 | 699 | 66 |
| `4v1`, `11v3` | cylinder, torus | edge 13v3 | 134 | 18 |

On the other body they are `1v9`, `11v1` at 21v3; `2v5`, `6v3` at 9v3; and
`1v9`, `2v5` at 10v3. The first pair is the drum's one cylinder either side
of its own seam.

A third body, of 12 faces, refuses on two torus/torus pairs: `4v3`, `14v1` at
vertex 25v3 (211 splits) and `10v9`, `12v1` at vertex 27v3 (290).

## What is next

The last cells of each pair: which presentation each face has there, and
what the corner is. The torus/torus pairs may be one of the two kinds
already filed for such pairs, a seam of two shared edges or an extent that
spills over its seam; that is not checked.
