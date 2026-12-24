---
id: a-unit-pick-on-a-point-is-two-undo-steps
kind: issue
title: a unit picked for a point's two coordinates is two undo steps, one SetSlotUnit per component
status: closed
opened: 2026-12-13
priority: P2
cost: M
branch: ux/combine-offers
closed: 2026-12-24
pr: 10272
---


Found by the FULL review of PR 9161 (`ux/profile-rows`); pre-existing.

The doors menu's unit door writes every writable component of a value
(`ViewerBehavior::door_picked`, `crates/viewer/src/pane/properties.rs`,
the `DoorPicked::Unit` arm), and it does so by pushing one
`SessionOp::SetSlotUnit` per component. The frame's ops are performed
one by one (`ViewerApp::perform_batch`), each its own history entry, so
picking `cm` for a point's `x, y` takes two undos to take back — one
gesture, two steps, the second leaving the point half re-noted.

What a fix needs: a session op that re-notes several slots of one node
as one `DocEdit` (or `SetSlotUnit` taking a list), so the unit door's
one pick is one undo step; the same door serves slot rows and a
profile step's held fields, so both are fixed at once.

## Closed (2026-12-24)

PR 10192 gave a unit pick over several slots one operation, so one undo step. PR 10272 adds the tests: one step from the menu, and none of the slots written where one refuses.
