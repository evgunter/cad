---
id: a-frame-of-a-few-hundred-nodes-takes-a-tenth-of-a-second
kind: issue
title: A still frame of 400 more nodes takes 65 ms where 100 more take 3, and crowded callouts add 9
status: closed
opened: 2026-12-23
priority: P2
branch: ux/frame-cost
pr: 10171
closed: 2026-12-23
---

## Finding

Measured for PR 10094 (2026-12-23), release build, headless
(`app::drive::Driver::step`, 1280 × 800, nothing selected, nothing
moving), on two blocks with `n` distances and a requirement on each, so
`2n` nodes more. Median of 30 frames, the middle of three runs:

| `n` | main at 42c3fb87c | PR 10094 |
|---|---|---|
| 0 | 0.3 ms | 0.3 ms |
| 50 holding | 2.8 ms | 3.3 ms |
| 50 broken | 3.1 ms | 11.6 ms |
| 200 holding | 69 ms | 71 ms |
| 200 broken | 65 ms | 96 ms |

**Four times the nodes costs over twenty times the frame**, on main as
on the branch, so a document of a few hundred nodes is drawn at under
15 frames a second with nothing changing. Where that goes was not
traced.

**Of the 8 ms that 50 broken requirements add**, about half is
`place_each` (`crates/viewer/src/pane/viewport.rs`), by 14 stacks
sampled in a debugger: all fifty stand at one of two points, and each
callout tried searches beside every rect and leader placed. How many are
tried is bounded by `CALLOUT_SHARE`, so that part does not grow with
`n`. Crowded failures cost the same. Some of the rest is
`world::copy_source`, asked again for each entity by `marks::site`.

## Closed (2026-12-23)

PR 10171. What a document derives from its nodes and variables is kept with it until one of them is written. The times are in the PR.
