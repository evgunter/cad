---
id: snap-bands-column-reads-zero-since-the-snap-retired
kind: issue
title: At the next budget re-cut, drop the dead snap_bands column and add the lattice metric
status: open
opened: 2026-10-21
priority: P3
cost: M
---


## What

The malign-band column snap is retired
(`work/tesslane/the-lower-malign-arm-is-unwitnessed`). `mesh::budget::FaceMeasure::snap_bands`
is now always 0, and `tools/tess-meter`'s CSV and `tools/tess-lint`'s reader
keep the column so the baseline's shape does not move outside a re-cut.

## To do

At the next baseline re-cut (`tess-lint-gate-red-on-main-23-findings` is the
one pending), drop `snap_bands` from `FaceMeasure`, the tess-meter
`CSV_HEADER` and row, tess-lint's parser, admissibility table and report line,
and the baseline. `report_columns_pin` and tess-meter's derivation tests pin
the column list and move with it.

## Also from #5551's review

- tess-lint's report line still prints the snap-projected count, always 0
  (`tools/tess-lint/src/main.rs`, the constraint-activity block). It goes
  with the column.
- `Lane::Nurbs` still builds the whole-patch bound (`grid.patch()`) for
  every NURBS face, and since the snap retired its only reader is the
  budget meter's `muu`…`mv1` columns. Building it under the meter only, or
  reading those columns off the cell grid, saves a pass per face.

- 2026-12-23 — moved from BUDGET to INSTR by `git mv` when BUDGET merged into INSTR (`docs/doc-ledger/budget-merges-into-instr.md`), id and body unchanged.

## Merged from face-measure-carries-no-lattice-metric

The column to add at the same re-cut. What slivers in the trimmed lane is a
band's residual aspect: its realized `s_u/s_v` over the face's lattice metric
(`mesh::nurbs_cert::lattice_metric`). `FaceMeasure` records `realized_aspect` and not
the metric, so neither the CSV nor tess-lint can recompute a residual. The claim that
the tour's worst band residual is 0.41 to 1.88 (measured with a local mutant in
PR 5551) has no register and no guard.

Add `metric`, and the worst residual over bands on either side of 1, to
`FaceMeasure`, the tess-meter CSV and tess-lint's reader. A report line can then
say which faces sit furthest from 1.
