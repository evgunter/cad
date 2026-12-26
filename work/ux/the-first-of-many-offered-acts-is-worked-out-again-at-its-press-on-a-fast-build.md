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
passed it minutes later in the same job, over every viewer test. PR 11044 added
the row, and no other failure of it was looked for beyond that job.

One run of two is a race and not a wrong answer at that level. Likely, and not
checked: the driver's `settle` returns before the window's trials have all been
kept, and a faster kernel changes which of the two ends first. Whether a person's
press can lose the same race is the part that matters: it costs them the work
that the trial was to save.
