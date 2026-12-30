---
id: a-curved-faces-boundary-pass-builds-edge-covers-that-it-never-reads
kind: issue
title: A curved face's boundary pass builds a cover for each edge that it never reads
status: open
opened: 2026-12-29
priority: P2
cost: E
---

A point on a curved face is asked against the face's loops first
(`contain.rs`, `FaceDoor::boundary`), through
`containment::carrier_loop`, which builds each edge's cover
(`step_cover_as`). The covers are read by the planar walk alone
(`extent_from`), so a curved face's are built and dropped.

On a ball united with a donut turned a quarter they were about a fifth of
the point door's time. An embedding question builds them once per face
since it keeps the loops, so this is left for the doors that place one point:
the Boolean's and the validator's.

**Leaving them out changes an answer.** An edge with no cover (a net with
poison, an end that is no finite point) refuses the loop as
`PointInLoopError::CorruptLoop` before any point is read. So what has to be
settled first is who refuses such an edge on a curved face when the pass no
longer does.
