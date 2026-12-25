---
id: reauthor-drops-the-sketch-plane-coordinate-of-segments-and-struts
kind: issue
title: The re-authors drop a placed sketch segment's out-of-plane coordinate without a decide
status: open
opened: 2026-10-01
priority: P3
cost: E
---


## What

Two re-authors pull a moved endpoint back through a sketch placement and
drop its `z`, the distance off the sketch plane, without a decide:

- the `PlacedSegment` arm of `reauthor` (`crates/topo/src/offset_axial.rs`,
  the `flat` closure);
- `move_mapped_endpoint` (`crates/topo/src/replace_face.rs`), lines only.

The other arms of `reauthor` decide it (a revolved point's plane, and
since then an extruded point's rise). The attach layer re-certifies the
declaration against the carrier, so a corner off the plane refuses there
loudly and does not land wrong, but the refusal cannot say which end left
the plane. No door-built operand is known to reach it. Found by #3626's
sweep.

## Fix shape

Decide `q.z` at each pulled-back end (a named predicate, also run at
`T = Interval`), and refuse typed, naming the end, as the extruded arm
does.

## Done

`reauthor` (now in `crates/topo/src/offset_restate.rs`) decides both ends'
distance off a segment's sketch plane (`OffsetRestateRead::ReauthorSegmentStart`,
`ReauthorSegmentEnd`) and refuses naming the end. `move_mapped_endpoint` is gone:
the per-chart door draws by `reauthor`. The row is
`offset_restate::reauthor_rows::a_segment_re_authors_between_its_moved_ends`.
