---
id: the-store-keeps-an-imported-file-whole-in-every-version
kind: issue
title: The store writes an imported file whole into every version and every undo state
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2027-01-02
branch: export/import-file-by-hash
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

## Closed

An imported file is held as a font's is, which is what `[import.document]`
(`docs/DESIGN.md`) says: one type, `editor_core::File`, holds both. The
document and its canonical bytes spell it by its SHA-256, a save has its
bytes once in base64 under `"files"`, and the store keeps them once beside
the versions. An edit spells it by its bytes, since the document that the
edit is applied to may not have them.

**Measured again** (2027-01-02), the same two files, each in a document that
holds the import and nothing else, a hundred states written to a history
area:

| file | bytes | canonical bytes of a version | 100 states | files kept |
|---|---|---|---|---|
| none (an empty space in the import's place) | 0 | 354 | 39 053 | 0 |
| `b123d_nema17_bracket.step` | 166 264 | 636 | 67 253 | 166 264 |
| `FRAMEWORK_DESKTOP_BLANK_TILE.stp` | 553 026 | 636 | 67 253 | 553 026 |

A version is as long over the one file as over the other. A saved document
is a third longer than its file, for the base64.

The store's format is still 1: it had the files' directory for fonts, and a
document without an import has the canonical bytes that it had.
