---
id: the-windows-maps-queue-behind-an-evaluations
kind: issue
title: The window's mesh and pick maps queue behind an evaluation's in one thread pool
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-25
pr: 10917
---

The evaluation worker (`crates/viewer/src/evalseam.rs`) runs an
operation on a thread that is in no thread pool of its own, so the
parallel maps inside the operation run in the process's one shared
pool. The index worker's tessellation maps over a body's faces in the
same pool (`crates/mesh/src/tessellate.rs:502`). A worker that is busy with a
piece of a slow operation takes a face only when that piece is done, so
a small body's mesh can wait behind it.

Measured on the evaluator alone (release, 4 cores): a cheap node's maps
sharing the pool with a slow operation's met one hole of 150 to 220 ms
in each run, and none over 20 ms with a pool of its own. **Not
measured in the viewer.** It is so today, with the evaluation on one
thread, and does not get worse when nodes run at once, since every
further node has a pool of its own (`crates/editor-core/README.md`,
"The schedule").

A cure to try: the evaluation worker enters a pool of its own for its
whole life, so that the shared one is the window's.

## Closed (2026-12-25)

Every seat of the evaluator works in threads of its own (`Seats::lent`, `crates/editor-core/src/eval/crew.rs`), so the window's maps have the shared pool to themselves.
