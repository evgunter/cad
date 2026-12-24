---
id: main-red-the-tours-two-hole-drive-certifies-215-leaves-for-its-211
kind: issue
title: Main red: the tour's two-hole drive certifies 215 leaves where its header says 211
status: open
opened: 2026-12-24
priority: P1
cost: E
---


`eps_regression::certified_cells_run_green_at_default_eps` (demos/tour) is red
on main at the default ε: `demos/tour/src/tolerance.rs`, near line 475, pins
the two-hole drive at 512 leaves as (211 certified, 301 refused), and it reads
(215, 297). Four more leaves certify.

It is main's: three unrelated PRs read the same numbers in their hosted demos
job on 2026-12-24, and the rest of the job's 103 tests pass:

- PR 10404 (LATHE), job 159393521400;
- PR 10369 (CANAL), job 159395688366;
- PR 10186 (SECTARMS), job 159402469583, twice, on two bases.

The PR that moved it is not known. PRs 10008 and 10173 change how a leaf is
refused, and both landed on 2026-12-23 or 2026-12-24 with their demos jobs
skipped; neither was replayed.

## Owed

The change that certifies the four leaves is found, and its right to certify
them is shown. Then the pin and the header's prose move to the new counts. If
the four are not certified rightly, the change is at fault and not the pin.
