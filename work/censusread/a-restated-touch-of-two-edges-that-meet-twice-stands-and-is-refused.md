---
id: a-restated-touch-of-two-edges-that-meet-twice-stands-and-is-refused
kind: issue
title: A dissolved vertex's touch on another edge is refused where the joined edge meets that edge twice
status: open
opened: 2026-12-25
priority: P3
---

Where a join takes a vertex that touched another edge into the edge it makes,
the carry hands the touch to the end that owns it
(`crates/topo/src/census.rs`, `RecordConfirm::restated`). For two edges the
owner is the end that their one meeting is at (`census/curved.rs`,
`meeting_at_an_end`). Where the two meet twice, an arc whose ends both stand
on the other edge, nothing the carry holds says which meeting the vertex was
at: a lineage names a dissolved cell by its key, and the result has no point
for it. So the record stands on the pair of edges, where it reads stale, and
the gate refuses the body.

Pinned as it is by `crates/sweep/tests/point_touch_records.rs`,
`a_touch_restated_on_an_arc_that_meets_the_edge_twice_stands`. Shown at the
carry's door alone: no operation is known to reach it.

**Done when** the carry reads the dissolved vertex's point, and hands its
touch to the end of the meeting that point is at. The Boolean's output stage
keeps those points (`BooleanBody::dissolved`); `EdgeJoin` does not.
