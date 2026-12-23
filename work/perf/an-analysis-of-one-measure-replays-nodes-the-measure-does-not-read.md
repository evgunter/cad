---
id: an-analysis-of-one-measure-replays-nodes-the-measure-does-not-read
kind: issue
title: A sampled or boxed analysis of one node evaluates the whole document at every sample
status: open
opened: 2026-12-22
priority: P3
cost: M
---

Found by the sweep of `ux/certify-cone` for whole-document evaluations handed no earlier run.

These analyses answer about named nodes and evaluate every node of the document at each point or leaf they visit:

- Monte Carlo's samples, `crates/editor-core/src/mc.rs:556`, one evaluation per sample.
- The clearance query's witness rebuild, `crates/editor-core/src/clearance.rs:2296`, one per witness.
- A boxed drive's leaf where the drive has no node store, `crates/editor-core/src/drive.rs:1545`. With the store (`MemoDial::Nodes`), a leaf reuses the nodes whose read set did not move, so this one costs the first leaf and the nodes the box varies.
- A leaf replayed for its readback, `crates/editor-core/src/eval/mod.rs:4084` and `:4127`.

`editor_core::evaluate_reads` evaluates a set of nodes and what they read.

**What to settle first.** An analysis refuses a document some of whose nodes do not build (`DriveRefusal::WitnessDoesNotBuild` asks that every node be usable). Narrowing the evaluation narrows that refusal to the nodes the question reads, which a person would notice, so it is a decision and not only a saving.

**Not measured.** The cost is read off the call sites.
