---
id: the-store-keeps-an-imported-file-whole-in-every-version
kind: issue
title: The store writes an imported file whole into every version and every undo state
status: open
opened: 2026-12-26
priority: P1
cost: M
design: true
---

Filed by the import node (`work/export/a-document-cannot-hold-an-imported-body.md`).

A document that holds an import holds the STEP file, and so do its canonical
bytes (`editor_core::persist::canonical_bytes`). The store writes canonical
bytes whole, one file for each version that a head was
(`crates/pncad/src/workspace.rs`) and one for each state of the history
(`crates/pncad/src/workspace/history.rs`), and the viewer records a state for
each action. So each action on a document with an import writes the file
again.

**Measured** (2026-12-26) on
`crates/step-import/tests/fixtures/wild/occ-oss/b123d_nema17_bracket.step`,
166 264 bytes, in a document that holds the import and nothing else: 170 884
canonical bytes for each version, where an empty document has 175. The
excess over the file is nearly all JSON escapes, 3 % here. A hundred actions
on that document write 17 MB, and on one with the 553 026 bytes of
`framework/FRAMEWORK_DESKTOP_BLANK_TILE.stp`, about 56 MB.

`[import.document]` (`docs/DESIGN.md`) names the means: the document's hash
covers the bytes by their own hash. That is *Not yet* so, and it comes
before the viewer's part (`work/export/the-viewer-cannot-place-a-step-file.md`).

## The question: where the file is spelled by its hash

No saved document is owed a migration either way (`persist/mod.rs`, module
docs: a format change needs none).

- **In the canonical bytes**, as a font's file is
  (`[variables.text]`): the document and its canonical bytes spell the file
  by its SHA-256 (`editor_core::File`, `FileHash`), a save writes the bytes
  once in base64 under `"files"`, and the store keeps them beside the
  versions (`editor_core::persist::Version`, `files_named`). This is what
  DESIGN says. One type and one path then hold every file of a document,
  and taking a pin does not hash the file again. It costs an edit that
  spells a file whole, as the font's has (`text::whole`), walks of a
  document's files that read nodes as well as variables (`Doc::files`), and
  a saved STEP file that is no longer text in the saved document.
- **Beneath the canonical bytes**: the store alone keeps each file once and
  puts it back when it reads a version. The canonical bytes, and so the
  pins, stay as they are, and the document's own format does not change. But
  the hash goes on covering the bytes themselves, so **DESIGN's "by their own
  hash" would have to change**; the store gets a second way to keep a file
  beside the font's; and every reader of a version's bytes
  (`Workspace::resolve` and `pinned` through `load_canonical`, the history's
  states, the check that a version hashes to its name,
  `Evaluation::held_version`, Python's `canonical_bytes`) has to be served
  the text put back.

The first is the recommendation. It is cheapest before documents with an
import are kept, since it changes their pins.

## Done when

An action on a document that holds an import writes to disk no more than one
on the same document without it, within the size of a hash, and a store of
format 1 still opens.
