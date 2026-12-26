---
id: main-red-three-topo-rows-read-other-clearance-verdicts-than-they-pin
kind: issue
title: Main red: three topo rows pin decisions on the record that main no longer leaves there
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-26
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

**The third row's cause** (BYPIECE, 2026-12-25; red alike on main
`6a177e8c2`). PR 10657 (merged 2026-12-24, `b4c94bf9d`; its commit
`59b914190`) keeps the boundary pass's readings off the record and logs its
answer once in their place: `Zero` on the boundary
(`crates/topo/src/solid_contain.rs`, `before_rays`). That is what ledger row
F78 (`docs/predicate-dimension-audit.md`) says it does, "so a point that
leaves a face is a turn", and
`a_boundary_answer_is_recorded_and_a_refused_pass_keeps_its_escalations` pins
it. This row was on main before that, and still expected no answer there.
The record is right and the row was wrong: it now expects `Zero`. The cause is
found by reading, not by a bisection run. The first two rows are not touched
by it and stand.

**Owed.** For each of the first two, whether the record or the row is wrong. No answer of a
Boolean was seen to change.

## Closed (2026-12-26): the rows were wrong, re-blessed after PR 10503

The third row (`members_that_answer_differently_hold_different_records`)
passes on main `e5036646f6d`: it was settled as BYPIECE says above.

The first two passed on the 12-25 nightly `977a256b551`, after PR 10267 and
PR 10725 had merged, so neither of those turned them. ATTEMPTS' PR 10503
(`a2fb4141477`, "a wide leaf is not lost to the face pairs that only its
boxes hand to a Boolean") put the glue search's pairs through
`k_stats::read_candidate`: a pair on one carrier whose faces are shown apart
is clear, so its `OneCarrierRead::Apart` verdicts leave the record, and the
parted fact is kept beside it (`GluedPair::parted`, ledger row F71). Its body
says so for `bool_glue_pairs` ("a pair shown apart is clear"). Checked locally:
both rows pass at its first parent and read `([], 0)` and `[]` at
`a2fb4141477`. So the record is right and the two rows pinned the old
record. GREEN's round 10 PR
re-blesses them: the post 20 ε off its hole's wall reads `([], 0)`, beside
the band's `([], 2)`, and the post in a U and in a hole read `[]`. No
Boolean's answer moved.
