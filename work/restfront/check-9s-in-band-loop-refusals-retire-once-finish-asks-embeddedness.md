---
id: check-9s-in-band-loop-refusals-retire-once-finish-asks-embeddedness
kind: issue
title: check 9's in-band loop and ring refusals retire together once the embedding question runs in finish
status: open
opened: 2026-12-22
priority: P3
cost: M
refs: [tier3-never-checks-a-planar-loop-is-simple, the-at-rest-gate-certifies-embedding]
---

Tier 3's check 9 refuses three readings only because a distance is in
band, not because a crossing was found:

- two parts of one loop that share no end and stand within the band
  (`ValidationError::LoopSelfMeetingUndecided` with
  `SelfMeetingUnread::Escalated`, `crates/topo/src/loop_crossing.rs`);
- a ring within the band of its outer loop (`RingContactEscalated`);
- two rings within the band of each other (`RingPairContactEscalated`).

DESIGN `[topology.tiers]` marks the first as today's means. Whether two
parts of a boundary stand apart is the embedding question's, which reads
the same distance over the whole body. Once that question runs in
`finish` (EMBEDGATE's), the three are one duplicate of it and retire
together; retiring one alone would leave a loop and a ring under two
rules at one distance.

What stays in tier 3 is the sectors: a meeting found is still read, and
one whose sectors do not read still refuses.

`RingContactUnread`, `RingPairContactUnread` and `SelfMeetingUnread`'s own
unfinished reading are not in this list: they say that the reader found no
answer, and not that a distance is in band.
