---
id: three-seat-tools-hand-the-same-calls-on-to-their-seats
kind: issue
title: viewer: PatternTool, PartTool and SweepTool each hand the same calls on to their Seats
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by the review of PR 10516. `SweepTool`, `PartTool` and `PatternTool`
(`crates/viewer/src/combine.rs`) each hold a `Seats` and hand `pick`,
`seats`, `reconcile` and `respeak` on to it, and the last two `pick_at`
and `clear` as well. What each says of its own is its op, and what it
holds beside the seats. A tool that is seats and an op could be one type
that takes the roles, with the three as its constructors.

It is not `the-tools-ordered-pick-lists-each-reimplement-pick-survival`
(these reimplement nothing) nor
`the-shell-tool-copies-the-blend-tool-layer-by-layer` (they hold no
entities).
