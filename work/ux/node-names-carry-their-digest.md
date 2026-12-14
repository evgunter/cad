---
id: node-names-carry-their-digest
kind: issue
title: every mention of a node carries its digest after its label, five times in one pane
status: closed
opened: 2026-12-10
priority: P1
cost: E
branch: ux/inspector
closed: 2026-12-14
pr: 9151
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

## Ruling

Ev, PR 8961 (2026-12-11): the viewer never shows the tag. A node is
named by its label alone (its kind when it has none), in a look of its
own that marks it as a node, as a link; its hover gives the kind, the
tag and whatever else tells two nodes apart. The rule is GUI-DESIGN
G4's; plain text keeps `"label" (tag)`.
