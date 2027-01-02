---
id: an-import-refuses-a-file-of-several-solids
kind: issue
title: An import node refuses a file of several solids
status: open
opened: 2027-01-02
priority: P1
cost: M
---

Filed by the import node (`a-document-cannot-hold-an-imported-body`).

An `Import` node builds a file of one solid. A file of more is a valid
document whose import refuses, `NodeErrorKind::ImportNotOneSolid`
(`wire_import`, `crates/editor-core/src/eval/wire.rs`), and its recourse is to
export each solid to a file of its own. A part that a supplier sends as
several bodies (a bearing, a hinge, a bracket with its insert) therefore
cannot be put in a document from the file as sent. Of 580 reads of the
tree's files up to 60 KB, 25 refuse for this.

## What closing it takes

- The node's body holds every solid of the file, each where the file places
  it. `step_import::import_step` returns that body already, and a name says
  which solid its cell is of and what places it
  (`ImportedCell::solid`, `placed_by`), so no saved name changes.
- `name_import` reads each cell's own instance
  (`step_import::CellOrigin::instance`), where today it is given the one.
- `ImportReport` says every instance, and the coincidences and findings
  between two solids, which a file of one has none of.
- An operation that takes one solid refuses a body of several by its own
  rule, in its own words.

It is another thing than an import that arrives as a document of parts and
placements
(`work/importgate/an-import-does-not-arrive-as-an-assembly-document.md`).
