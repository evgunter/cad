---
id: two-rim-circles-tangent-in-two-planes-are-not-read-meeting
kind: issue
title: Two rim circles that touch at one tangent point in two different planes are not read meeting, so a record of the touch refuses EdgeMeetingUnread
status: open
opened: 2026-12-23
priority: P2
refs: [a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body]
---

## Finding

Read by a probe on `embedgate/tangent-tie`, at the default ε, not kept as a
test. The unit drum (`test_support_fixtures::seamless_drum`, `z ∈ [0, 1]`)
and a second drum of radius `r` whose lower rim touches the first's top rim
at `(0, −1, 1)` from outside, turned about the line `(t, −1, 1)` they are
both tangent to: the two rims meet at that point alone, inside both, in two
planes.

A decided record of the two rims reads `UnreadTie::EdgeMeetingUnread`
(`census::ties::meeting_of`, off `census::edges_meet`) at each of
`(turn, r)` = (45°, 0.05), (45°, 0.4), (45°, 1), (45°, 1.7), (20°, 1) and
(70°, 1). With no turn, the two rims in one plane, the same record ties, and
the two part by the sum of their curvatures.

Not traced: which reading of the curved lane (`census::curved::interior_meetings`)
declines the pair, and whether the boolean's door, which decides a touch by
the same reading, builds such a union at all. Where it does not, no record
of one reaches the gate and only the door is owed the reading. None of the
landing census's 15 tangent tests has this shape: their circles share a
plane.
