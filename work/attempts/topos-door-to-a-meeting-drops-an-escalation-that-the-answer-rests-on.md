---
id: topos-door-to-a-meeting-drops-an-escalation-that-the-answer-rests-on
kind: issue
title: topo's door to a meeting drops every escalation of one that answers, and some of them the answer rests on
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found by the member check of PR 10980 (2026-12-25), which PR 12166 and
`attempts/a-meeting-says-its-answer` replace.

`meet_or_apart_unlogged` (`crates/topo/src/census/curved.rs`, ledger row F54)
forwards a meeting's escalations only where the meeting refuses, or is asked for
the whole and left open beside a run. Where it answers they are dropped, on the
argument that the decision supersedes them. For most that holds: a piece of a
walk that did not clear, a foot not shown near. For some it does not.
`curve_pair`'s module docs, "What the record holds", names those that `meet`
leaves standing because a member may answer otherwise by them.

**The answer itself is on no record there.** `meet` records what it answered, and
this door drops that with the rest. So only what the reader makes of the answer
ties a box to its witness: the edges it splits, the contacts it lists.

## Step 1, counted (2026-12-28, on PR 10980's code at 709e3e14d1)

The door let through whole, the verdicts of the answer and every escalation, in
an experiment that was not committed, against the door as it is:

- **42 drives**: 24 of a block and a drum, 18 of lofts with spline rails. Each
  certified, refused and split alike with the door and without.
- **12 escalations stood beside an answer**, all `EdgePairPose::StandsApart`.
  None cost a leaf.

**The limits.** No cut or united loft certifies with either door, so nothing is
said of those. topo's and editor-core's reds under it were not run. The code
counted is not the one that merged.

## Owed

The count again on main once `attempts/a-meeting-says-its-answer` is in. Then
which of the three the door does: lets the answer and what it rests on through,
or has `meet` say which of its escalations the answer rests on, or has each reader
record what it took. The second would also take from `curve_face`'s log the
escalations of a spline pair's walk, which answer nothing.

**Closes when** a boxed body with a pair of edges whose members part is read by the
census as undecided, and the leaf counts of a document with a spline edge are
stated before and after.
