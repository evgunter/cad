---
id: a-cut-within-a-thousand-epsilon-of-a-cones-axis-runs-the-meeting-walk-out
kind: issue
title: A plane parallel to a cone's axis and within about a thousand times ε of it builds a body whose census the curve walk cannot read
status: closed
opened: 2026-12-24
closed: 2027-01-02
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

## Closed

The three rows read, and no change was made for them here: the cure came to
main between 2026-12-24 and 2026-12-26, with other work, and was not isolated.
It is not PR 11002, which merged later: they read before it, and read with its
found-meeting answer switched off.

Six runs a pose (three ops, both orders), by how many tier 3' reads, as placed
and turned and moved:

| ε | cone | `d` | at the filing (`9ffe2cb49a6`) | on 2027-01-02 |
|---|---|---|---|---|
| 1e-9 | 0.1 mm | 1e-6 | 0, 0 | 6, 6 |
| 1e-9 | 1 m | 1e-6 | 0, 3 | 6, 6 |
| 1e-6 | 1 m | 1e-3 | 0, 3 | 6, 6 |
| 1e-6 | 1 m | 1e-4 | 3, refused | 6, 6 |

The nearest cut that reads both as placed and moved, of those asked on a metre
cone, is 1e-4 at ε 1e-6, 1e-6 at 1e-9 and 1e-5 at 1.37e-12. Nearer in, every
pose asked either reads or is refused by the Boolean, and none builds a body
that tier 3' cannot read: 1e-5 at ε 1e-6 is in the band, and 1e-7 moved, at
the other two, is
`a-section-turning-micrometres-from-an-apex-owes-a-tube-that-cannot-pass`.
Volumes agree with the closed form.

The table's 1e-12 line is a true reading at that ε, which the kernel then
admitted; the least it admits now is 1.37e-12.

Held by `cone_join_lane`'s four `…_beside_its_axis_is_read` rows, and by
`a_cut_near_a_cones_axis_builds_as_one_far_from_it_does`.
