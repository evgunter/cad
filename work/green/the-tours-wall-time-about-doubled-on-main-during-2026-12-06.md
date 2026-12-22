---
id: the-tours-wall-time-about-doubled-on-main-during-2026-12-06
kind: issue
title: The tour's wall time about doubled on main during 2026-12-06: render, tess-budget and PR CI's demos job all pay it
status: open
opened: 2026-12-07
priority: P2
cost: M
---


## Found (TESSLANE orchestrator, 2026-12-07, while closing units on `crates/mesh`)

The tour's wall time about doubled on main during 2026-12-06, and
every lane that runs it now pays for that: the render lane's tour
step, the tess-budget sheet, and PR CI's `demos (tour + wild)` job.
The friction bars in `memories/orchestration-model.md` are 15 min for
CI and for any local development step.

Measured, each on one tree, not bisected:

- **The tess-budget tour run.** 9m10s and 9m21s on TESSLANE's unit 6
  base `5aa54eaf2d` (main at `33f05eada4`); 18m55s on main at
  `1ef08dbb58`. The same lane, the same box, the same command.
- **The render lane.** The tour step took 1561 s on 2026-12-05 and
  3018 s on the splice branch's run of 2026-12-06T15:51Z; the GUI-4
  step went from 968 s to 2304 s between the same two runs. Later runs
  on other branches read 3138 s and 2416 s.
- **PR CI.** `demos (tour + wild)` took 1466 s on run 47746366704 and
  was that run's long pole (26 min whole).

**A candidate, unverified.** Main's first-parent merges between
2026-12-06T10:46Z and 16:30Z include PR 8540
(`splice/teapot-joined-pot`, 13:17Z), which took the budget sheet from
1,585 rows to 1,593. Nothing here shows that those eight rows are the
cost; the window holds other merges too.

## Wanted

Bisect the window on the tess-budget tour run (one command, about ten
minutes a step at the old cost), name the merge, and then decide
whether the cost is a scene that belongs in the slow set, a kernel
door that got slower, or a price the tour should pay. Until then a
`[render]` push costs about 50 min of tour and 40 min of GUI-4 before
its frames exist.
