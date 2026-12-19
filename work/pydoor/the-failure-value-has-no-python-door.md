---
id: the-failure-value-has-no-python-door
kind: issue
title: a node's failure as one value (headline, account, levers, written units) has no Python spelling
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
---


## Finding

PR 9168 made a node's failure one value, `editor_core::Failure` from
`NodeError::failure` (`crates/editor-core/src/eval/failure.rs`): the
decision's headline and account told in the units the author wrote,
and its levers as data (`FailureLever`: a slot to change with the
bound that passes, a cusp to declare, words). The Rust façade carries
it (`crates/pncad/src/document.rs`), and the viewer offers the levers.
Python reads only `EvaluationError`'s message, so its levers are prose
there, and the bound a decision states is not reachable.

The binding census lists the names under `B-FAILURE`
(`crates/pncad-py/tests/test_binding_census.py`, `FAMILIES`).

## What closing it needs

A Python shape for the value on `EvaluationError` (headline and account
in a notation, levers in Python's own spelling: the parameter to change
and its bound, `.cusp()` for a declared cusp), and one test row per
`FailureLever` arm.
