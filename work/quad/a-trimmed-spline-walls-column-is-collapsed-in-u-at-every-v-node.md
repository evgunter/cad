---
id: a-trimmed-spline-walls-column-is-collapsed-in-u-at-every-v-node
kind: issue
title: The trimmed volume rule collapses every grid of a spline wall in u again at each v node of a column, so a volume after a cut is seconds
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: E
branch: lathe/spline-repeats
---

Found by LATHE's loft probe (`lathe/loft-probe`, 9d01ba2fcb).

## What

The trimmed lane's flux rule (`props/quad/trimmed.rs`) integrates each
piece of a trim curve over a column of `v` nodes at one `u`. Where the
inner rule is exact (`exact_piece`, and `column` and `column_uu` of
`PolyIntegrand` and of `QuotientIntegrand` with weights constant along
`v`), each node read each grid by `PatchGrid::channel`: `p_u + 1` rows
collapsed in `v`, then those in `u`. The `u` is the whole column's. The
composite inner rule already collapsed in `u` once and read the nodes off
that.

## Closed

The exact inner rules read their columns the same way
(`net::grid_column`). `a_columns_u_collapse_is_taken_once_for_its_nodes`
counts the lines collapsed.
