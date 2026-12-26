---
id: a-python-document-cannot-read-a-lofts-match-back
kind: issue
title: a Python document cannot read a loft's match back, or which strut an edit stranded
status: open
opened: 2026-12-24
priority: P3
---


A loft's match is written from Python (`LoftMatch`, `LoftStrutEnd`,
`crates/pncad-py/src/py/doc.rs`) and three things of it cannot be read or
said there:

- **No door reads a document's match back.** `Doc.section_ids` and
  `Doc.strut_ids` answer the ids, and `LoftStrutEnd` answers its own piece
  and fraction, but no method answers the `LoftMatch` of a loft, and a
  `LoftMatch` answers nothing of itself. An edit that moves one strut has to
  hold the list that the author wrote.
- **`stranded_strut` says which loft, and not which strut.** `Maintenance`
  has `node` and `name` alone. The kernel's `StrandedStrut` carries the
  strut's place, the section and the piece
  (`crates/editor-core/src/edit.rs`), so a program that repairs a match has
  to read them out of the prose.
- **Every new strut is written `(ends, None)`.** `LoftMatch.struts` takes
  the kept id beside the ends for all of them, so a first match, which can
  keep none, writes `None` once a strut. A bare list of ends could mean a
  new strut.

`python-has-no-maintenance-net-door` is the neighbour on the second.
