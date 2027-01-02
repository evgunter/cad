---
id: the-first-of-many-offered-acts-is-worked-out-again-at-its-press-on-a-fast-build
kind: issue
title: The first of many offered acts was worked out again at its press, once in two runs of optimized libraries
status: open
opened: 2026-12-26
priority: P2
cost: E
---


Found by VIGIL's daily check of 2026-12-26, while timing the nightly's viewer
job with its libraries at opt 1 and its test crates at opt 0
(`vigil/viewer-opt-trial`, run 51990099372, job 160746129788, main at
4eb4c897894).

`review_11044::driven::the_first_of_many_offered_acts_is_pressed_for_nothing`
(`crates/viewer/tests/review_11044.rs`) failed there after 0.33 s: "worked out
again at the press", `recomputed` 2 where the row wants 0. The same binary
passed it minutes later in the same job, over every viewer test. On one box the
same build failed it once in sixty runs. PR 11044 added
the row, and no other failure of it was looked for beyond that job.

## Where it likely is

Read by the reviewer of PR 11699, not reproduced in the viewer. The press comes
after the trial's answer, since an act with no answer is greyed. Then:

- The press starts a run on the `viewer-eval` thread, and the app shows a run
  part way.
- When a frame polls after that run's first step and before its last,
  `land_part_way` calls `stand` (`crates/viewer/src/session.rs`), which sees a
  new generation and calls `let_go_of_trials`.
- `Store::trim` (`crates/editor-core/src/eval/kept.rs`) then drops every result
  that only a trial holds and the run has not asked for yet, and the run works
  it out again. With `kept.rs` alone and three nodes, letting go after the run's
  first node gives `recomputed` 2, and holding on gives 0.

Nothing in that needs the driver, so a person's press can lose the same race,
and over a slow Boolean it costs the whole Boolean again. The rows on the inline
seam never land a run part way, so they cannot see it. Holding the earlier
state's trials until the new run is whole would close it.

## Seen on an ordinary build

2026-12-27, in the viewer job of a full `ci.yml` run on PR 11851's head
c0a71497d2c (run 52133481983, job 161205858090): the same words, `recomputed` 2
where the row wants 0, after 3.08 s. That PR touches no viewer code, and the
job's other 2,846 tests passed. So it is not a matter of optimized libraries
alone.
