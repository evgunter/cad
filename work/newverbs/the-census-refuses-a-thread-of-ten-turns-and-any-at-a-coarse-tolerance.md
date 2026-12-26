---
id: the-census-refuses-a-thread-of-ten-turns-and-any-at-a-coarse-tolerance
kind: issue
title: The census refuses a plain thread of more than about ten turns, and one of any length at a tolerance of 1e-6
status: parked
opened: 2026-12-26
priority: P1
cost: H
blocked_on: [10374]
---


`validate_pseudomanifold` on a thread straight from the screw sweep, with
no cut. Found by both reviews of PR 10724
(`newverbs/review-cut-kqzvwt-probes`, `newverbs/review-cut-qzkvhm-probes`,
`REPORT.md` of each).

- **Long threads, ε = 1e-9.** At 11.2 turns, and on every tapped plate and
  die of 10, 20 and 40 turns: `CensusUnsupported …
  Meeting(MeetUnread(Unsettled(Exhausted)))`. It passes at 5. So it is a
  budget that the turns use up, and a screw's turns repeat: what is shown
  of one pair of neighbouring turns holds of them all.
- **ε = 1e-6**, in all 36 poses tried: `CensusEscalated`
  (`PairWalkRead::PairGap`, `MeetRead::Window`), with margins of 6 to 9 µm
  in a band of 1 to 10 µm. Which two things stand that near on a sound
  thread was not traced.

`the-self-crossing-check-reads-a-screw-wall-turn-by-turn` asks the like of
another check: read the two together before either is built.
