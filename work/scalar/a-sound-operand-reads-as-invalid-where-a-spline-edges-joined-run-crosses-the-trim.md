---
id: a-sound-operand-reads-as-invalid-where-a-spline-edges-joined-run-crosses-the-trim
kind: issue
title: A solid with a straight cubic edge just over a trim edge refuses as InvalidInput, a fault of the operand, where the operand is sound
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P2
cost: E
pr: 10084
---


Found by the trim-side unit (PR 9799), putting the example of PR 8145
through the public Boolean.

**What is wrong.** `reduce::spline_verdict`
(`crates/topo/src/boolean/reduce.rs`) maps every
`MeetFault::Unsupported` pose to `BooleanError::InvalidInput`, naming the
face's operand. One such pose is `face_reading::RUN_ACROSS_THE_TRIM`: a span
end's meeting by a run that the face may hold past the end's stretch, whose
side of the trim is not read. The operand is sound, and the caller is told to
mend it. The plane and curved lanes refuse the same reading as their own
typed frontiers.

**Measured** at ε 1e-9 through `topo::union`, `subtract` and `intersect`: a
triangular prism whose two long edges, straight cubics, cross a brick's face
at a sine `s`, passing `over` zero bands from the brick's upright edge.
Twelve cases for each entry (two slopes, two sides, three operations).

| `s` | over | main `7c533224af` | PR 9799 |
|---|---|---|---|
| 1e-2, 1e-3 | −0.5 | builds | builds |
| 1e-3 | 0.1, 0.5, 0.9 | `Escalated` | builds |
| 1e-2 | 0.5, 0.9 | `Escalated` | builds |
| 1e-2 | 0.1 | `Escalated` | **`InvalidInput`** |
| 1e-4 | −0.5, 0.1, 0.5, 0.9 | `Escalated` | **`InvalidInput`** |

So 60 cases main refuses with the margin it read now refuse with a wrong
cause, all in `RUN_ACROSS_THE_TRIM`'s words. The edge is split at the trim,
and a fragment that starts there is joined to its root by a run
`face_reading::walk_joined` does not read.

**Which reading refused** (traced at ε 1e-9). Both sources, and neither is a
reading the kernel lacks:

- The 12 at 1e-2 come from `Toward::Unproved`: the run was read, and the
  placement of its foot against the trim fell in band (9.4e-9 m from a corner).
  The stretch reading dropped that margin.
- The 48 at 1e-4 come from `RunOutcome::Held`: the root's bracket runs out to
  the band's escalation, so part of the run is neither on the face nor clear of
  it, and the walk ends at its floor.

**Closed by** the stretch reading carrying its own why by type
(`stretch_reading`, module docs). The 12 are `Escalated` with their margin, the
48 `SplineCrossingUnsettled` at the walk's floor, and only a face whose own
frame or meter does not read (`MeetFault::SurfaceUnread`) is an operand's
`InvalidInput`. The 60 still refuse.
