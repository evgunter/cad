---
id: atx-and-aty-refuse-unevaluated-outside-an-evaluation
kind: issue
title: trace::resolve_chain refuses AtX/AtY outside an evaluation though they read no face, which now reaches only ProfileProgram::pieces
status: open
opened: 2026-11-02
priority: P3
cost: E
---

`trace::resolve_chain` (`crates/editor-core/src/trace.rs`) refuses `AtX`/`AtY`
with `TraceStepFault::Unevaluated` whenever it runs outside an evaluation. They
read no face, but `Traces` bundles the tolerance and the records with the
faces.

The edit door no longer resolves a program (it asks `ProfileProgram::lattice`
and `partition`, values erased), so no check is skipped over it. The module doc
and `Unevaluated`'s doc state the behaviour as intended. What is left is a
caller that resolves outside an evaluation: `ProfileProgram::pieces`
(`program.rs`), whose callers are tests.

**Owed:** split what `AtX`/`AtY` read from the faces, or say at `pieces` that a
program holding them needs an evaluation.
