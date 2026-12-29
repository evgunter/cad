---
id: a-search-refuses-on-what-it-set-aside-and-keeps-its-escalations-alone
kind: issue
title: A search refuses on what it set aside, and keeps its escalations alone
status: open
opened: 2026-12-28
priority: P3
cost: M
---

`Wanting` (`geom_core::k_stats`) holds what a search set aside until its answer is known, and leaves one
escalation where the search refuses on it. It reads the escalations of the run and nothing else. A
candidate left unread (`CandidateRead::Unread`) and a question that ended on no margin
(`DoorRead::Unanswered`) go with the run, and its refusal does not say that they were there.
`LeftOpen` reads all three.

**Nothing was dropped so far.** On main at 9b4be97cf89, over the fast sets of geom-core, profile,
geom-brep, topo, sweep and editor-core (22,270 tests) and 56 slow rows of editor-core, at 1e-9: 908
pairs of a test and a call site left an escalation, and none left a candidate or a question.

**What it needs.** `Wanting::rests` hands back an `Indeterminate`, and neither of the two has a margin
to make one of. So it needs a way to leave them on the record and hand back no margin, and its callers
a word for a refusal that has none. That is why it was not done with the other readers
(`a-records-open-questions-are-worked-out-in-many-places-that-differ`).

**Who would see more**: those that ask `undecided()` or `may_settle()` of it. They are
`profile/src/seg.rs`, `geom-brep/src/edge_wedge.rs`, `topo/src/census.rs` and `topo/src/offset_derive.rs`.
By reading, none relies on not seeing the two.

**Who would not**: those that set the reading aside for good. They are both of
`curve_face/composite/walk.rs`, `spiric_convention`'s in `curve_face/pose.rs`, `certified_subdivision`'s
and the side read past a stop in `half_angle.rs`, and the culls of two edges in `topo/src/edges_apart.rs`.

**Take it up** when a search is found to refuse on one of the two.

**Done when** `Wanting` reads a run by `Recorded::left_open`, and a row that is red without it puts an
unread candidate and an unanswered question through it, each alone.
