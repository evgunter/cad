---
id: a-drawn-steps-segment-has-no-name-its-author-gives
kind: issue
title: A path's step cannot be given a name as it is drawn, so an author who wants its wall or its rim counts the steps
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Found by DEMOS drawing the teapot (`demos/tour/src/teapot.rs`, `MOUTH` and `LID_RIMS`).

The pot's meridian is drawn step by step, and the shell then opens the
face that one of those steps swept. The author has just written that step,
and says which it was by counting: `MOUTH = 3`, and for the lid's three
rims `[1, 2, 4]`. A step put in before one of them moves every count after
it, and nothing says so where the counts are written.

The name built from the count is sound. What has no door is the first
half: a step cannot be labelled as it is drawn, nor handed back by the
path verb that drew it.

**Done when** the scene names those steps without counting them.
