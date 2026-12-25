---
id: a-path-read-past-an-unread-meeting-keeps-its-escalation
kind: issue
title: A path that answers past an unread meeting leaves the meeting's escalation beside its answer
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## What

`region::offer` (`crates/topo/src/region.rs`) offers a meeting the
composite walk did not decide to the path with its fault, and
`region::side` answers past it where it is decided farther than the
closest crossing. The answer does not rest on that meeting, but the
escalations its reading minted stay on the record beside the answer:
`geom_core::k_stats::read_in_turn` records an answering attempt's
escalations, and no ladder superseded these.

Measured 2026-12-23 at `f64` with a `Bracket` round
`ruled_region_rows::an_unread_meeting_past_the_closest_crossing_decides_nothing`'s
readings that answer: 23 or 46 live escalations beside an `Ok`, the
composite walk's rows and, for the shallow crossing,
`bool_ruled_region_component`.

## What it costs

Nothing in soundness: a record holding an escalation certifies less. A
driver that splits on a live escalation subdivides a box this query had
decided.

## A direction

The meeting's readings are superseded once the closest crossing is
decided short of it (`k_stats::splice_superseded`). That needs the
meetings read under frames the path can splice after it has ordered
them, so it is the shared walk's change, not one door's.
