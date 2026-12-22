---
id: the-variable-name-field-opens-without-focus
kind: issue
title: the name… door opens its field without keyboard focus, so typing goes nowhere
status: closed
opened: 2026-12-11
priority: P2
cost: E
closed: 2026-12-14
pr: 9033
branch: ux/editing
---

## Finding

Driven: click the `name` → `radius` door, type `hole_r`, Enter: the
typing goes nowhere and `Name` stays disabled until the field is clicked.
Other doors call `request_focus` (`crates/viewer/src/pane/properties.rs:1015`,
`2241`); this one does not.
