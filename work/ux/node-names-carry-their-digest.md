---
id: node-names-carry-their-digest
kind: issue
title: every mention of a node carries its digest after its label, five times in one pane
status: dispatched
opened: 2026-12-10
priority: P1
cost: E
branch: ux/quiet-chrome
---

## Finding

A labelled node is spelled `"Profile 1" (ddfbd2edd222)` wherever it is
mentioned (`crates/editor-core/src/spoken.rs:437`). With one profile
selected the Properties pane shows the digest five times (the header
link, `Delete "Profile 1" (ddfbd2edd222)`, the display section,
`Extrude "Profile 1" (ddfbd2edd222)`, `Revolve "Profile 1" (…)`,
`profile "Profile 1" (…)`); the toolbar's product buttons and failure
badge carry it; the graph boxes are the label truncated before the
digest finishes (`"Profile 1" (ddfbd2ed…`).

The digest is the disambiguator when two nodes share a label. Show it
only then (or on hover), and never in a button's text.
