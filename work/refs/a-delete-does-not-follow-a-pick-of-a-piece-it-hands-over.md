---
id: a-delete-does-not-follow-a-pick-of-a-piece-it-hands-over
kind: issue
title: Deleting a feature of one piece of an assemble leaves a pick of that piece reading the deleted body, or is refused
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the review of PR 11560, by running it. A chamfered block `F` and a
second body `B` are assembled, the assemble is placed, and a cut reads the
placed copy's piece `F`, a pick (`Operand::Pick { placement, of: [F] }`).

- **Delete `F`.** The gesture (`continuation::splice`) hands the assemble the
  block, and applies. The pick still goes by `F`'s output, so the cut fails at
  evaluation (`NoSuchPiece`).
- **Delete `B`.** The assemble goes and the placement's source is handed `F`.
  The source door refuses (`SourceReaderRefused`), since the pick's path names
  no piece of what is placed now, and nothing is deleted.
- **Delete the tool of a cut that is the piece.** Refused too
  (`SharedVarNeedsName`).

DM6 (`crates/editor-core/REFERENCES.md`) says that each reader of a deleted
node is handed the body that the node continues. A pick reads the piece by its
path. The walk (`edit::walk_readers`) meets the nodes that read a deleted
operation, and the cut reads the placement, which stays, so `fate` is never
asked about it (`crates/editor-core/src/continuation.rs`). A pick has no edit of
its own, so each seat that reads one has to be written with a new pick: the path
with each step handed over, or the copy itself where the assemble goes.

Beside it: `a-pick-whose-copy-goes-leaves-a-document-no-save-takes.md` (the
other doors that strand a pick).

**Done when** the three deletes land and the cut builds.
