---
id: region-rows-read-landings-through-a-test-only-door
kind: issue
title: The region rows read a leg's landings through a test-only door that refuses where production reads on
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## What

`region::landings` (`crates/topo/src/region.rs`, `#[cfg(test)]`) returns
the first unread meeting's fault as an error. Production does not:
`region::offer` reads `region::meetings` and places each unread meeting
along the path, where one past the closest crossing changes nothing.
About 35 calls in `ruled_region_rows.rs`, `torus_region.rs`,
`sphere_region.rs` and `sphere_region_spline_rows.rs` read the test door,
so none of them sees what production does with an unread meeting. Two
mutants of `offer` survived the suite that way (PR 9891's review): the
meeting placed without its reach, and one the leg's start straddles
passed over.
`an_unread_meeting_past_the_closest_crossing_decides_nothing` now holds
both, through `read_leg`.

## What closing it takes

`landings` gone, each row reading `meetings`. A row that expects
landings adds that nothing is unread. It is not mechanical for the rows
that expect an in-band refusal, about ten: each has to say whether the
edge gives an unread meeting, at which place and reach, or a fault of the
whole path, which the test door returns alike.
