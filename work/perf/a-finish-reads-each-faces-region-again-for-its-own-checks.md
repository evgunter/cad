---
id: a-finish-reads-each-faces-region-again-for-its-own-checks
kind: issue
title: a finish reads each face's region again for its own checks
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: perf/a-finish-reads-each-faces-region-once
pr: 11331
---

A finish reads the cover of every face for the boxes that its body will
hold (`Finishing`, `crates/topo/src/face_boxes.rs`), and its own checks
read it again. On a plate, whose holes are cylinders of two walls each,
that is once for check 12's scan and once for the merge that check 12 runs
on a copy (`unmerged_pairs`, `crates/topo/src/merge_faces.rs`). The session
box beside them reads a looser cover of every face, off its carrier and
boundary (`in_session_box`, `crates/topo/src/session_box.rs`).

Counted, a finish of a plate of 99 holes reads 408 covers over its 204
faces, past those that its boxes are made of.

Part of `[operations.local]` in `docs/DESIGN.md`.

## The fix

The boxes are made first, and the session box, check 12's scan and its
trial merge take each cover's extent off them, with what reading the cover
decided on their own log. No box outlives its body.

Instructions, in millions, `--release`, one thread, on main fb0b155c24e and
on it with the change:

| | before | after | saved |
|---|---:|---:|---:|
| one more hole, 24 there | 365.5 | 351.7 | 13.8 (3.8%) |
| one more hole, 99 there | 1,391.8 | 1,339.6 | 52.1 (3.7%) |
| one more hole, 199 there | 2,794.7 | 2,690.5 | 104.2 (3.7%) |
| one more hole, 9 there, `Interval` | 1,209.7 | 1,134.7 | 75.0 (6.2%) |
| one more dimple, 24 there | 594.2 | 543.6 | 50.6 (8.5%) |
| the finish alone of a plate of 99 holes, which nothing cuts | 871.4 | 832.4 | 39.0 (4.5%) |
| the same of 9 holes, `Interval` | 495.2 | 427.2 | 68.0 (13.7%) |

Keeping what each cover decided costs 0.3M of the 23.3M that the boxes
cost at 99 holes, and 0.1M of 41.4M at `Interval`.

## What is left

- **The merge in a boolean's output stage reads every cover once more**
  (`finish_output`, `crates/topo/src/boolean/ops.rs`), on the body before
  its finish: the cut at 99 holes still reads 248, most of them there. It glues
  faces, so what it reads is not what the finish reads unless nothing
  merged.
- **A face's world box is read twice from its cover**, by `Cover::box_in`
  and within `Cover::extent`. The two are not one reading by construction:
  a meet's corner is `0 - min(a, b)` in the first and `max(0 - a, 0 - b)` in
  the second, which a dual's tie can part. About 4M at 99 holes.
- The making itself, 23M at 99 holes: a carry from the operand saves half
  (`a-result-boxes-its-operands-unchanged-faces-again`).
