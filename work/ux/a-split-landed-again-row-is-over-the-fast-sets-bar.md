---
id: a-split-landed-again-row-is-over-the-fast-sets-bar
kind: issue
title: two_halves_of_one_split_land_again_gathering_nothing_again takes 1.3 s alone against the fast set's 1.0 s
status: open
opened: 2026-12-24
---


## Finding

`a_rerun_asks_again_only_what_changed::two_halves_of_one_split_land_again_gathering_nothing_again`
(`crates/editor-core/tests/a_rerun_asks_again_only_what_changed.rs:176`) came
to main with PR 10305. It passes, and costs 1.342, 1.301 and 1.302 s alone on
a runner at the median speed, against the fast set's bar of 1.0 s. So
`closure tests (outside the gate)` ends red on a branch that has it: seen on
PR 10426 (`458aa2912c`, 2026-12-24 06:50Z), which changes one test in
`crates/sweep/tests/` and nothing that editor-core builds. Its cost on bare
main was not measured apart from that.

The job is outside the merge gate, so it blocks nothing by itself.

## Fix

Make the row cheaper, or list it in the slow set.
