---
id: a-draft-that-moves-a-recorded-touch-refuses
kind: issue
title: A draft that changes a face holding a touch recorded within one solid, or a corner on a point two of its vertices share, refuses unread
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`topo::draft_faces` refuses, unread, where one of the body's contact
records between two cells of one solid names a cell on a face the draft
changes (`DraftError::RecordedTouch`), or a corner of such a face stands on
a point another vertex of the solid shares (`DraftError::SharedPoint`):
`crates/topo/src/draft.rs`, `untouched_records`. That is wider than the
cells that move: a touch that stands still on a face whose far side
changed is refused too, since the interference reading
(`shell::walls_cross`) leaves out the cells two faces share and not the
ones a record joins. A record elsewhere in the body is carried. A record
of two solids refuses nothing: the draft drops one that a changed cell is
part of, and its gate reads that pair again.

The offset doors do more with a shared point: they solve it once over
every plane at it, and part it by solid where those do not concur
(`replace_face::group_by_point`, `split_by_solid`).
