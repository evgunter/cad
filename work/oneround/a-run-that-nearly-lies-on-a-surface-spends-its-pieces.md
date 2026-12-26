---
id: a-run-that-nearly-lies-on-a-surface-spends-its-pieces
kind: issue
title: A run within the band of a surface that nearly holds its carrier spends its 64 pieces unread, so a right answer there refuses
status: open
opened: 2026-12-26
priority: P3
cost: M
---

## The finding

`carrier_distance::walk_pieces` proves a run within the band of a surface by
cutting it into at most 64 pieces (`RUN_BUDGET`). A piece's bound takes the
surface's bend and the carrier's as a sum (`run_piece_bound`), though they
cancel where the carrier nearly lies on the surface. So a long run there is
cut until the budget is spent and reads neither way, and a root whose place
turns on it is refused (`EndRunRead::Budget`), or its end is
(`CrossRead::EndOwed`).

**Measured on cones** (`oneround/conic-root-slacks`): of about 210,000 arcs
aimed at the crossings of circles and ellipses, six to eight right answers are
refused so, all of ellipses that nearly are plane sections of the cone, at ε
1e-9 (five) and 1e-6 (one or more). Before that unit a run on a cone was not
read, and these were answered by the chord. **By reading**, walls and spheres
have the same limit, and had it before.

## What would close it

Bound a piece by the distance's own second derivative along the carrier, in
which the two bends cancel, or by the residual's harmonics, which a conic has
in closed form on each quadric. More pieces only move the limit.
