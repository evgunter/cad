---
id: main-red-the-shallow-arc-grid-census-reads-54-6-0-0-against-its-pin
kind: issue
title: Main red: sweep's shallow-arc grid census reads (54, 6, 0, 0) against its pin (51, 6, 3, 0) at eps 1e-9
status: open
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
