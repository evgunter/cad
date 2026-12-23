---
id: remove-loop-keeps-the-keyboard
kind: issue
title: Remove loop keeps keyboard focus after a profile is selected, so Enter or Space deletes a loop
status: dispatched
opened: 2026-12-13
priority: P2
cost: E
branch: ux/open-on-the-selection
---


## Finding

From the FULL review of PR 9033 (`ux/editing`), driven with
`crates/viewer/examples/drive.rs`: after a profile is selected, keyboard
focus sits visibly on loop 0's `Remove loop` (`pane::profile::edit_door_ui`,
the `REMOVE_LOOP` button), and it keeps it while the profile fails and the
plate vanishes. A key that activates a focused button then deletes a loop
nobody aimed at. First noted as a bullet of
`a-half-typed-value-hides-the-part-and-moves-the-pane`, which PR 9033 did
not address: giving the focus up on every selection change would break the
variables list's row focus (`ViewerBehavior::variables_ui`), so it needs its
own look.

Wanted: a selection change does not leave focus on a destructive button the
person did not reach for.
