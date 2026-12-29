---
id: a-long-rows-tube-ladder-is-climbed-whole-before-it-is-cut
kind: issue
title: A long row along a wall's side climbs its whole tube ladder before it is read in parts
status: open
opened: 2026-12-27
priority: P2
cost: E
---

On one lofted wall for a half turn (PR 10996), a ball that runs through the
foot rim and meets the wall a second time (loft of circles of radius 1 at z 0
and 1.2 at z 1, two half turns from 0.2 rad, `v`-degree 1; ball about z 0.32,
radius `hypot(1, 0.32)`). Of the join's 101 thousand million instructions, 49
are the certificate of the row along the foot rim
(`ImplicitSection::row_branch`, `crates/geom-brep/src/ssi/implicit_chart.rs`).
Whole it climbs every rung of its tube ladder and refuses, and then its line is
cut in 32 (`KnownRow::cut`) and it certifies. The join reads that row three
times: five certificates in all.

## Two ways to take it off

- Read a row that is known to turn far in parts from the start.
- Read a wall's row once for the pair, where the two sections of the pair and
  the whole reading each read it now.
