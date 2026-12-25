---
id: topos-door-to-a-meeting-drops-an-escalation-that-the-answer-rests-on
kind: issue
title: topo's door to a meeting drops every escalation of one that answers, and some of them the answer rests on
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by the member check of `attempts/meet-records-its-answer`
(2026-12-25). Read from the code and from `meet`'s own answers; not yet seen
in a driven leaf.

`crates/topo/src/census/curved.rs` `meet_unlogged_past` (ledger row F54)
forwards a meeting's escalations only where the meeting refuses, or is asked
for the whole and left open beside a run. Where it answers they are dropped,
on the argument that the decision supersedes them. For most of them that
holds: a piece of a walk that did not clear, a foot not shown near. For some
it does not. `curve_pair`'s module docs, "What the record holds", names those
that `meet` leaves standing because its answer turns on them.

**The one that reaches the census's question** is two lines whose overlap a box
cannot decide (`EdgePairPose::Overlap`, `curve_pair/pose.rs` `beside`). The box
answers one meeting, at an end; a member shares a run inside both spans. In a
draw of line pairs, 43,338 boxes answered with nothing left open and none
disagreed with a member. Of 8,983 that answered with something open, members
disagreed on whether the two interiors meet at 511 readings. A reader that
drops what was open takes the box's no.

A short line edge inside a long one, whose end is boxed wider than the short
one is long:
`an_overlap_that_may_hold_a_run_is_left_open` in
`crates/geom-brep/src/curve_pair/answer_rows.rs` has two such pairs.

What is owed: `meet` says which of an answer's escalations the answer rests
on, and both doors forward those and drop the rest. That would also take from
`curve_face`'s log the escalations of a spline pair's walk, which answer
nothing and are kept today, so its leaves could certify.

Done when a boxed body with such a pair is read by the census as undecided, and
the leaf counts of a document with a spline edge are stated before and after.

**The answer itself is on no record there** (the review of PR 10980). `meet`
records what it answered, and this door drops that with the rest, so only what
the reader makes of the answer ties a box to its witness: the edges it splits,
the contacts it lists. Whether the door should let the answer through, or each
of its readers record what it took, is this row's to settle too.
