---
id: the-patterns-commit-row-cancels-a-run-that-may-have-landed
kind: issue
title: The test that a pattern's commit waits for the run fails now and then, since the run it cancels may have landed
status: open
opened: 2026-12-24
priority: P3
cost: E
---

`app::properties_pane_tests::seated_homed::the_patterns_commit_waits_for_the_run_and_says_so` (`crates/viewer/src/app.rs`) performs an insert, then `SessionOp::CancelEvaluation`, and asserts that the commit's row says it waits. Where the run lands before the cancel there is nothing to wait for, and it fails with "the row waits, and says so".

Seen by the unit `doors/one-member-of-a-listed-family`: once in a full run on a loaded machine, then once in eight runs alone. The unit does not touch this code. Not run on main.

An answer holds the worker until the assertion, so that the run cannot land.
