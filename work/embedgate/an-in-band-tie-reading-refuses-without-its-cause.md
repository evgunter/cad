---
id: an-in-band-tie-reading-refuses-without-its-cause
kind: issue
title: Three tie readings refuse an in-band decision as an unread tie, without the decision or its margin
status: open
opened: 2026-12-23
priority: P3
cost: C
---


Three readings in `crates/topo/src/census/ties.rs` take a decision that can
land in band, and hand on only an `UnreadTie` where it does. The body still
refuses, so nothing unsound passes, but the refusal says neither which
decision escalated nor by how much:

- `end_to_end`: the findings of `ee_meeting` and of
  `curved::interiors_meeting` are collected and dropped, as
  `EdgeMeetingUnread`;
- `meeting_of`: `EdgesUnread::Finding` carries the finding, and it is
  dropped, as `EdgeMeetingUnread`;
- `crosses_at_first_order`: an in-band `CensusRead::EdgesMeetingTransversal`
  reads as `None`, and refuses `EdgeMeetingTangent` as a decided tangency
  does.

The order of a slit and a span (`lie_beside`) and a slit's ends
(`one_overlap`) report the decision itself, as `CensusEscalated` among the
reading's sides. The same serves here, or
`RecordUnread` could carry the finding. Found in the review of PR 10233.
