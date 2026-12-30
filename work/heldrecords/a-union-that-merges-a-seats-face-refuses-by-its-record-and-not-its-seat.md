---
id: a-union-that-merges-a-seats-face-refuses-by-its-record-and-not-its-seat
kind: issue
title: A union that merges a seat's face with a flush bridge refuses by CarryRefused, and does not say that the two parts rest on each other
status: open
opened: 2026-12-29
priority: P3
cost: E
---

Found by `atrest/seats-that-share-a-rim`, run
(`a_seat_merged_with_a_flush_bridge_still_refuses`,
`crates/sweep/tests/an_op_never_joins_two_pieces_that_rest_on_each_other.rs`).

**The scene.** `SEATS[2]` of `crates/sweep/tests/common/arc_seats.rs`, two bars
at rest on each other, one with a round corner tangent to a flush side of the
other, and a bridge that joins the two away from their seat, its top flush with
the lower bar's.

**What it says**: `CarryRefused`, "whether record 0's touch is on ... could not
be read". For the other pairs of bars the same union refuses by the seat
(`TouchesItself`), which names the two faces and tells what to do. Both refuse,
and the union would make one solid that touches itself, so nothing is lost but
the reason.

The record of the seat is carried onto the merged top before the seat is asked
for. Asking for the seat first would give the one answer.
