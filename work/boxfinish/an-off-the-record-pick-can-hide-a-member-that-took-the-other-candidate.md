---
id: an-off-the-record-pick-can-hide-a-member-that-took-the-other-candidate
kind: issue
title: k_stats::choose keeps a pick off the record, so a box can certify over a member that took the other candidate; its callers are not checked for it
status: closed
opened: 2026-12-23
closed: 2026-12-24
pr: 10884
priority: P1
cost: M
branch: boxfinish/a-pick-off-the-record-holds-for-every-member
---


`geom_core::k_stats::choose` picks between two constructions and logs
nothing, each caller with a ledger row in
`docs/predicate-dimension-audit.md`. The argument for it compares a box with
its *witness*: both candidates are sound, so a box and a witness that pick
differently part at worst at a later reading, and a leaf is lost.

**A certificate is about every member, and the argument does not cover
one.** Measured by the first review of PR 10113, on a pick between two lines
up to half a zero apart (the ledger's F59 in that PR): the box leaves the pick
undecided and takes the second line, and so does its witness. The two record
alike. A member at which the pick is decided takes the first line, and a later
split of its body refuses. The leaf certifies over it. The row is
`held_line_review_rows::a_box_whose_members_keep_different_lines_does_not_certify`
on `review/held-line-1` (d773585e6, never merged).

**What makes a pick safe off the record** is that its candidates are the
same to rounding wherever some member of the box could take either. F39
(`edge_join::carried_far`) is of that kind: two spellings of one parameter.
Otherwise the pick is a decision: its outcome goes on the record, and a box
that leaves it undecided escalates.

**Not checked:** which kind each of the others on main is. The callers are in
`geom-brep` (`chart_singularity.rs`, `curve_pair/pose.rs`,
`curve_pair/span.rs`, `curve_pair/walk.rs`, `intersect/conic_arc.rs`,
`ssi/march.rs`), `geom` (`curves/on_carrier.rs`), `profile` (`seg.rs`) and
`topo` (`one_record.rs`). A search's pick, of where to halve or where to
start, may be a third kind: its candidates differ, and what must hold is that
every answer reached from either is a bound for every member.

**What done is.** `choose`'s doc states the condition, each ledger row says
why its pick meets it, and one that does not is a decision.

**Done.** `choose` is gone: `k_stats::respell` and `k_stats::steer` stand in
its place, `k_stats::Pick` states the condition, each ledger row names its
kind, and `flagged_census` checks the two against each other. One pick is
known not to meet the condition and has its own row,
`a-tie-between-two-feet-hands-on-one-branchs-parameter-with-a-reach-that-misses-the-other`.
The picks inside a `k_stats::unlogged` scope were not read:
`the-picks-made-inside-an-unlogged-scope-are-not-checked-for-a-member-that-took-the-other`.
