---
id: the-shell-tool-copies-the-blend-tool-layer-by-layer
kind: issue
title: The shell tool copies the blend tool layer by layer (event, reconcile, panel, freeze note, door), where both are one body plus held entities
status: open
opened: 2026-12-04
priority: P3
cost: M
refs: [the-tools-ordered-pick-lists-each-reimplement-pick-survival, the-clearance-tool-copies-the-seat-machinery]
---

Found by the review of PR 8234 (style Q1). `FaceList` (`crates/viewer/src/facelist.rs`), which the shell and the draft tool share, holds one body and an ordered set of its faces. `BlendTool` (`crates/viewer/src/blend.rs`) holds one body and a set of its edges. Each layer is written twice:
- `FaceListEvent` and `BlendEvent` (OtherTarget / TargetLost / *Lost);
- `reconcile`;
- `shell_tool_ui` and `blend_tool_ui` (`pane/create.rs`);
- `FREEZE_NOTE`, and a third in the draft tool (`crates/viewer/src/drafttool.rs`);
- the `Retold` arms in `frame.rs`.

The prose says so itself ("the blend tool's two questions", "the blend door's shape"). The fix is one "body plus held entities" core that both tools read, with the entity kind (edge or face) and the order rule (set or sequence) as its parameters. The ordered-list sibling is `the-tools-ordered-pick-lists-each-reimplement-pick-survival`.
