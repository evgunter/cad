---
id: a-seat-kept-as-written-is-never-checked-for-loss
kind: issue
title: a mate seat kept as the bundle wrote it is never checked for loss, so an upstream edit that moves its name leaves it stale with no PickLost
status: open
opened: 2026-12-13
priority: P3
cost: M
---


## Finding

Found in the delta review of PR 9155 (ux/mate-picks). Each frame,
`PlacementEditor::reconcile` (`crates/viewer/src/placement.rs`) empties
only the seats that hold a pick (`SeatHold::Picked`) whose reference no
longer resolves (`tree::pick_resolution`), and says each one with
`PlacementEvent::PickLost`. Some seats are held as the bundle wrote
them: a `SeatHold::Written` seat kept beside a re-seated one, and every
`MateSideDraft::Written` side. Those are never checked. If an upstream
edit moves the name such a seat selects, the seat stays stale. The
panel still says it (`SeatReads::said`), and the first anyone hears of
it is the kernel's refusal when the bundle is next offered. That
refusal is less specific than a `PickLost` naming the seat.

Whole sides as written had this gap before PR 9155; the kept-written
seat inherits it.

## Fix

Check written seats and sides in `reconcile` against the landed pair,
as picks are checked. A name that no longer resolves would be said
lost on its row, with the same `PickLost`, or with a variant of it for
a seat held as written.
