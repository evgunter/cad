---
id: the-dimension-dropdown-offers-what-the-door-admits
kind: issue
title: viewer: a variable row's dimension dropdown changes the dimension wherever the door admits it
status: parked
opened: 2026-12-04
priority: P2
cost: E
blocked_on: [a-variables-dimension-cannot-change-once-declared]
---


Filed 2026-12-04 from Ev's question in chat about the variable row's dimension dropdown (PR 8183).

## What happens

`Properties::dimension_picker_ui` (`crates/viewer/src/pane/properties.rs`) draws every dimension other than the variable's own as disabled, hovering `Refusal::kind_fixed`. The editor-core door refuses every kind change (VR3), so the dropdown can never change anything.

## What it needs

It waits on `work/doctail/a-variables-dimension-cannot-change-once-declared.md`. Once the door admits a dimension change where the result checks, each option:
- is enabled exactly when the door would admit it;
- when disabled, hovers the door's own refusal.

Picking an enabled option commits the change through that door. A refusal is asked of the door; the viewer does not predict it.

## Done when

A row picks a new dimension for a variable whose readers still check, and the change lands. A row hovers the door's refusal on an option a slot pins.
