---
id: the-runs-of-quick-edits-take-threads-by-the-slow-nodes-and-not-by-the-machine
kind: issue
title: Quick edits over several slow operations take threads by their number, and not by the machine
status: open
opened: 2026-12-25
priority: P3
---

Found and measured by the review of PR 10917 (2026-12-25).

At most two versions of one node are worked out at once
(`crates/editor-core/src/eval/kept.rs`, `AT_ONCE`), and nothing says how many
nodes are. Each run hires pools of `n`, `n/2`, `n/4` threads and so on
(`crates/editor-core/src/eval/crew.rs`, `width`), and a run that is given up
keeps one for each operation it is in. So the threads go by the number of slow
nodes, and the run that the person waits for shares the cores with them.

| Scene (4 cores, debug build) | Seen |
|---|---|
| 8 cuts, 10 edits 150 ms apart | 57 threads at the most, 17 when idle; the last run took 3.07 s, and 2.39 s alone |
| 3 cuts of 25 holes at 3 threads, given up for an edit | the edit's run took 20.0 s, and 6.2 s with nothing beside it (noisy: a build was running) |
| 3 cuts of 25 holes at 3 threads, 10 edits 150 ms apart | 34 threads at the most, 16 of them idle |

**Repair shape.** A limit across the nodes of a document's runs: a run that is
given up works in as many threads as leave the newest its own, or an operation
of an older version yields between its parallel parts.
