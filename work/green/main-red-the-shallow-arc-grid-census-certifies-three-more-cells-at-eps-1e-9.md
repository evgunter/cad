---
id: main-red-the-shallow-arc-grid-census-certifies-three-more-cells-at-eps-1e-9
kind: issue
title: main red: the shallow-arc grid's census certifies three more cells at eps 1e-9
status: closed
opened: 2026-12-01
priority: P2
cost: E
closed: 2026-12-03
pr: 8086
---


Found by GERM U4c (PR 7818) running sweep's slow set. Reproduced on `origin/main` at `07c226b21d`, where the counts are the same.

`sweep::all shallow_arc_extrude_grid_interval::the_shallow_arc_grid_census_is_mains_at_every_eps_row` fails at the default eps, 1e-9 (`crates/sweep/tests/shallow_arc_extrude_grid_interval.rs:116`):

> the shallow-arc grid's census moved at eps=1e-9
> left: (54, 6, 0, 0)
> right: (51, 6, 3, 0)

Three cells the extrude refused now certify, and nothing else moved. The file's header (`shallow_arc_extrude_grid_interval.rs:21`) says the extrude refusals at 1e-9 are the three `l = 50, b = 1e-4` cells: the pcurve envelope's chart-frame term (`EnvelopeTerm::Frame`) on a wall of radius `6.25e4` m. So those three cells probably certify now, though that is not checked here. The rows at 1e-6 and 1e-12 were not run.

This is a slow-set row, so the PR gate does not run it.

**Fix:** find the PR that moved it (a candidate is a frame-minting change such as `56efb8234e`, corner charts levering their pole). If the cells' new certification is right, re-pin 1e-9 to `(54, 6, 0, 0)`, update the header, and check the 1e-12 row. Per `memories/output-stability-as-justification.md`, a re-pin needs that check first.

Reproduce: `cargo nextest run -p sweep --ignore-default-filter -E 'test(=shallow_arc_extrude_grid_interval::the_shallow_arc_grid_census_is_mains_at_every_eps_row)'`.

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

A duplicate of GREEN's
`main-red-the-shallow-arc-grid-census-and-a-predicate-literal-on-f6c5a0733d`.
The census is pinned red at 1e-9 (`(54, 6, 0, 0)`) and at 1e-12 (`(28, 21,
11, 0)`). The re-pin with its cause is filed as
`the-shallow-arc-grid-certifies-three-extrudes-it-refused-at-the-default-eps` (`docs/doc-ledger/strut-leaves-the-tracker.md`),
which now names this row's suspect, `56efb8234e`.
