---
id: a-gap-in-the-band-beside-a-round-wall-over-a-seat-is-not-said
kind: issue
title: Two parts at rest with an edge of one in the band of a round wall of the other, clear of its rim, report no gap in the sliver band
status: open
opened: 2026-12-29
priority: P2
cost: M
---

`[topology.census]` has a number in the sliver band between two operands of a
`⊔` reported. Beside a seat, one is not. Demonstrated by the re-read of
`atrest/seats-that-share-a-rim` (`review-probes/11556-r1/flat.py` on the branch
`review/11556-r1`).

**The scene.** A plate of 1 with a notch, its outline (-2, -2), (3, -2), (3, 2),
(g, 2), (g, -0.8), (-2, -0.8). On it, about the axis through (-1, 0), a round
foot of radius 1 with a conical bevel at 30° from its rim, so that the two rest
on each other at y < -0.8 and the bevel hangs over the notch's edge x = g.

| the notch's edge from the foot's rim | from the bevel | main | with the seat's walls read |
|---|---|---|---|
| 0.9 ε, 5.2 ε | 0.4 ε, 2.6 ε | loud | loud |
| 10.0 to 15.6 ε | 5.0 to 7.8 ε | loud | **quiet**, the seat on record |
| 20.8 ε | 10.4 ε | loud, though it is clear | quiet, as it is clear |

A foot with a flat bevel at the same places is loud at every one within the band
(9 findings at 5.0 to 7.8 ε), and quiet clear of it. All as drawn and turned, at
ε 1e-9.

**Why.** The plate's edge and the foot's rim are more than the band's escalation
apart, so no sweep over two edges has anything to say. The sweep of an edge
against a face (pass 4, `sweep_edge_face`) reads flat faces alone. And the two
walls are cleared by the seat's plane between them
(`crates/topo/src/census/seat_between.rs`), which asks for touches and not for
gaps. It is never a touch or an overlap: those have edges less than the
escalation apart, by that module's argument.

It is the same beside a cone or a ruled spline that leaves its foot at a steep
enough slope: the second re-read has it for a wall from 4.5 to 10 ε off an edge
(`probes/r2-11556/q1.py`, `q2.py` on the branch `review/11556-r2`).

No least slope of the walls cures it. At any slope short of upright, there are
places where the edge is in the band of the wall and out of the band of its rim.

**The same silence in `stands_on`, as main uses it.** The pair of the bevel and
the plate's *top* is cleared by `stands_on`, which asks for a touch away from the
record and says nothing of a gap, and the edge that is in the band of the bevel
is that top's own. So its answer has the silence too. By reading, no body is
silent for it on main: the wall on the other side of that edge is as near to the
bevel, and nothing on main clears those two. Main's two
findings of a curved face on this scene name no face, so that was not read off
them, and no scene was looked for past this one.

**What would cure it.** A sweep of an edge against a curved face, of two solids
with a seat, for the gap between them: `sweep_edge_face`'s question asked of the
faces that it leaves out. It would also let a wall that leaves the seat's plane
level be read, which `seat_between` refuses today because nothing asks an edge
against its inside.
