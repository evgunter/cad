---
id: main-red-a-corner-of-two-arcs-past-the-counts-turn-leaves-a-clear-on-the-record
kind: issue
title: Main red (slow set): a corner of two arcs undecided past the count's turn leaves CarrierRead::Clear on the record, where its row pins SpanRead::On alone
status: open
opened: 2026-12-26
priority: P2
cost: E
---


## Finding

`sweep::all a_corner_where_an_arc_ends_past_the_turn_is_on_no_record::a_corner_of_two_arcs_undecided_past_the_counts_turn_is_on_no_record`
fails at its record assertion: the record is `["geom::CarrierRead::Clear",
"geom_brep::SpanRead::On"]` and the row pins `["geom_brep::SpanRead::On"]`.

Found by SPLINEWALL (PR 11509) while running the slow rows near a spline
wall's collapsed side, in a cloud session at opt level 1 and the default
ε. It fails with the same text on main's own source (the main commit that
PR merged at `e629801c85b`), so it is main's. The nightly at `8ac85a28f1`
(2026-12-26 05:23 UTC) does not list it, so it is likely new since then;
no bisection was run. It is not in the per-PR set, being a slow row.

## What would settle it

Say whether the clearance read on the arc's carrier belongs on the record
there. The row's name says that it does not. The reading itself is in
`work/attempts/a-curved-edge-met-in-band-keeps-its-carriers-escalation-beside-the-answer.md`.
