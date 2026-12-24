---
id: probe-rows-assert-in-one-direction-only
kind: issue
title: Refusal rows that assert an absence from a state that never held the thing
status: open
opened: 2026-09-04
priority: P3
cost: E
---

## Finding

A row that asserts "the refusal did not set X" from a state that never held X
cannot tell "does not set" from "does not clear", and passes either way.
`range?`'s first rows did this: they asserted `session.range().is_none()`
after a refused `range?` from a session that had never started one. The fix
starts a run first and asserts that its reading stands after the refusal
(`crates/viewer/tests/range_reading.rs`
`admission_refuses_ahead_of_the_click_in_the_kernels_words`, `gui_variables.rs`,
`story_parametric.rs` stage 8).

The probe that this row was filed on is deleted, and its other findings with it
(they are in this file's history).

## Owed

Sweep the viewer and editor-core suites for the shape: an
`is_none()`, `is_empty()` or "unchanged" assertion after a refusal, where
the state before it was already empty. Give each one a state that holds the
thing. That sweep has not been run outside the range rows.
