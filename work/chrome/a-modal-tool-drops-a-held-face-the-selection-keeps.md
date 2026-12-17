---
id: a-modal-tool-drops-a-held-face-the-selection-keeps
kind: issue
title: A modal tool drops a held face that only cannot resolve for now, while the selection keeps the same pick
status: open
opened: 2026-12-04
priority: P3
cost: M
refs: [a-failed-boolean-says-so-only-in-its-tree-row, 8200]
---


Found by a designer weighing `work/vnews/a-failed-boolean-says-so-only-in-its-tree-row.md` ([ev] PR 8200), 2026-12-04; by reading, not yet measured.

One state, two policies: a modal tool's held face plane is DROPPED when its verdict merely cannot resolve yet (`crates/viewer/src/tools/combine.rs` `reconcile_plane` via `resolves()`, likewise near `combine.rs:1153`, and `matetool.rs:3354`), while the selection KEEPS such a pick and only shows its verdict. PR 8200's agreed design keeps a pick that waits on a failed node (failures are usually transient; undo can bring a referent back), so the tools should keep it too.
