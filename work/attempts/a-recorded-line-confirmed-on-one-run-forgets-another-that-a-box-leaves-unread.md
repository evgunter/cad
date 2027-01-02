---
id: a-recorded-line-confirmed-on-one-run-forgets-another-that-a-box-leaves-unread
kind: issue
title: A recorded line confirmed on one run in a curved face drops the refusal of another, and its record alone holds the leaf
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by reading, while mending PR 11310's review.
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

**Drawn, 2026-12-26, and no box hides a member.** Two poses, through the whole gate:

- **The edge's end past a window**: one run on the bore's wall below the window, and
  a second above it, `top` ε long. Members refuse from 20 ε on, the second run's
  contact having no record. The boxes [12, 40], [19, 22], [19.9, 20.1] and [21, 24]
  all finish, over members that refuse, and **each leaves one reading open**
  (`SpanRead::On`), so no leaf certifies. Nor did any of ten boxes from -20 to 400
  with other records.
- **A tooth of the face's boundary coming onto the line**, which would split its run:
  at `f64` it refuses from the zero into the gap on, since a run that ends at an
  undecided window has an end that nothing backs. Its boxes built no body at `Sym`
  (the pocket's cut refuses), so they say nothing.

**What holds it is the record, and not the answer.** `runs_in_curved_face` drops the
refusal of the second run and none of what was read for it: the reading is on the
frame of the gate's question, where `wall_comes_back` took its own off.
`a_box_whose_edge_may_run_on_past_a_window_leaves_it_open` holds that.

What is left is that the box's answer is one that a member contradicts, which only
an open reading beside it says.

Done when the confirm says of a run left unread what it says of one read, or this is
judged enough and the row closes.
