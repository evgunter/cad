---
id: a-sound-operand-reads-as-invalid-where-a-spline-edges-joined-run-crosses-the-trim
kind: issue
title: A solid with a straight cubic edge just over a trim edge refuses as InvalidInput, a fault of the operand, where the operand is sound
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Found by the trim-side unit (PR 9799), putting the example of PR 8145
through the public Boolean.

**What is wrong.** `reduce::spline_verdict`
(`crates/topo/src/boolean/reduce.rs`) maps a `MeetFault::Unsupported` pose to
`BooleanError::InvalidInput`, naming the face's operand. One such pose is
`face_reading::RUN_PAST_THE_BOUNDARY`: an end's meeting by a run that the
face's boundary cuts, a reading the kernel does not have yet. The operand is
sound, and the caller is told to mend it. The plane and curved lanes refuse
the same reading as their own typed frontiers.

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
cause. The edge is split at the trim, and a fragment that starts there is
joined to its root by a run the trim edge cuts (`face_reading::walk_joined`).

**What would close it.** The words: map the pose to the spline lane's own
refusal, as an unread crossing. Building the bodies is another matter, and is
`work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md`'s
open question.
