---
id: a-ball-on-a-drafted-cap-loses-its-record
kind: issue
title: A draft of a far wall takes a ball's touch on the cap off the record, and leaves two pairs unread
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

A `union` records a ball that rests on a block's cap. A draft of the block's
far wall re-trims the cap, so the cap is a cell the draft made, and
`carried_records` (`crates/topo/src/draft.rs`) leaves the touch to the gate.
The gate cannot decide a ball against a plane's face, so the record goes and
two undecided pairs take its place, though neither the cap's plane nor
anything beside the touch moved
(`crates/sweep/tests/draft_beside.rs`, `a_ball_on_a_drafted_block_is_said_undecided`).
A body that a `⊔` made has no such record to lose: there the pairs are
undecided before the draft as well.

A round pin seated on the cap, and a flat seat on a cap with a round hole in
it, are read and recorded (`a_seat_beside_a_round_edge_stays_recorded`).

## Owed

Either the gate decides a ball at rest on a plane, which cures the `⊔` too, or
the carry keeps the record of a touch where the face's surface did not move
and the touch lies clear of every edge that did. The second needs the place of
the touch, which a record does not hold.
