---
id: the-trace-panics-on-a-kernel-fault-the-split-and-the-sweep-return
kind: issue
title: The trace panics on a kernel fault the split and the sweep return typed
status: open
opened: 2026-12-04
priority: P2
---


Found by PR 8161's reviews (item 7 of its fix list), left by its fix pass.

`crates/topo/src/boolean/trace.rs`, `unstored` (near line 278): a storing door's refusal that is a kernel fault is an `unreachable!` there (`StoreRefusal::Desync`; `OutsideBracket | Unbracketed(None)`, spelled `StoreRefusal::UNHELD` since PR 8161), and `refused` beside it panics the same way on a pose fault and a method fault. The same refusals are typed where the split and the sweep read them: `MeetFault::Contradiction` in `crates/topo/src/splitting/classify.rs`, `BooleanError::ClassificationInvariant` in `crates/topo/src/boolean/reduce.rs`.

`TraceFault` has no variant for a kernel fault. Adding one reaches `editor-core`'s `TraceStepFault` display, the python tags (`crates/pncad-py/src/tags.rs`, `trace_step_fault_tag`) and the refusal tables that list every variant (`crates/editor-core/tests/refusal_concision_chains.rs`), which is why the fix pass did not do it for one arm of four.

What it needs: one variant (`TraceFault::Fault { what: &'static str }` or the like) for all four arms, its tag and its recourse sentence, and the tables' rows.
