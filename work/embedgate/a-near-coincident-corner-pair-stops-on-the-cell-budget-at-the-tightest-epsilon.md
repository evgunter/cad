---
id: a-near-coincident-corner-pair-stops-on-the-cell-budget-at-the-tightest-epsilon
kind: issue
title: contact9's near-coincident corner pair stops on the cell budget at ε = 1e-12
status: open
opened: 2026-12-17
priority: P1
---

At `CAD_TOLERANCE_EPS=1e-12`, the kernel job's tightest ε row,
`contact9_side_codes::a_near_coincident_pair_at_a_corner_refuses_typed`
(`crates/topo/tests/contact9_side_codes.rs:757`) is red. The 1 mm pose
still refuses typed; it is the control, the same pose under 1 m edges
(`contact9_side_codes.rs:800`), whose union fails at
`contact9_side_codes.rs:803`:

> control ∪: an answer, got the Boolean's result is not a finished
> body, so no body is returned: whether the boundary meets itself is
> undecided: the question examined 65536 cell pairs, its budget.

The at-rest gate spends its whole pair budget
(`crates/topo/src/clearance.rs:272`) on the union's result and cannot
decide whether the boundary meets itself. At the default ε and at
1e-6 the test passes.

## Where it is red

The one test was run (`--profile ci`, `-p topo -p test-utils -p
gate-features`, ε = 1e-12) on each commit:

| commit | what it is | result |
|---|---|---|
| `2bc8597ba0` | main | passes |
| `9cc11090d2` | the gate at PR 9405's merge, before 9444 | budget stop |
| `0b84b8c29a` | PR 9444's head | budget stop |
| `f488a0cb21` | the gate before PR 9551 | budget stop |
| 9551 merged into `f488a0cb21` | | budget stop |

So the stop is the gate's, present since at least `9cc11090d2`, and
is not in main at `2bc8597ba0`. It has not been bisected further on
the gate.

## What closes it

Find which gate change sends the control's union over the budget at
1e-12, and either make the gate decide it within the budget or show
that the budget is the right refusal there and say so in the test.
The budget itself is not to be raised to hide it.
