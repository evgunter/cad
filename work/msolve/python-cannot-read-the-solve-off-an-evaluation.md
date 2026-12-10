---
id: python-cannot-read-the-solve-off-an-evaluation
kind: issue
title: Python has no door from an evaluation to its poses, so a script that evaluates and solves pays the evaluation twice
status: open
opened: 2026-12-09
priority: P3
cost: M
---

Split out of `test-callers-solve-beside-their-own-evaluation` on review of PR 8796 (the msolve6 sweep): this is new API, a design question that the mechanical test sweep cannot close.

`crates/pncad-py/src/py/mate.rs` `solve_document` evaluates once and
keeps the evaluation inside the returned `SolvedPoses`, but neither
`SolvedPoses` nor `Evaluation` (`crates/pncad-py/pncad.pyi`) lets a
Python caller that already ran `evaluate(doc, resolver=)` read the
poses off it, or reuse the solve's evaluation. Four test sites pay
twice (`test_assembly_author.py` 365, `test_face_frame.py` 669 and
713, `test_world_pins.py` 115); a user script shaped the same way
does too. A fix is new API (an `Evaluation`-taking reading, or
`SolvedPoses.evaluation`), so it was out of the sweep's fence.
