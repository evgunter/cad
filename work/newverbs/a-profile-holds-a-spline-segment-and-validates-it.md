---
id: a-profile-holds-a-spline-segment-and-validates-it
kind: unit
title: A profile holds a rational spline segment and validates it, with no drawing verb for one yet
status: parked
opened: 2026-12-24
priority: P0
cost: H
parent: a-word-cannot-be-engraved-or-embossed
blocked_on: [profile-validation-reads-its-pairs-through-the-plane-instance]
---

Split from SPLINEWALL's
`a-profile-segment-is-a-rational-spline-and-the-nurbs-legs-lower-to-it`,
since a letter needs the segment and none of that unit's drawing verbs.

- `profile::Segment` and what matches on it gain the rational-spline arm,
  with a letter as its first author. A letter's loop is complete when it
  is made, so no leg, no tip and no program step is needed.
- Validation pairs a spline with a line and with a spline through the
  planar meeting reader. Whether that certifies a letter's pairs at every
  scalar is that unit's own second "Check first", and is asked here.
- Every sweep refuses the segment typed until its wall is built.

It does not wait on the ellipse segment. Whichever lands second follows
the first one's shape.

**Review: dual; letter H.**
