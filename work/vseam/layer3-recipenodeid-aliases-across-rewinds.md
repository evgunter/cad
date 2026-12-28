---
id: layer3-recipenodeid-aliases-across-rewinds
kind: issue
title: Viewer and editor-core docs still state a node-id reuse hazard that digest ids ended, and two of DI1's rows are missing
status: closed
opened: 2026-08-31
refs: [1375]
priority: P4
cost: E
branch: embedsmooth/quick-vseamdocs
closed: 2026-12-26
pr: 11457
---

A `RecipeNodeId` is a digest of the mint chain (`crates/editor-core/IDENTITY.md` DI1, N1), so a held id can no longer come to name a node nobody picked, and a replaced document drops the tools' and the drafts' holds. The defect this row was filed for (GitHub issue 1384) is fixed. Two things are left.

**Prose that still states the old hazard**, now false:

- `crates/viewer/src/seats.rs`, the module header's survival section: ids as "a small per-document counter" that fresh inserts "re-mint".
- `crates/viewer/src/combine.rs`, the module header ("the id-reuse hazard it does not cover") and the doc of the spacing fault's `Stale` arm ("the same id may name a different node altogether").
- `crates/viewer/src/blend.rs`, the last paragraph of `BlendTool::reconcile`'s doc.
- `crates/viewer/tests/creation_ops.rs`, the doc of the row that puts a `NewDocument` under a held pick.
- `crates/editor-core/src/doc.rs`, `Doc::has_minted`'s doc, which still describes "DI1's walk" and "descent first, then liveness". DI1 has a holder keep the bare id and ask the document in hand: `Doc::has_minted`, then `Doc::node`.

**Rows pinning DI1's bullets**, where none exists: undoing past the mint drops a pick and redoing restores it (`crates/viewer/tests/select_pick.rs` covers the undo half, for a selection), and a sibling branch's different insert leaves a held id foreign while a byte-identical one keeps it.

Trimmed on 2026-12-24 to what is left; the history of the hazard and of DI1's ruling is in this file's git log.

## Closed

The prose listed above states DI1's rule or is gone, as is the same old
walk in the header of `crates/editor-core/tests/edit_has_minted.rs`. The
bullets are pinned for a selection by
`a_held_node_is_foreign_on_a_sibling_branch_until_the_identical_insert`
in `crates/viewer/tests/select_pick.rs`: undo, redo, a sibling branch's
different insert, and the identical one.
