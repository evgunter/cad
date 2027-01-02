---
id: what-a-replaced-file-kept-is-not-proposed
kind: issue
title: Replacing an import's file keeps no name, and nothing proposes which cells are the same
status: open
opened: 2026-12-26
priority: P1
cost: H
---

Filed by the import node (`a-document-cannot-hold-an-imported-body`).

`[import.revision]` (`docs/DESIGN.md`) says that the edit which replaces an
import's file states which cells of the new file are which cells of the old,
that those keep their names, and that a proposal is found for the author to
accept. `DocEdit::ReplaceImportFile` (`crates/editor-core/src/edit.rs`)
states none. It gives the file a new id, so every old name stops, and it
reports each one that the document carries. The repair is a new selection or
a `Rebind` for each name.

**A part's users are told later still.** An edit reports the names that its own
document carries. Where a part replaces its file, a host that shells a face
of an instance of it learns of the loss at evaluation, by a refused
selection: `UpdateReference`, the edit that takes the part's new version,
reports nothing of what any change in a part does to the host's names, this
one among them.

## What closing it takes

1. **The edit's `keeps`**: pairs of a new cell and the old name that it goes
   on with, checked one to one, held in the document and carried by every
   door that carries a name. **This is a saved form, and a second spelling
   of an imported cell's name beside the file's own id**, so it needs the
   design's reading before it is built: the old name spells the old file's
   id, which the node no longer holds, and the load door must know it as
   kept.
2. **The proposal**, a read and not an edit: a new face is offered as an old
   one where the two lie on one surface at the file's band, overlap, and are
   each other's only match. Edges and vertices follow from their faces.
3. The Python door for both, and the viewer's (`the-viewer-cannot-place-a-step-file`).

A document that this version saved needs nothing done to it. It holds the
new file's id and no name kept, which is what an edit with no `keeps` says.
