---
id: a-joined-runs-boundary-meeting-is-not-read-as-its-event
kind: issue
title: a joined run the face's boundary cuts between a root on the face and its end refuses: the boundary meeting's on-edge event is not read
status: open
opened: 2026-12-21
priority: P2
cost: M
design: true
---


Found by the `one-owner-of-an-end` lane (2026-12-21), making a joined root its end's in the face reading.

## What

`topo::boolean::face_reading::joined_on_face` reads an end's meeting by its run (`OnSpan::Joined`) through the face's trim, and the root is the end's (C5's end rule): it never makes a meeting at the root. Where the stretch reading finds a boundary meeting of the face on the run between a root the face holds and the end, and the end off the face (`stretch_reading::Toward::Across`), the event is that boundary meeting's: the span passes over the face's edge within the band of its carrier. The face reading has no way to place that meeting as an on-edge event (the pieces of `RunRead` carry sides, not the pass's `BoundaryMeeting`s, and a split needs a stored place through the storing door), so it refuses as unbuilt (`RUN_PAST_THE_BOUNDARY`): the plane lane's typed frontier (`CurvedPierceUnsupported`), the curved lane's `Unsettled`, the spline lane's `SplineCrossingUnsettled`.

Before, such a root was split at its own place (`JoinedRead::Inside`), which manufactured a meeting `cross` gave to the end.

## Reach (measured on the lane's branch)

- Unit rows: `reduce::end_rule_rows::a_joined_run_the_faces_boundary_reaches_refuses_typed` (a line over a sphere cap's rim), `a_joined_run_a_plane_faces_edge_cuts_near_its_far_end_refuses_typed` (a line over a brick's top edge), `the_spline_count_reads_a_joined_end_through_the_trim` and its dual (a cubic over the same edge).
- Bodies: the tilted needle of `a_corner_reads_only_its_own_sectors::an_unglued_pair_parallel_at_the_arm_refuses_on_the_arms_tilt`, `A` swept first, its far long edge in band of `B`'s top across `B`'s `60°` edge: a refusal (it was `CornerCrossing` before the line arm read `cross`).

## Where

- `crates/topo/src/boolean/face_reading.rs`: `walk_joined`, `RUN_PAST_THE_BOUNDARY`.
- `crates/topo/src/boolean/stretch_reading.rs`: `RunRead::toward_end`, the pass's meetings the walk cuts by.

## What to decide

Whether the boundary meeting between the root and the end can be handed back from the stretch reading with its member and place, and read as an on-edge event of the span (split there, `OnEdge` of that member), so the piece from it to the root reads the face again with an end on its boundary; or whether the boundary's own sweep (that edge against the other operand's faces) already owns it, in which case the end's meeting may be the end vertex's here.
