---
id: a-pattern-commit-row-flakes-when-the-run-lands-before-the-cancel
kind: issue
title: a viewer slow-set row fails under load: the_patterns_commit_waits_for_the_run_and_says_so
status: open
opened: 2026-12-24
priority: P2
---


`app::properties_pane_tests::seated_homed::the_patterns_commit_waits_for_the_run_and_says_so`
(`crates/viewer/src/app.rs`) failed once at "the row waits, and says so", in a
run of 163 slow-set tests on a 4-core machine. The same binary then passed it
6 times of 6, run alone.

The test edits the document and calls `SessionOp::CancelEvaluation`, and then
expects no landed run. Nothing holds the evaluation back between the two. If
it lands first there is nothing to cancel, the commit is live, and the
assertion fails. That is read off the test and was not reproduced on purpose.
