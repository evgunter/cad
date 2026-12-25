---
id: a-question-unanswered-over-an-unread-candidate-counts-as-final
kind: issue
title: A question that ends unanswered over a candidate left unread counts as final, though a smaller box may read it
status: open
opened: 2026-12-25
priority: P2
---

By reading, not met in a run. Found in PR 10503, which has the reader door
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
  nothing that says a smaller box may help, so a leaf whose witness answers is
  refused with no cue to split.

Neither can certify a leaf wrongly. Both can refuse one that a split would
have saved.

**Where it can happen**: a search asked inside a question, whose own reading
then refuses with no margin. `ball_clear_at`
(`crates/topo/src/boolean/face_reading.rs`) under `every_cluster_off` is one
such place. No scene was looked for.

**A cure to weigh**: an attempt that ends over an unread candidate ends as
`AttemptEnd::Unsettled`, whose doc already says "a narrower box may settle it,
and there is no margin to record".

**Done** when a row holds each of the two, or an argument at the door says why
no attempt can end so.
