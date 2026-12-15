---
id: path-rows-show-bare-numbers-in-mixed-units
kind: issue
title: path step rows show bare numbers with no unit, a defaulted coordinate in metres beside a typed one in mm
status: closed
opened: 2026-12-11
priority: P1
cost: E
closed: 2026-12-14
pr: 9033
branch: ux/editing
---

## Finding

Driven: `Add path loop`, `at`, then `line_to` rows typed in mm.
The rows read `x = 15  y = 0`, `x = 0.015  y = 5`, `x = 10  y = 8`: a
defaulted coordinate in metres (0.015) beside a typed mm one (5), no unit
on either, while the header says `written in m`. Rectangle and circle rows
carry a unit picker, which reads `mixed` once x is mm and y is not.
Residue of prefer-the-authors-unit-over-metres (closed) in the path
editor. Sites: `crates/viewer/src/pane/profile.rs` path step fields;
`crates/viewer/src/pane/properties.rs:1273` ("mixed").
