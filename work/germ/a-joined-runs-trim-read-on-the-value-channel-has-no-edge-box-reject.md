---
id: a-joined-runs-trim-read-on-the-value-channel-has-no-edge-box-reject
kind: issue
title: A joined run's trim read on the value channel lost the edge-box quick reject: clear can read not clear, each boundary edge adds a certified() error path, and an f64 joined end can split
status: closed
opened: 2026-12-02
closed: 2026-12-03
---


## Finding

Filed by GERM's lane `germ/u4d-spline-arms` (PR 8019), at review.

A joined meeting's run (`OnSpan::Joined { run, .. }`) is on the value
channel, because its far end may be a searched root. So
`run_clear_of_boundary` (`crates/topo/src/boolean/face_reading.rs:715`)
reads the trim there. It reads each boundary edge by its arc's distance
floor alone (`carrier_touch::arc_clear_of_ball`) on the edge's carrier
lowered by `value_view` (`face_reading.rs:734`).

On main, the run read at `T` and went through `edge_clear_of_ball`
(`crates/topo/src/boolean/carrier_touch.rs:40`). That function first
rejects an edge whose box is clear of the ball, and it needs `Bounds`.
`Bounds` on `T::Value` would have to be named at every caller of the
face reading, so the quick reject is gone. That has three consequences:

- **Clear can read not clear.** An edge whose box is clear of the ball
  but whose arc floor is not decided clear now answers "not clear".
  Then the run's root reads at its own place. A refusal follows where
  several roots join the end (`OwnPlace::Several`), or where the root's
  window does not read off the face.
- **A new error path for each boundary edge.** `certified(...)?`
  (`face_reading.rs:735`) can refuse each edge's certified curve, which
  the box check never asked for.
- **An f64 joined end can now split.** Where "clear" turns to "not
  clear", a single joined root that reads strictly inside the span is
  `JoinedRead::Inside`. The reader stores it and splits there, where
  main read the end vertex's placement.

Every row in 7920's suite passes on this branch.

**Checked (wrongly, as filed):** that `Margin` has no op that widens a
value-channel bound by an f64 allowance. It has one: `Margin::less(f64)`,
and `joined_on_face` already carries `Bounds`, so `boxes::edge_box` is
read there (R2 at review, N1).

**What it needs:** either `Bounds` for `T::Value` within the face
reading, or a value-channel box (`Bounds` implemented for each scalar's
`Value`) so the quick reject is restored. Then a row where only the box
clears.

## Resolved

Same PR (8019). `run_clear_of_boundary` takes the edges' padded boxes
from `joined_on_face` and decides each of the ball's six sides against
an edge's box on the value channel (`Margin::of(gap).less(bound + pad)`,
`bool_touch_run_box_apart`) before it reads the edge's certified curve.
That restores main's quick reject, so none of the three consequences
above stands. Row:
`face_reading_rows::a_run_whose_ball_is_off_an_edges_box_is_clear_without_its_arc`;
with the reject removed, it goes red.
