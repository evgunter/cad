---
id: python-has-one-class-for-a-run-that-finished-and-one-that-stopped
kind: issue
title: Python has one Evaluation class for a run that finished and one that stopped
status: open
opened: 2026-12-24
---

`editor_core::evaluate` hands back one of two types: an `Evaluation`,
in which every node has a result, or an `Underway`, a run that a cancel
or the member budget stopped, in which each node is settled or says why
it is owed. The compiler keeps a stopped run out of every door that
reads a whole document.

Python has the one class `Evaluation`
(`crates/pncad-py/src/py/value.rs`), which holds either. It says which
through `canceled` and `exhausted`, and a method that needs the whole
document raises `EvaluationError` `node_not_evaluated` on a stopped run.
So the difference is found when a method raises, and a type checker over
`pncad.pyi` does not see it.

## The question

Whether `evaluate` should answer `Evaluation | Underway` in Python too.
For it: one vocabulary in the two languages, and `ty` finds a program
that forgot the stop. Against it: every Python program that passes no
`cancel=` would have to narrow a union to say what it can hardly meet,
the member budget being the one stop left to it.
