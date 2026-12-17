---
id: the-shallow-arc-grid-certifies-three-extrudes-it-refused-at-the-default-eps
kind: issue
title: sweep's shallow-arc grid census reads (54, 6, 0, 0) at the default eps against its pin of (51, 6, 3, 0): three extrudes it counted as refused now certify, and no merge is named
status: open
opened: 2026-12-03
priority: P2
cost: E
---


Filed by GREEN (lane `green-p1-batch-a`) from
`work/green/main-red-the-shallow-arc-grid-census-and-a-predicate-literal-on-f6c5a0733d`.

## Measured

`crates/sweep/tests/shallow_arc_extrude_grid_interval.rs`
`the_shallow_arc_grid_census_is_mains_at_every_eps_row` (slow set), GREEN's
probe run 47051226843 on main `d3109c20d6`:

```
assertion `left == right` failed: the shallow-arc grid's census moved at eps=1e-9
  left: (54, 6, 0, 0)
 right: (51, 6, 3, 0)
```

The tuple is (certifies, profile refuses, extrude refuses, geometry
refuses). The three extrude refusals now certify through
`validate_geometric`. The row passes at 1e-6 (nightly run 46817639255). It
was first sighted on main `f6c5a0733d` (2026-12-01).

## Cause

Not bisected. It is filed on STRUT as an owner of `crates/sweep/src/extrude.rs`.
The extrude's first-parent merges in the window are PR 7686
(`boxfinish/signed-radius`), 7866 (`strut/extrude-strut-rule-one-home`),
7124 (`embed/records`) and 7625 (`onehome/mints-sweep`). If another
program's merge did it, move the row there.

## Held by

`test_utils::pinned_red::row` at ε = 1e-9, pinned to the left-hand census
above.

## Done when

The merge is named and the three certifies are read as right. Then the
1e-9 row is re-pinned with the reason and the pin comes out. If they are
wrong, the extrude is fixed.

P2: the census moved toward building more, and each new build passes
geometric validation.

## At 1e-12 (GREEN's probe run 47094980035)

`(28, 21, 11, 0)` against `(24, 21, 15, 0)`: four more extrudes certify. It
is pinned there too. 1e-6 passes (probe run 47089951975).

## A suspect

GREEN's duplicate row
(`main-red-the-shallow-arc-grid-census-certifies-three-more-cells-at-eps-1e-9`,
from GERM U4c) names a candidate: ONEHOME's `56efb8234e`, "corner charts
lever their pole at the ball's radius", in PR 7625. The test file's header
puts the three default-ε extrude refusals at the `l = 50, b = 1e-4` cells,
on the pcurve envelope's chart-frame term. If that is the cause, the row is
ONEHOME's.
