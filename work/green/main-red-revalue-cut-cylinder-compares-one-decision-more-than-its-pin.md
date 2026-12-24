---
id: main-red-revalue-cut-cylinder-compares-one-decision-more-than-its-pin
kind: issue
title: Main red: revalue_cut_cylinder compares 3,094 decisions in step where its pinned red names 3,093
status: closed
opened: 2026-12-23
closed: 2026-12-23
pr: 10177
---

## Finding

`editor-core::all revalue_corpus::revalue_cut_cylinder` is red on plain main at `7f0c81b154`, default ε (found in PR 10038). It is a pinned red (`crates/editor-core/tests/revalue_corpus.rs`), and it still stops where the pin says: compared `InStep` where `Apart` is asked. But the message it must stop on names `compared: 3093,`, and the run compares **3,094**. Nothing is escalated.

So the document takes one decision more in both builds, and the pin's count is stale.

It is not the red of `main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`: that one escalates decisions, and this run has none.

## Not known

Which decision it is, and which merge added it. Name the decision before the pin is moved.

## Closed by PR 10177 (2026-12-23)

The merge that added it was PR 10043, and the decision was whether a circle's two half arcs lie along each other, read off the distance between their middles. PR 10177 answers that off the two arcs' turns, with no decision. The row passes on that PR with its pin as it stood.
