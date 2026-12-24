---
id: the-profile-editors-arc-menus-say-nothing-of-their-choices
kind: issue
title: The profile editor's arc and target menus say nothing of their choices
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/easy-said
closed: 2026-12-24
pr: 10235
---


## Finding

Each choice of a tool says on hover what a person would use it for. The
profile editor's own menus do not: which side of the chord an arc bulges
to (`side_picker`), which way round it goes (`winding_picker`, whose
choices read `ccw` and `cw`), how an arc is given (`arc_fields`) and what
a step runs to (the `path_target` menu), all in
`crates/viewer/src/widgets.rs`.

## What is owed

One sentence on hover for each choice, or words in the menu that need
none.

## Closed (2026-12-24)

PR 10235. The choices are in plain words, each with a sentence on hover.
