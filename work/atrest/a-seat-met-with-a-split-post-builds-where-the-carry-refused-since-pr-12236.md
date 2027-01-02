---
id: a-seat-met-with-a-split-post-builds-where-the-carry-refused-since-pr-12236
kind: issue
title: A seat met with the split post builds where the carry refused it, since PR 12236
status: open
opened: 2026-12-31
priority: P2
cost: M
---


`a_vertex_through_a_declared_seat::a_seat_met_with_a_seat_refuses_at_the_carry`
(`crates/topo/tests/a_vertex_through_a_declared_seat.rs`) has been red at every ε
since **ATREST PR 12236** ("parts that touch side by side are read whatever arc is
elsewhere in a flat face's outline", merge `c65e4f67ab7`). Bisected over main's
first-parent merges between the 12-29 and 12-30 nightlies: the merge before it
(`0e95b5b2c98`) passes, and the merge fails. Main `286141ec3fb` reads the same.

```
seat Intersect split post: refuses CarryRefused, got Ok(())
```

The row asks a meet of the seat with a tool that carries a seat of its own to
refuse `CarryRefused { refusal: Unread { record: 0, .. } }`, since the census read
no lane for one pair of its images. The PR makes the census read flat faces whose
outlines hold an arc, so that pair may now be read and the meet builds. The row
says a change either way is one it should hear of. Whether the built body carries
the seat's record soundly is not read here (the refusal belongs to
`work/seal/a-declared-wall-is-read-only-by-a-vertex-crossing-it.md`).

GREEN (lane C, round 17) pinned the row at every ε on that reading.

## Done when

The meet's result is read against the seat's record: either the row asks the
build, with its soundness checked, or the carry refuses again, and the pin comes off.
