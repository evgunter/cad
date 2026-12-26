---
id: a-canceled-search-row-reds-under-load
kind: issue
title: a_canceled_search_leaves_no_refusal_without_its_size fails about once in a hundred runs under load
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`a_canceled_search_leaves_no_refusal_without_its_size`
(`crates/editor-core/tests/a_blends_remedy_is_one_that_works.rs`) failed 1
run in 96 under load, in the review of PR 10548 (2026-12-24). It failed
with that PR's change and without it, so the change is not the cause.

The row cancels an evaluation from another thread after a wall-clock wait,
24 waits of 0 to 9.2 ms, and asserts what the blend holds whichever way
the cancel fell: the refusal with its size, or nothing. So a failure says
that some moment of the cancel leaves a state that the row calls
impossible, or that the row's reading of `Completed` races the cancel.
Which of the two has not been looked into, and the failing assertion was
not kept.

## Next

Take the wall clock out: cancel at a count of steps, over every count, so
that the moment that fails is named and repeats.
