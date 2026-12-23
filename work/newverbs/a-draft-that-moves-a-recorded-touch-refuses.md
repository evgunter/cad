---
id: a-draft-that-moves-a-recorded-touch-refuses
kind: issue
title: A draft that moves a cell a contact record names, or a corner on a point two vertices share, refuses unread
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`topo::draft_faces` refuses, unread, where the draft would change a cell
that one of the body's contact records names
(`DraftError::RecordedTouch`), or move a corner whose point another
vertex shares (`DraftError::SharedPoint`):
`crates/topo/src/draft.rs`, `untouched_records`. A record elsewhere in
the body is carried.

The offset doors do more with a shared point: they solve it once over
every plane at it, and part it by solid where those do not concur
(`replace_face::group_by_point`, `split_by_solid`). A record on a face
whose neighbour alone was drafted could still hold, and is refused too.
