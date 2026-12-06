---
id: a-failed-nodes-record-and-a-built-nodes-are-two-sets-of-fields
kind: issue
title: A failed node's record (NodeError's verdicts, marks, escalations) and a built node's (NodeValue's, FamilyResult's) are fields kept in step by hand, not one record type
status: open
opened: 2026-12-06
priority: P2
cost: M
---


Left by the parted gate (PR 8455, 2026-12-06), on the orchestrator's
condition for the `NodeError` fields it added. A node's record of what
it decided is the `geom_core::k_stats::Recorded` its bracket closes
with (verdicts, escalations, marks). `crates/editor-core/src/eval/mod.rs`
stores it three ways by hand: `NodeValue` and `FamilyResult` each hold
`verdicts`, `escalations` and `marks` as three `Arc`s, and `NodeError`
now holds the same three (its `verdicts` and `marks` added so the
drive's failure arm can read the decision a failure followed). One
struct both hold would make "what this node decided" one type.

Why it was not done in that PR: the three fields are read or written at
about 460 struct literals and 250 field reads across the crates and
their tests (`grep -rnE '\bverdicts:|escalations:|marks:'`: 461 lines on
the PR's head), and `NodeValue` is being reshaped by the one-walk lane
(`boxfinish/one-walk`) in the same file. Doing it after that lane lands
moves each literal once. (BOXFINISH parted-gate lane)
