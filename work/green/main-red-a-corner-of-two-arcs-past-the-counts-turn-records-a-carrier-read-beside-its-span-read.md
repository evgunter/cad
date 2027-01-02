---
id: main-red-a-corner-of-two-arcs-past-the-counts-turn-records-a-carrier-read-beside-its-span-read
kind: issue
title: Main red: a corner of two arcs undecided past the count's turn leaves a carrier read on the record beside the span read the row allows
status: closed
closed: 2026-12-26
pr: 11707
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

## Closed (GREEN, lane C, PR 11707)

**ATTEMPTS PR 11234 turned it** (merge `bdfaeda574d`, a one-sided test says whether its longer road
finds the same). First-parent bisect from nightly `8ac85a28f17`, where the row passes: green at the
merge's first parent `1d471930c63`, red at the merge. On main `586a3724ca6` it reads the same at
1e-9, 1e-6 and 1.37e-12. Since PR 11234, `read_steps` drops a carrier's reading only for an answer
that the span's own walk or its ends give. Pinned red at every ε row on that reading, held by
`attempts/the-corner-past-the-counts-turn-keeps-a-carrier-read-since-pr-11234` (P2), which asks
ATTEMPTS whether the read belongs.
