---
id: the-unit-picker-says-mixed
kind: issue
title: a row whose fields are written in two units reads only 'mixed', which says neither unit
status: review
opened: 2026-12-13
priority: P3
cost: E
branch: ux/narrow-window
pr: 10166
---


## Finding

From the FULL review of PR 9033 (`ux/editing`), finding N3. A profile row
whose fields are written in two units (a path row defaulted under `m` beside
a typed `mm`, review 6302's rule that a fresh row lands in the notation its
field showed) reads `mixed` in its unit picker
(`ViewerBehavior::unit_picker`, `pane/properties.rs`, `MIXED`), and since
PR 9033 the same word while the row is pending (`pane::profile::held_units`).
`mixed` says the fields disagree and not which unit each is in; the picker is
`UNIT_PICKER_WIDTH` wide, so `mm, m` does not fit in it as it stands.

This is the `mixed` complaint left open on
`path-rows-show-bare-numbers-in-mixed-units`. Wanted: the row says each
field's unit (beside the field, or on the picker's hover), or a fresh row
is written in the unit its neighbours are.
