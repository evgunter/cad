---
id: a-recorded-line-confirmed-on-one-run-forgets-another-that-a-box-leaves-unread
kind: issue
title: A recorded line confirmed on one run in a curved face forgets another run that a box leaves unread
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**By reading, and not drawn** (found while mending PR 11310's review).
`census::confirm_line_in_curved_face` (`crates/topo/src/census.rs`) reads the runs of
a recorded line edge inside a curved face through `runs_in_curved_face` with `all`
off: a run found inside answers past one left unread, and the refusal of the other
is dropped. It then asks each end of each run found to be backed by a record, and
the sides along it.

So where a box finds one run and leaves another undecided, a member that is inside
along the other has two more ends to back, and may refuse where one is unbacked,
or on its sides. The box confirms the record with nothing on it. It is the hole
that `wall_comes_back` had, with `line_runs_through_faces` as the callee of both.

`line_runs_through_faces` now calls its `unread` for such a run too, so the caller
can note it. At a number nothing should change: a run in band beside one that
answers is passed by today, on purpose.

Done when a draw of a face with two runs, one of them turning over the box, shows
no box that finishes clean over a member that refuses, or the open run stays on the
record.
