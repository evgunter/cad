---
id: which-edges-share-a-line-is-worked-out-again-for-each-offer
kind: issue
title: Which edges share a line is worked out twice, off the body for a name and off the names for an offer
status: open
opened: 2026-12-29
priority: P3
cost: M
---

From the review of PR 12238. `names/shared_lines.rs` answers one question in two
places:

- `SharedLines::read` works it out off the finished body, for the names.
- `rows_sharing` works it out again off the names in the table, for the offers
  of a refusal, reading each name through what later operations wrapped it in.

The two can come to disagree: a selection is then refused rightly, and a part is
missing from what it is offered. In the shapes that were run they agree.

**What would do**: the table records the groups of edges that share a line, as
the naming found them, and a later operation passes them on as it does the
rows. The offer then reads the group. Look first at what that costs a table that
a long run of cuts passes on.
