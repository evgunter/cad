---
id: the-far-end-filters-of-the-curve-reading-are-pinned-by-no-row
kind: issue
title: the curve reading's far-end filters (not a conic, not a run, a straight other edge, no far end on the run's re-clear) are pinned by no row: by parity a valid loop has a wall at the far end, which the run and the conic refuse first
status: open
opened: 2026-12-03
priority: P3
cost: C
---


## Finding

From EMBEDCORNER's lane `embedcorner/short-other-edge` (PR 8062) and its
two reviews (2026-12-03).

`graph_read` (`crates/topo/src/injective.rs`) admits the far end `F` of
a corner's other edge `O` into its first `clear` only where `O` is
straight, not a conic's next arc and not a run's (`far`), and the run
arm clears its grown `R` again with no far end. These filters state the
reading's premise: `F` is admitted only where `leaving` decides `O`
onto the face's side, so `F` is strictly there. Three mutants leave the
whole `injective::` suite green, alone and together:
- M6: the run's re-clear admits `F`.
- M7: the conic and run filters are dropped.
- M9: the straight-edge filter is dropped.

**What holds the cells they would admit:**
- **Parity.** Every vertex of a face's loops meets an even number of
  edge uses, and `O` gives `F` one. So another edge with an odd number of
  uses leaves `F`. It is not a seam, so `walls_beside` does not filter
  it, and it is in reach with `F`. That edge is a wall, unless it is `E`
  itself, whose ends the curve reading admits already.
- **On a run,** a wall beside refuses the reading (`graph_read`'s
  `!beside.is_empty()` after the run's `clear`).
- **On a conic,** `graph_beside` cannot put the wall strictly off the
  run at `F`, which lies on the run.
- **The run's premise itself** (the edge passes the columns' far end) is
  held twice, by `line_onward`'s `passes` and `curve_onward`'s
  pass-the-far-end check, and by the re-clear's `None`. Dropping either
  one leaves the other holding it. Review A's mutant dropping both turns
  `a_run_with_a_third_edge_in_reach_is_not_read` red.

A fixture that reaches a filter alone needs an odd number of uses at
`F`: one from `O` and two from a seam leaving `F`. Review A built one
(branch `embedcorner/review-short-other-edge-a`, `30b38b17e`). It is
no boundary a valid body has, so it is not kept as a row.

## What would close it

A row that reaches a filter through a boundary a body can have, or a
ruling that a loop's parity is a premise the readings may rest on.
If that ruling lands, the filters go, with the invariant stated in one
line at `far`.
