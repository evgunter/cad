---
id: main-red-the-binding-census-misses-evaluation-parts-sym
kind: issue
title: Main red (python suite): test_binding_census fails because Evaluation::parts_sym is neither bound nor listed
status: closed
opened: 2026-11-30
closed: 2026-12-03
pr: 8182
priority: P1
cost: E
---


## Finding

`crates/pncad-py/python/tests/test_binding_census.py::test_every_member_of_a_matched_type_is_spelled_or_listed`
fails on every PR whose diff runs the python suite. The cause is
`pub parts_sym` on `Evaluation` (`crates/editor-core/src/eval/mod.rs`),
added by commit `1122b04024` (session-state work), which is neither
bound in Python nor listed in the census's `MEMBERS_NOT_BOUND` /
`MEMBERS_BOUND_AS`. Main's own CI skips the python suite, so main shows
green while every python-touching PR inherits the red.

Seen on STRUT's PR 7871 (run on head `3f10dc3722`), on
`quad/widest-first` with the identical assertion, and red python suites on
`strut/turn-vocabulary-one-shape`, `tang/capped-tube-fallback` and
`tang/pinch-u2b-node-split` (those logs not read).

The fix is either a census entry for `Evaluation::parts_sym`, or a
binding if Python callers should read it. Which one is the binding
owner's call.

Signed: (STRUT orchestrator)

## Closed

Already fixed on main: `crates/pncad-py/tests/test_binding_census.py` lists `"Evaluation::parts_sym": INTERIOR`, and the python suite is green on PR 8176's run.
