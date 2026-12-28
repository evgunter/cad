---
id: a-cut-within-a-thousand-epsilon-of-a-cones-axis-runs-the-meeting-walk-out
kind: issue
title: A plane parallel to a cone's axis and within about a thousand times ε of it builds a body whose census the curve walk cannot read
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: cpair/cone-axis-cut
---

Filed by `shell/open-conic` (2026-12-24). A Boolean of a cone and a box
whose face is parallel to the axis, `d` off it, builds, measures to its
closed form, and passes tiers 1, 2 and 3; tier 3' answers
`CensusUnsupported { cause: Meeting(MeetUnread(Unsettled(Exhausted))) }`
on the arc's edges ("the walk ran past its piece budget"), where `d` is
within about a thousand times ε:

| ε | cone | `d` | reads |
|---|---|---|---|
| 1e-9 | 1 m | 1e-1 to 1e-5 | every op, both orders |
| 1e-9 | 0.1 mm | 1e-6 m | none of six |
| 1e-6 | 1 m | 1e-3 | none of six |
| 1e-6 | 1 m, axes aligned | 1e-4 | three of six |
| 1e-12 | 1 m | 1e-1 to 1e-3 | every op, both orders |

The walk (`crates/geom-brep/src/curve_pair/walk.rs`) reads each piece at
its own speed and curvature, so it is not the arc's length that spends the
budget. The arc turns within `d` of its vertex, and a piece is settled
where its two carriers are told apart or its tangents are: over a stretch
of some `d` the arc and the edge it shares an end with stand within a few
band widths of each other. Not measured further than that.

Beside it, by the same nearness and typed, not a bad body: at ε 1e-6 a cut
1e-5 off the axis (in the escalation band) escalates
`Coincidence(VertexOnFace)`, and at ε 1e-12 the same cut on a cone a metre
high refuses `AnalyticRung3(Tube)`.

The user's way out is to move the cut on to the axis or further off it.
P1 as a Boolean's body on a valid pose that no reader can finish.

## Done when

The table's three failing rows read, or refuse at the Boolean with the
nearness named.
