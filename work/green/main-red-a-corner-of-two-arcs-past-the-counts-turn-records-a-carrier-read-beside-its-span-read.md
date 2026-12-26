---
id: main-red-a-corner-of-two-arcs-past-the-counts-turn-records-a-carrier-read-beside-its-span-read
kind: issue
title: Main red: a corner of two arcs undecided past the count's turn leaves a carrier read on the record beside the span read the row allows
status: open
opened: 2026-12-26
priority: P2
cost: E
---


`a_corner_where_an_arc_ends_past_the_turn_is_on_no_record::a_corner_of_two_arcs_undecided_past_the_counts_turn_is_on_no_record`
(`crates/sweep/tests/a_corner_where_an_arc_ends_past_the_turn_is_on_no_record.rs:101`) is red at
ε 1e-9 on main at `361b92a4ee9` (2026-12-26), in a process of its own as well. It was not run on a
later main.

- left: `["geom::CarrierRead::Clear", "geom_brep::SpanRead::On"]`
- right: `["geom_brep::SpanRead::On"]`

The side asked for is right (`SolidContainment::Out`, asserted just before). What differs is the
record: one undecided read more than the row allows. Nothing was traced.

Next: find the merge that turned it, then say whether the carrier's clearing is a read that the
corner needs (the row takes both names) or one that should not be asked past the count's turn, which
is what ATTEMPTS' `a-face-or-edge-a-ray-meets-past-its-counts-turn-still-sets-the-ray-aside` is about.
