---
id: a-question-unanswered-over-an-unread-candidate-counts-as-final
kind: issue
title: A question that ends unanswered over a candidate left unread counts as final, though a smaller box may read it
status: open
opened: 2026-12-25
priority: P2
---

By reading, and met in no run (below). Found in PR 10503, which has the reader door
(`k_stats::read_in_turn_with`) hand on, beside an **answer**, the name of a
candidate that a search inside the attempt left `Unread` with no margin. An
attempt that **ends without an answer** still drops that name, and two things
follow:

- **Every attempt ends, one of them on a margin.** An attempt that ended
  `AttemptEnd::Unread` with no escalation counts as final (`(true, true)`: no
  tolerance and no box moves it). A candidate left unread over a box can be one
  that a smaller box reads. So where the margin beside it is a terminal sliver,
  the question's escalation is one too, and the driver refuses the leaf as
  `SliverTerminal` where a split might have certified its halves.
- **No attempt left a margin.** The record holds `DoorRead::Unanswered` and
  nothing that says a smaller box may help. The drive splits a leaf that holds
  one all the same (`editor_core::drive::open_question`), so this half costs
  nothing now.

Neither can certify a leaf wrongly. Both can refuse one that a split would
have saved.

**Where it can happen**: a search asked inside a question, whose own reading
then refuses with no margin. `ball_clear_at`
(`crates/topo/src/boolean/face_reading.rs`) under `every_cluster_off` is one
such place.

**A cure to weigh**: an attempt that ends over an unread candidate ends as
`AttemptEnd::Unsettled`, whose doc already says "a narrower box may settle it,
and there is no margin to record".

**Done** when a row holds each of the two, or an argument at the door says why
no attempt can end so.

## What was run (2026-12-25)

**Nothing that was run reaches either case.** The reader door was built with two
counters, at PR 10503's `f00c72236f`: one for each `Unread` name it hands on
beside an answer, and one for each question that ends unanswered with an
attempt that left such a name and no escalation. A unit row of each counts, so
the counters work.

| Run | Unanswered over an unread name | Name beside an answer |
|---|---|---|
| fast sets: topo 6,686, sweep 3,146, editor-core 3,744 | 0 | 0, but for the door's own unit row |
| 16 driven rows of editor-core (the tilted cuts, the pocket, two bodies on one plane, the wide box, three corpus variables, `review_10503`) | 0 | 0 |
| corpus documents, each variable alone at ±1e-3, one leaf | 0 in 27 documents, 598 variables | 0 in 30 documents, 664 variables (`die` and `die_tool` cut off at 900 s) |
| lane parity and the zero-width replay, 72 rows | not run | 0 |

**Not covered**: `vessel`, `cut_cylinder` and `die_composed_tour` in either
count; `die`, `die_tool` and `reshaped_rod` in the first; the slow sets of topo
and sweep; any ε but the default. A corpus drive is one leaf, so what shows
only after a split is seen in the driven rows alone.
