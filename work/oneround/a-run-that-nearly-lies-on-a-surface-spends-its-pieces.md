---
id: a-run-that-nearly-lies-on-a-surface-spends-its-pieces
kind: issue
title: A run within the band of a surface that nearly holds its carrier spends its 256 pieces unread, so a right answer there refuses
status: open
opened: 2026-12-26
priority: P3
cost: M
---

## The finding

`carrier_distance::walk_pieces` proves a run within the band of a surface by
cutting it into at most 256 pieces (`RUN_BUDGET`, 64 when the counts below
were made). A piece's bound takes the
surface's bend and the carrier's as a sum (`run_piece_bound`), though they
cancel where the carrier nearly lies on the surface. So a long run there is
cut until the budget is spent and reads neither way, and a root whose place
turns on it is refused (`EndRunRead::Budget`), or its end is
(`CrossRead::EndOwed`).

**Measured on cones** (`oneround/conic-root-slacks`), on conics, circles
included. Before that unit a run on a cone was not read, and these were
answered by the chord:

- of about 210,000 arcs aimed at the crossings of circles and ellipses, at
  least six right answers are refused so, all of ellipses that nearly are
  plane sections of the cone, five of them at ε 1e-9 and the rest at 1e-6;
- of about 105,000 aimed at a touch, 10 right answers of circles that touch a
  cone within ε, on an arc with both ends inside the run beside the touch.
  They spend the 64 pieces and are refused over the whole span
  (`PoseRung::Kappa` on `EndRunRead::Budget`);
- of about 105,000 of circles through the apex, 12 right answers, on
  `CrossRead::EndOwed`: the end is on the cone, and the run to the apex is
  not proved.

The last two are the counts of PR 11711's second review. No row repeats any
of these draws. **By reading**, walls and spheres have the same limit, and had
it before.

## What would close it

Bound a piece by the distance's own second derivative along the carrier, in
which the two bends cancel, or by the residual's harmonics, which a conic has
in closed form on each quadric. More pieces only move the limit.

## Not this row's

A ring and a cone united over a box of ±1e-3 went from 0.19 s to 16 s at PR
11711's merge. These pieces are not the cause: it is
[a window cut to the floor](a-window-over-a-wide-box-is-cut-to-the-floor.md).
