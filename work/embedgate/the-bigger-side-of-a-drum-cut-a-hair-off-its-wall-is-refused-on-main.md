---
id: the-bigger-side-of-a-drum-cut-a-hair-off-its-wall-is-refused-on-main
kind: issue
title: The bigger side of a drum cut 1e-5 off its wall is refused by main's embedding question, at the cut's tip and out of cell pairs
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

The unit drum, `z` from 0 to 1, cut by the plane through `(1, 0, 0)` that leans
1e-5 off its wall: the first of the poses of
`a_rigid_turn_keeps_a_slivers_volume`. Asked on main of 2026-12-28 (`dd2b6988ed`), `f64`,
ε 1e-9, 65,536 cell pairs, optimised, each pair of faces with their own selves.

- **The sliver that the cut takes off is embedded**, as built and turned: at most
  4,244 splits, the wall against the cut.
- **The bigger side is refused**, though it is valid:

| faces | verdict | splits | seconds |
| --- | --- | --- | --- |
| the wall `4v1` and the cut `9v1` | `Budget`, out of pairs | 65,533 | 585 |
| the lower end `2v1` and the cut | `Floor`, at the head of edge `12v1`, 3.3e-15 along it | 5,769 | 90 |
| the lower end and the wall | the same | 25 | 0.01 |

The turned body stops at the same head. The cut touches the lower rim at one point,
its tip.

At ε 1e-6 and at 1.37e-12 this cut is not made, so there is no body to ask.

**On the gate** the wall and the cut are signed by the wall's bend
(`injective::bows_off`, PR 10600), and its rows finish both sides of such cuts.
Main does not have it.

## Next

Not traced: which cell of the wall and the cut stays open, and why the head stops
where it does; and whether the head stops on the gate too. Not tried: PRs 12051,
12037 and 12028.
