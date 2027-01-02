---
id: a-question-of-several-readings-drops-what-is-left-open-on-no-margin
kind: issue
title: ask_of_several keeps the escalations of its readings alone, so what one leaves open on no margin is gone beside an answer
status: open
opened: 2026-12-30
priority: P3
cost: M
---

`k_stats::ask_of_several` (`crates/geom-core/src/k_stats.rs`) holds its readings off the record by
`Wanting::reading`, which hands back the frame's escalations and nothing else. A reading left open on
no margin is a mark (`read_candidate` with `CandidateRead::Unread`) or the word of a question that
ended unanswered (`k_stats::unanswered`), and both are dropped. Where the question then answers, the
box has nothing open, though a member may read otherwise.

**Seen** at `spline_region`, 2026-12-30: with its reading asked so, a box handed on another foot than
its members' with nothing open, because the mark of the cell that it stopped at was gone. The row
`spline_region::member_rows::a_cell_that_the_box_stops_at_stays_beside_a_foot` was red by it. That
reader asks by `k_stats::ask` and softens its own refusal.

**Its five callers on `main` are safe, by reading** (2026-12-30, at `34c96cc758`):

- `edge_nurbs.rs` (`geom-brep`) climbs bounds that each escalate, and leaves no mark.
- `ask_past_a_definite_no` in `topo`'s `census.rs` asks of two lines, whose readings are margins
  alone. Its "no" is argued to stand whatever they leave.
- `edges_apart.rs` and `whether_loops_meet` in `topo`, and `judge_pair` in `profile`, read pairs of
  curves by `geom_brep::curve_pair`. A pair refused on no margin comes back as a refusal
  (`HowEdgesMeet::Unread`, `ItselfRead::Open`, `RingOuterVerdict::Unread`, `PairRefusal`), and none of
  the three answers over one. An edge with no certified curve is passed over in silence
  (`ItselfRead::Uncertified`), which is the same at every member.

**One word can stand under an answer there**: `read_stop`'s (`curve_pair/walk.rs:1745`, `unanswered`),
where a meeting found elsewhere holds the refused pair in its ring, so that the pair of curves answers
(`first_unanswered` in `curve_pair.rs`). That a refusal in a meeting's ring is that meeting is argued
there, and a member that can lie past the ring is said open by an escalation, which the door keeps. So
the word that it drops says nothing.

**It is a trap for the next caller**, and nothing at the door says so.

**Done when** the door keeps what is open on no margin beside an answer and beside a refusal
(`rests_undecided` tells it), with a row at the door; or its doc says that it keeps escalations alone,
and what a reading with a mark is to be asked by.
