---
id: a-decided-meeting-passes-an-open-same-by-arguments-that-no-row-holds
kind: issue
title: A decided meeting of two spans passes over an open "is this the same meeting", by three arguments that no row holds
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [two-lines-tilted-over-an-overlap-of-about-the-escalation-meet-over-a-box-where-a-member-runs]
---

`curve_pair::meet` reads whether a point is a meeting already found by its
distance from it (`MeetRead::Same`). Over a box that distance can be open: the
same meeting at one member, and another at the next. Three places in
`crates/geom-brep/src/curve_pair.rs` pass over such a reading, off the log, and
the pair can still decide. A reader that drops the log of a pair that decides
(`topo`'s ledger row F54) then hears nothing of it.

## Why each is thought to hold

By reading, and not proved:

- **`Found::keep`**: the point is decided off a span at every member, so it is
  no meeting at any, whichever meeting it is near.
- **`ring`**: the point is in the ring of one found meeting at every member, so
  it is never one more. The distance left open was to another found meeting.
- **`one_meeting_holds_one_end`**: an end whose distance from the meeting is
  open is passed. Read on the other span it is held already
  (`Found::keep`), and refuses. Decided off it, it ends no overlap.

## What is not shown

- In `ring`, **which** meeting the point stands for. A member can have it in
  the ring of the one that the box left open, which comes first in the list. The
  meeting it stands for takes its tangents (`Found::stands_for`), so whether a
  meeting is a crossing or a touch could differ. Of two lines there is one
  crossing and the rest are ends, so no such pair was made.
- In `one_meeting_holds_one_end`, that an end read on the other span is still
  held when the check runs: it is held for the meetings found up to it, and
  `first_unanswered` asks again for all of them.
- No row goes red where one of the three passes a reading that it should not.

## What was measured

Whether two lines share a run, a box against five of its members, in both
orders: 80,000 readings of the draws that the review of PR 11235 made, and
about 408,000 of 18 other families, at 1e-9, 1e-6 and 1.37e-12, over `Interval`
and `Sym<Interval>`. No box decided against a member. That compares runs, and
neither the number of the meetings nor their kind.

**The records differ there too**, though no meeting does. Where the box passes
an open distance off its log, a member decides it and records
`MeetRead::Same` Positive, which the box has nowhere. In the hunt of PR 11827's
review, at `Sym<Interval>`: two drawn pairs, each two edges near one line whose
one end is about 9.8 ε from the other's start and moves by about 0.3 ε, 20 readings
of the 88,103 of closed boxes of no run. Main has the same two pairs at 10, in
the one order that it answers. A reader that logs `meet` at a node refuses such
a leaf and never splits it (`RefusalReason::Parted`).

## Done when

Each of the three has a row that goes red without its argument, or refuses
where the argument does not hold.
