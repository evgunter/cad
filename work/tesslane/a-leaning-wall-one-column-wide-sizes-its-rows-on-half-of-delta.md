---
id: a-leaning-wall-one-column-wide-sizes-its-rows-on-half-of-delta
kind: issue
title: A thread's flank one column wide still sizes its rows on half of delta, where a spline wall with no node inside spends all of it
status: open
opened: 2027-01-02
priority: P2
cost: E
---

Found by `tesslane/spline-wall-rows`, putting its rule beside the chart that a
screw's straight wall is laid on. Read off the code, **not measured**.

## The finding

Two rules in `crates/mesh/src/nurbs_cert.rs` say that no cell is wider than its
wall, and they spend different budgets:

- `NurbsFaceBound::leaning_steps`, on a chart that a wall is straight along
  (`Lean::Along`), stops the step across at the wall's width and solves the
  step along on `LATTICE_SHARE` of delta.
- `NurbsFaceBound::steps_within` at `Shape::Column`, on a surface's own chart,
  solves the step along on all of delta, with a triangle charged for half the
  width. The share is kept back for a triangle on a point off the lattice's
  rows, between nodes, and a wall one column wide has no node.

`NurbsCellGrid::shape` answers `Shape::Leaning` for every wall of the first
kind, so a thread's flank does not get the second. Where the twist is most of
the bound, the step along could be up to four times as long, before the
aspect bound (`true_aspect`), which may take much of that.

## What would settle it

Let `leaning_steps` spend as `Shape::Column` does where the wall is one column,
and count the threads of `a_threads_mesh_runs_along_its_flank.rs` before and
after. Its rows on angles and on neighbours hold the shape. A leaning
chart is no rectangle, and its ends cut across its rows, so
whether a triangle there stays within two steps along is the thing to check
first.
