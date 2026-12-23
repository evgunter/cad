---
id: every-cell-of-a-walk-restricts-an-edges-net-again-and-most-of-a-section-pairs-time-goes-there
kind: issue
title: Every cell of an embedding walk restricts a section edge's net again to read its image and rate, and that is where most of a sphere/torus pair's time goes
status: closed
closed: 2026-12-23
pr: 9880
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

## Resolution (EMBEDGATE, 2026-12-23, PR 9880)

An edge's chart curve holds the box, middle and rate of each of its 64
pieces (`geom_brep::HeldRow`), and the edge its cover over a window, for
as long as the question's lift of the face lives. Measured at ε 10⁻⁹, opt-level 1, the two sides
running at once:

| | read afresh | held | walk |
|---|---|---|---|
| ball ∪ donut about `(1, 1, 0)`, the one solid | 636.6 s | 51.1 s | `Embedded`, 5,538 splits, the same receipt |
| `a_sphere_and_a_torus_sharing_two_halves_of_their_section_are_embedded`, the whole test | 293 s | 66 s | passes both ways |

So the repeats were at least 585 s of the 637.

**`reaches_under_a_turn` reads the held pieces and its answer is not kept
beside them.** It cuts the span as `runs` does, so a second cell's ask
restricts nothing
(`a_second_ask_of_a_reach_under_a_turn_restricts_nothing`); what is left is the
hull of 64 boxes already read. Donut ∪ ball was not timed.
