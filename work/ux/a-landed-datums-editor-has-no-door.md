---
id: a-landed-datums-editor-has-no-door
kind: issue
title: a datum has no 'edit placement', so a mate cannot be added to one after its editor closes
status: closed
opened: 2026-12-23
priority: P2
branch: ux/easy-picks
cost: E
closed: 2026-12-24
pr: 10254
---

## Finding

`Add` > `New plane` opens the placement editor on the datum it makes.
Once that editor closes, the datum's Properties lists its mates, each
with `remove`, and its value fields, and has no `edit placement`:
`pane/properties.rs:1176` draws the doors of `world::placements_through`
(`crates/viewer/src/world.rs:826`), which lists only nodes that make a
copy (`Node::makes_a_copy`), and a datum makes none.

So a mate can be taken off a datum there and not put on one. The other
way in, a finding's own offer to edit the placement
(`recourse::Lead::EditPlacement`), is drawn only where a mate is at fault.

## Fix

A datum's Properties offers its editor as a copy's does. Settle its words
with it: "edit placement" is the label where one body is copied, and a
datum copies none.

## Closed (2026-12-24)

PR 10254. Its Properties have an `edit datum` button.
