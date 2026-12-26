---
id: every-tool-commit-withheld-sweep-is-a-hand-written-list
kind: issue
title: app.rs' 'every tool commit waiting on a pick is withheld' sweep iterates a hand-written list, not ToolKind::ALL, and misses Shell, Loft and the placement tool
status: closed
closed: 2026-12-24
opened: 2026-12-04
priority: P3
cost: E
---

Found by the review of PR 8234. `every_tool_commit_waiting_on_a_pick_is_withheld_and_names_the_pick` (`crates/viewer/src/app.rs`) is headed "Every" but iterates a literal list of tools, not `ToolKind::ALL`. Shell, Loft and the placement tool are not in it, so their panels' withheld state and their "no … picked yet" text are untested at panel level. Some of them may be covered by later rows in the file. Make it walk `ToolKind::ALL`, with one per-kind setup function that the compiler keeps exhaustive, and an explicit exemption for a tool with no pick-gated commit.

## Closed

The sweep walks `ToolKind::ALL` through an exhaustive match, which adds
Loft and Shell and says why the three others have no row there.
