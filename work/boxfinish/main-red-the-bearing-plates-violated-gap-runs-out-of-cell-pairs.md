---
id: main-red-the-bearing-plates-violated-gap-runs-out-of-cell-pairs
kind: issue
title: main red (tour): the bearing plate's tight gap is refused for cell pairs, where its row wants it violated
status: dispatched
opened: 2026-12-27
priority: P2
cost: E
---

Found by PR 11808's run of `demos/tour`, and run again on plain
`origin/main` at `57ef147243`, where it fails the same way:
`bearingplate::tests::a_plate_off_centre_and_a_tight_gap_are_caught`
(`demos/tour/tests/bearingplate.rs:51`) wants the spigot's claim of one
and a half times its own gap answered `Violated`, and gets

```
Refused(Budget { stop: Pairs { max_cell_pairs: 512 }, a: FaceKey(12v1), b: FaceKey(16v3) })
```

The scene did not change. The row passed on PR 11808's branch at
`b8ab42bb73`, which holds main at `13a85d357f`, and failed at
`8771d6ef4a`, which holds main at `53876bd0df`.

**The first merge that fails is PR 9588** (`3b289eb4f8`, ONEROUND: a proof
claims only what is true of every value an enclosure holds), by a
bisection of main's own merges in that range (2026-12-28, this row alone,
dev build, ε 1e-9). The merge before it, `fff221fe30` (PR 11577), passes,
and so do `54ac6a5f55` (PR 11872), `a02d716516` (PR 11908) and
`6238f98ec0`. PR 9588 re-wrote the corner readings of
`crates/topo/src/clearance.rs` and `crates/topo/src/injective.rs`. Which of
its readings now leaves a pair of cells open has not been traced.

`work/clear/a-claim-a-little-past-the-gap-between-two-bodies-as-drawn-refuses-by-budget.md`
is about the same stop at claims a little past a gap. This row's claim is
half as much again, and it was decided until now.
