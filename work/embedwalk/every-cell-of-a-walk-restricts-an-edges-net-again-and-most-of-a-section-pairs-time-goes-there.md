---
id: every-cell-of-a-walk-restricts-an-edges-net-again-and-most-of-a-section-pairs-time-goes-there
kind: issue
title: Every cell of an embedding walk restricts a section edge's net again to read its image and rate, and that is where most of a sphere/torus pair's time goes
status: open
opened: 2026-12-22
priority: P2
cost: M
refs: [two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens]
---

## Finding

From `embed/section-run-through-junction` (2026-12-22, f64, ε 1e-9,
opt-level 1). The two solids that branch turns `Embedded`, ball ∪ donut
about `(1, 1, 0)` and donut ∪ ball, take about 660 s each for 5,470
splits: about 0.12 s a split. Their sphere/torus pairs take 0.2 to 0.3 s
a split.

I stopped the walk of one such pair (`3v1`, `4v5` of ball ∪ donut) 30
times with a debugger and read the stack. 22 of the 30 were inside
`span_restrict` / `restrict_window`: a spline net cut to a parameter
window. Its callers are the chart row's readings of one piece,
`ChartCurve::at` (`chart_box`, 12 of 30) and `ChartCurve::rate`
(`rate_box`, 10), and an arc's distance floor from a box
(`arc_distance_floor`, 8). Thirty samples of one pair show where most of
the time goes, not its exact share.

`runs` cuts each edge's span into the same 64 pieces in every cell
(`PIECES`, `crates/topo/src/injective.rs`), and `reaches_under_a_turn`
cuts them the same way. So for one edge the same 64 windows are cut and
boxed again in every cell that reaches it. Only the halvings past those
pieces depend on the cell.

**`reaches_under_a_turn` needs no cell at all.** It is a fact of the edge
and the chart, one yes or no over a whole walk, and `reading_in` asks it
afresh of both edges in every cell that reaches a corner of two shared
edges (128 boxes; `crates/topo/src/injective/one_run.rs`, `shared_run`).

## What is needed

Keep an edge's 64 piece boxes and rates with its lifted chart curve, once
per walk, and its reach under a turn beside them, and measure the pair before and after. The answer does not
change: the windows and the net are the same. Not measured: how much of
the time is the 64 fixed pieces and how much the halvings past them.
