---
id: main-red-a-point-on-a-notched-prisms-face-leaves-a-side-on-its-record
kind: issue
title: Main red: a point on a notched prism's face leaves a side on its record
status: open
opened: 2026-12-25
---

`topo::all a_turned_side_leaves_another_record::members_that_answer_differently_hold_different_records`
(`crates/topo/tests/a_turned_side_leaves_another_record.rs:103`) fails on
main `2453a5c3d31`, at the default ε:

```
assertion `left == right` failed: [0.5, 0.5, 0.0]
  left: [Zero]
 right: []
```

The point is on the prism's floor. The row wants an `OnBoundary` answer to
leave no `topo::SolidPointRead::Read` verdict, and one `Zero` is there. Not
looked into: either the reader should not record it, or the row is stale.
Found by PERF's lane of `an-operations-other-searches-box-every-face-again`,
which fails it with the same text.
