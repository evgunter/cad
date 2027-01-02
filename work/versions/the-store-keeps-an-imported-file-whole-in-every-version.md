---
id: the-store-keeps-an-imported-file-whole-in-every-version
kind: issue
title: The store writes an imported file whole into every version and every undo state
status: open
opened: 2026-12-26
priority: P1
cost: M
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

## Two ways, and what each does to what is saved already

- **Beneath the canonical bytes (recommended).** The store keeps each
  imported file once, in a file named by its hash, writes a version with
  the file's place marked by that hash, and puts the text back when it
  reads the version. The bytes that are hashed, and so every pin, stay as
  they are. Nothing in a saved document changes, and a version already
  written whole is still read, since its bytes hash to its name. What
  changes is the store's layout: `STORE_FORMAT` is
  `pncad-store 1 sha256`, and a build refuses a store of any other, so a
  new build has to read a store of format 1 and an old one refuses the new.
  A file that only `ImportFile` knows how to spell back exactly (text, or
  hex where it is no UTF-8) needs its door in `editor_core::persist`.
- **In the canonical bytes**, which would spell the file by its hash. Then
  each version is self-contained no longer, and the pin of every version
  that holds an import changes. A document that pins such a version would
  name one that no store holds under that name, so documents saved before
  the change would have to be migrated. It buys one thing that the first way
  does not, that taking a pin does not hash the file again.

What reads a version's bytes as the whole document, and so has to be served
the text put back: `Workspace::resolve` and `pinned` through
`load_canonical`, the history's states, the check that a version hashes to
its name, `Evaluation::held_version`, and Python's `canonical_bytes`. Nothing
takes a saved head's bytes to be its canonical bytes: a head is loaded, and
its pin is derived again.

**A font's file is kept the second way** (`[variables.text]`): the document
and its canonical bytes spell it by its SHA-256 (`editor_core::File`,
`FileHash`), a save writes its bytes once in base64 under `"files"`, and the
store keeps it beside the versions (`editor_core::persist::Version`,
`files_named`). So that store is there to use. Spelling an import's file so changes the
pin of every document that holds one, and costs least before any is kept.

## Done when

An action on a document that holds an import writes to disk no more than one
on the same document without it, within the size of a hash, and a store of
format 1 still opens.
