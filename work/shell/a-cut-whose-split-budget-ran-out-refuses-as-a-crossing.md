---
id: a-cut-whose-split-budget-ran-out-refuses-as-a-crossing
kind: issue
title: A moved wall's cut whose split budget ran out refuses as a crossing, and asks for a thinner wall
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## What

`MovedWall::cut` (`crates/topo/src/shell.rs`) halves a spiric or spline edge
until its pieces' balls are within the band, at most `ARC_SPLIT_BUDGET` (1024)
times for one line, and then adds each leftover piece's ball to the set. An
overlap that only a leftover ball makes is refused as
`ShellError::OffsetsCross`: "less material than two walls", with a thinner wall
for its lever. Nothing was decided there, and the words send the user the
wrong way.

Met on a three-quarter frustum, base radius 1, 2 high, its top 300 times
narrower, with a wall 2 % of the top's radius (review of PR 10884).

## What is owed

The two sets read apart: what the decided pieces cover, and what the leftovers
may add. An overlap of the second alone is a refusal that says that the
reading ran out. No variant of `ShellError` says so (`Escalated` carries a
margin, and there is none), so it is a new one, through `editor-core`'s
`verbs/shell.rs` and `pncad-py`'s `tags.rs`.
