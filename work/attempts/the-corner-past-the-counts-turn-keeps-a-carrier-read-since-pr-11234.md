---
id: the-corner-past-the-counts-turn-keeps-a-carrier-read-since-pr-11234
kind: issue
title: The corner of two arcs past the count's turn keeps a carrier read on its record since PR 11234
status: open
opened: 2026-12-26
priority: P2
cost: E
---


Filed by GREEN (lane C) from
`work/green/main-red-a-corner-of-two-arcs-past-the-counts-turn-records-a-carrier-read-beside-its-span-read.md`.

## What

`sweep`'s
`a_corner_where_an_arc_ends_past_the_turn_is_on_no_record::a_corner_of_two_arcs_undecided_past_the_counts_turn_is_on_no_record`
(`crates/sweep/tests/a_corner_where_an_arc_ends_past_the_turn_is_on_no_record.rs`) asks that the box
lens's record hold the span read alone. On main `586a3724ca6` it holds one more, at every ε row
(1e-9, 1e-6 and 1.37e-12, local), with the side still `Out`:

    left: ["geom::CarrierRead::Clear", "geom_brep::SpanRead::On"]

## Cause

**ATTEMPTS PR 11234** (merge `bdfaeda574d`, a one-sided test says whether its longer road finds the
same). A first-parent bisect over main from nightly `8ac85a28f17`, where the row passes, is green
at the merge's first parent `1d471930c63` and red at the merge. Its body says `read_steps` now
drops a carrier's reading only for an answer that the span's own walk or its ends give. So the
carrier's `Clear` that the span read rests on stays on the record here.

## Owed

Say whether the carrier's clearing is a reading this corner needs (then the row takes both names),
or one that should not be asked past the count's turn, which is what
`a-face-or-edge-a-ray-meets-past-its-counts-turn-still-sets-the-ray-aside` is about. Until then the
row is pinned red at every ε row at the reading above.
