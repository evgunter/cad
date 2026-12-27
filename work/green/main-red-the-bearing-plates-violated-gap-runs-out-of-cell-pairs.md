---
id: main-red-the-bearing-plates-violated-gap-runs-out-of-cell-pairs
kind: issue
title: main red (tour): the bearing plate's tight gap is refused for cell pairs, where its row wants it violated
status: open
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
`8771d6ef4a`, which holds main at `53876bd0df`. That range has not been
bisected. PR 11902 (a face pair is apart by any one test) is in it and
changed how a pair of cells is parted, so it is a place to start, and
nothing more has been shown of it.

`work/clear/a-claim-a-little-past-the-gap-between-two-bodies-as-drawn-refuses-by-budget.md`
is about the same stop at claims a little past a gap. This row's claim is
half as much again, and it was decided until now.
