---
id: main-red-the-shallow-arc-grid-census-reads-54-6-0-0-against-its-pin
kind: issue
title: Main red: sweep's shallow-arc grid census reads (54, 6, 0, 0) against its pin (51, 6, 3, 0) at eps 1e-9
status: closed
closed: 2026-12-10
opened: 2026-12-01
---

Found by `oneround/spline-control-rounding`'s slow-set pass (PR 7652),
red the same on that branch's head and on its merge base `812374b83a`
(default ε, the `ci` profile with its default filter ignored):

`sweep::all shallow_arc_extrude_grid_interval::the_shallow_arc_grid_census_is_mains_at_every_eps_row`
fails at `crates/sweep/tests/shallow_arc_extrude_grid_interval.rs:116`:
"the shallow-arc grid's census moved at eps=1e-9", left `(54, 6, 0, 0)`,
right (the pin) `(51, 6, 3, 0)`. Three cells the pin counts in its third
class now read in its first. Whether the pin or the reading is right is
this row's question; nothing on the branch touches the grid.

## Closed

Nightly 47756289266 (2026-12-07): `sweep::all shallow_arc_extrude_grid_interval::the_shallow_arc_grid_census_is_mains_at_every_eps_row` PASS at the default ε (job 146462502664), 1e-12 (job 146462502688) and 1e-6 (job 146462502802). At the default ε it passes because it is pinned red at `(54, 6, 0, 0)` (`crates/sweep/tests/shallow_arc_extrude_grid_interval.rs:93-123`, commits `e6c0d7257e`/`7aa744cfd1`, PR 8086). The re-pin and its cause are owned by the open row `the-shallow-arc-grid-certifies-three-extrudes-it-refused-at-the-default-eps` (`docs/doc-ledger/strut-leaves-the-tracker.md`). This row duplicates that one, as do its two closed siblings (`main-red-the-shallow-arc-grid-census-certifies-three-more-cells-at-eps-1e-9`, `main-red-the-shallow-arc-grid-census-and-a-predicate-literal-on-f6c5a0733d`).
