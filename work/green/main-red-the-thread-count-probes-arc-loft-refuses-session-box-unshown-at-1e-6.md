---
id: main-red-the-thread-count-probes-arc-loft-refuses-session-box-unshown-at-1e-6
kind: issue
title: Main red at 1e-6: thread_count_probe_populations' arc loft refuses SessionBoxUnshown
status: open
opened: 2026-12-18
priority: P2
cost: E
---


Found by ONEROUND's `line-foot` lane (PR 9015's fix pass), running
`sweep`'s `ci` set at `CAD_TOLERANCE_EPS=1e-6`, and reproduced on
`origin/main` `71ff35a37c` in a clean worktree of its own.

## What

`sweep` `thread_count_probe_populations::the_mass_props_sample_population_is_identical_at_one_and_four_threads`
(`crates/sweep/tests/thread_count_probe_populations.rs:58`) panics at
ε 1e-6:

```
the probe arc loft lofts: NotFinished { findings: NotFinished { findings: [SessionBoxUnshown { walls: PastWalls([PastWall { wall: BoxWall { axis: X, positive: true }, margin: MarginDiag(Value(-272.7922061357858, None, ZeroWord(0))) }]) }] } }
```

`work/onehome/main-red-four-sweep-slow-rows-refuse-outside-session-box.md`
(closed) lists `thread_count_probe_populations` among the rows it
re-posed; the finding here is `SessionBoxUnshown`, not that row's
`OutsideSessionBox`, so it is a later change. Not bisected.
