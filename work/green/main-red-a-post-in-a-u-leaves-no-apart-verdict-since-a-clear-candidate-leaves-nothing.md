---
id: main-red-a-post-in-a-u-leaves-no-apart-verdict-since-a-clear-candidate-leaves-nothing
kind: issue
title: Main red: a glue row wants a verdict that a clear candidate no longer leaves
status: open
opened: 2026-12-25
---

`topo::all glue_where_faces_meet::caps_that_no_direction_parts_are_read_by_their_boundaries`
(`crates/topo/tests/glue_where_faces_meet.rs:115`) fails on main
`3281323fcad`, at the default ε:

```
assertion `left == right` failed: a post in a U
  left: []
 right: [Positive, Positive]
```

The row counts `topo::OneCarrierRead::Apart` verdicts of two caps on one
plane that do not meet. The likely cause, read from the code and not
tested: the glue door now reads each pair through
`geom_core::k_stats::read_candidate`, which leaves nothing of a pair found
clear (`Stand::Parted` in `crates/topo/src/boolean/glue.rs`, `eab2be65dad`),
so the row's pin is stale. Found by PERF's lane of
`an-operations-other-searches-box-every-face-again`.
