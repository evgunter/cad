---
id: main-red-three-topo-rows-read-other-clearance-verdicts-than-they-pin
kind: issue
title: Main red: three topo rows pin decisions on the record that main no longer leaves there
status: open
opened: 2026-12-25
priority: P1
---

Three rows of `topo`'s `all` target fail alone at the default ε on main
`7a17dacb6`, each on the decisions a call leaves on the record:

| Row | Reads | Pins |
|---|---|---|
| `a_gap_in_band_is_not_shown_apart::a_post_in_band_of_its_holes_wall_is_not_shown_apart` (`:69`) | `([], 0)` | `([Positive, Positive], 0)`, a post 20 ε off its hole's wall |
| `glue_where_faces_meet::caps_that_no_direction_parts_are_read_by_their_boundaries` (`:115`) | `[]` | `[Positive, Positive]`, a post in a U |
| `a_turned_side_leaves_another_record::members_that_answer_differently_hold_different_records` (`:103`) | `[Zero]` | `[]`, a point on the boundary |

Not bisected. The first two pin that a pair read clear leaves its reading; the
merge of "a pair read apart leaves no record" (`84558de15`) may have settled
that otherwise. The third is not looked into, and may have another cause.

**Owed.** For each, whether the record or the row is wrong. No answer of a
Boolean was seen to change.
