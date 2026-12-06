---
id: two-rollback-mechanisms-for-one-python-action
kind: issue
title: Python's binder door rolls back by snapshot, while its other multi-edit doors record through d::Recording
status: open
opened: 2026-12-04
priority: P3
cost: M
---


Found by PR 8238's review.

pncad-py makes a multi-edit action atomic in two ways:
- `crates/pncad-py/src/py/each.rs:60` `Snapshot`, used by `Doc.each`, its
  block and the preset writers, clones the document and its maintenance
  before the action. It puts both back on any error, and gathers the
  action's maintenance through `Doc::action`.
- `d::Recording` (`crates/pncad-py/src/py/doc.rs:1243`, `:1247`, `:1632`),
  used by a labelled insert and the other multi-edit doors, applies the
  edits as one kernel action. That action lands with its document and
  maintenance paired, or not at all.

`Doc.each` cannot use `d::Recording` as written, because the body is
Python and inserts through `Doc`'s own doors between the door's edits.
Two mechanisms still mean two ways for an action's maintenance and
rollback to drift.

**Done when** one mechanism serves every multi-edit Python door. That
may be a `Recording` that `Doc`'s single-edit doors join while one is
open, or the snapshot for all of them. A row checks that each door's
rollback and `last_maintenance` agree.
