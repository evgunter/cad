---
id: a-stolen-jobs-bracket-adds-its-decision-count-to-the-worker-frame-it-runs-under
kind: issue
title: A rayon job stolen by a worker blocked in a join inside a frame adds its bracket's decision count to that worker's frame, so a frame's count depends on the schedule
status: open
opened: 2026-12-17
priority: P3
cost: M
---


## Finding

Every frame counts the decisions taken under it (`crates/geom-core/src/k_stats.rs`, `Frame::decisions`). A closing bracket adds its count to the frame below it on the same thread (`Bracket::finish` and its `Drop`).
- A rayon worker blocked in a join inside a frame of its own may steal another job. The job runs on that worker's stack, so a bracket it opens and closes there adds its count to the worker's frame.
- Which worker steals which job depends on the schedule, so a frame's count can vary from run to run with nothing else changing.
- `detached` and `map_detached` are not affected: a detached run carries its count in `Detached` and adds it where it is spliced or dropped. Only a job that opens a plain `Bracket` while being stolen is.

Nothing reads the count on a worker's frame today. The clearance walk's work bound (`topo`'s `Budgets::max_decisions`) reads its own question's frame, on the thread that runs the walk. Found in PR 9539's review (Opus A, A2).

## What closes it

Either a frame's count is made independent of the schedule (a stolen job's brackets count onto a frame of the job's own, carried back as a detached run is), or the work bound is shown never to read a frame a stolen job can reach, pinned.
