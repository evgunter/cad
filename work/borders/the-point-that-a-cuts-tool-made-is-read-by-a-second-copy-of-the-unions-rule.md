---
id: the-point-that-a-cuts-tool-made-is-read-by-a-second-copy-of-the-unions-rule
kind: issue
title: The point that a cut's tool made is named by a hundred lines that repeat a union's reading of its own points
status: open
opened: 2026-12-30
priority: P3
cost: M
---

From the review of PR 12344. For whoever reads the code; no name is wrong.

- `tool_point` (`crates/editor-core/src/names/emit_topo.rs`) builds in about a hundred lines, from
  a `Meeting`, the `Crossing` or `EdgeCrossing` that `Flush::meeting` (`emit_union.rs`) builds for a
  union's own vertex by the same rule. One reader of both would do.
- `Held` and `Corner`, both in `emit_topo.rs`, have names that say each other's meaning: `Held` is
  the vertices that are one operand corner, and `Corner` is what one vertex is said to be.
