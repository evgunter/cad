---
id: main-red-a-metric-bound-past-a-refusal-meets-no-refusal-since-bounds-read-one-sided
kind: issue
title: main red (slow set): the row for a metric bound read past a refusal meets no refusal, since a bound is read one-sided
status: open
opened: 2026-12-24
priority: P2
---


## Finding

Found by the torus-line lane (2026-12-24) running the slow rows for PR 10207.
`self_intersection_proves_injectivity::a_metric_bound_reads_a_violation_past_a_refusal`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) is red at
ε 1e-9 with main at `5c6ea8357f` merged:

> a refusal is met, and the walk ends after the violation: `CellReceipt {
> candidates: 28, discharged: 428, violated: 1, within: 0, refused: 0,
> splits: 1130, outside: 122, abandoned: 729, .. }`

It is red with the same receipt on two branches that share only main (PR
10207's, and `embedgate/a-rows-box-at-its-ends`), so it is main's. It passed
on 2026-12-23, on a branch with an older main.

**Read off the code, not bisected.** The row grafts two bricks exactly `0.2`
apart and asks `≥ 0.2`, so that their facing cells lie inside the band about
the bound and refuse. PR 10161 (merged as `f53fdb898f`) reads a bound
one-sided: a length at its bound now holds. So the bricks no longer refuse,
and the verdict is the violation with `refused: 0`.

## What a fix needs

A refusal the one-sided reading leaves: the bricks set in the band past the
bound (PR 10161 re-seated the `m10_5_clearance_interval` rows so, at 3 ε past
it). The row is in the slow set.
