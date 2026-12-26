---
id: the-patterns-commit-row-races-its-own-run
kind: issue
title: the_patterns_commit_waits_for_the_run_and_says_so fails where the run lands before the test cancels it
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by LATHE's document-slides lane (PR 10389), 2026-12-24.

`crates/viewer/src/app.rs`, `app::properties_pane_tests::seated_homed::the_patterns_commit_waits_for_the_run_and_says_so` performs `AddDatum`, whose run starts on another thread, and then `CancelEvaluation`. Its next line asserts that the commit waits. If the run lands between the two there is nothing to cancel, the commit is live, and the row panics with `the row waits, and says so`.

Seen once, in a parallel run of the viewer's slow set (601 rows, 4 cores). It passed 24 of 24 when repeated, half of those just after a burst of six copies at once. The race is read from the code, and was not forced.

A fix holds the evaluation so that it cannot land before the cancel.
