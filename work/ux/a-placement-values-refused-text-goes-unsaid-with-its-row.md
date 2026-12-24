---
id: a-placement-values-refused-text-goes-unsaid-with-its-row
kind: issue
title: Text that a placement's value refused goes unsaid when its row goes
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/easy-said
closed: 2026-12-24
pr: 10235
---

## Finding

Read in the code, not driven. A value row of the placement editor (a freedom
that its mates leave) keeps the text it refused. When the row goes, because a
mate was added or an Undo brought one back, `Drafts::retain_placement_values`
(`crates/viewer/src/drafts.rs`) lets go of the text and the status line says
nothing. A mate's offset, a node's value and a variable's row all say it, by
`Drafts::fields_gone`.

`fields_gone` cannot answer for a value: which freedoms are left is derived
by the editor's proposal, and not held by the document.

## What would close it

The same sentence (`offer::TextGone`) as the value's row goes, by an Undo and
by a mate added in the editor.

## Closed (2026-12-24)

PR 10235. The text is said as its row goes, a value's and an offset's alike.
