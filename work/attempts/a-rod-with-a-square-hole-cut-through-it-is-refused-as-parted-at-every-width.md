---
id: a-rod-with-a-square-hole-cut-through-it-is-refused-as-parted-at-every-width
kind: issue
title: A turned rod with a square hole cut through it is refused as Parted at every width tried, and no decision turned
status: open
opened: 2026-12-29
priority: P1
cost: M
---


**A drive of a turned rod less a square bar that goes through it is refused at once**,
no leaf split, with `RefusalReason::Parted` at the subtraction: the box's record is not
its witness's, though no decision turned. A certificate is lost at each width tried.

**The pose**, at ε = 1e-9:

- the rod: the rectangle `(0, 0)`, `(0.5, 0)`, `(0.5, 2)`, `(0, 2)` turned whole about
  `y`, so of radius 0.5 and from `y = 0` to 2;
- the bar: the square of half side 0.15 about the origin, extruded 4 along `z`, placed
  unturned at `(0, p, -2)`, so it goes square through the rod's axis;
- `p` is 1, free by ±1e-9, ±1e-6 or ±1e-3; up to six leaves, depth four.

| | ±1e-9 | ±1e-6 | ±1e-3 |
|---|---|---|---|
| rod less bar | `Parted`, no split | `Parted`, no split | `Parted`, no split |
| rod and bar joined | none certified of 6 leaves | the same | the same |

**It parts among the choices**, at step 3141, on `attempts/ladder-answers-2`
(ee15bf11b0), and at step 3167 at 0bcd6f0806, before six ladders of `topo` became
questions there. So those questions neither cause it nor cure
it. The joined pair ends on its leaf budget, and what it leaves open was not read.

**Not known**: which reading parts, and whether the box or the member goes the other
road. The run that prints the steps about it was lost with its container and not
repeated. `editor_core::resolve`'s `first_of` is where the two records are laid side by
side: a print there of the steps on either side of the first difference says both.

**Done** when the reading has its name here and the drive certifies.
