---
id: a-thread-is-seldom-cut-at-a-loose-tolerance
kind: issue
title: A fine thread's flanks, or any thread's at a loose tolerance, are not cut by a cylinder
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: finethread/bend-at-a-point
---

A cylinder between root and crest cuts a thread's flanks where the pitch
squared over the radius is more than about 4e4 times the tolerance, and
refuses below that. At the default 1e-9 every ISO coarse and fine size tried
from M2 to M30 is cut, and a pitch of 0.5 mm is up to a diameter of 12 mm but
not from 14 mm, and one of 0.75 mm up to 20 mm but not at 30 mm. A flank falls
to the root over a third of a turn, so the finer the thread, the smaller the
angle at which its end's edge meets the cylinder. The way through is a tighter
tolerance.

At a tolerance of 1e-7 a cylinder about an M6 x 1 thread's axis, between root
and crest, does not cut its flanks: of 40 random booleans of 1 to 3 turns, the
26 that cut a flank all refused, and so did all of 25 at 1e-6. They refuse as
undecided, nearly always `BooleanDecision::PierceCurvature` ("whether an edge
leaves a curved face steeply enough against its bend"), with an enclosure from
about 2e-7 up to infinity. Cuts square to the axis mostly refuse at 1e-6 too: 3
of 25 were made. At 1e-8, 39 of 40 were made. The other 14 were made at 1e-7, and right: shanks wider than the
crest, and shanks that only touch the thread's end, none of which needs a
column.

At 20 turns, a radius of 2.8 mm and 1e-7, a die, a bore and a shank that
reaches down into the thread all refuse so.

The likely cause, which has not been traced: a wall's bend is bounded over a
stretch of it and charged over a reach that grows with the tolerance, until the
charge is as large as the side that is read. A screw's wall has a bend that its screw and
its section state at a point.

A shank as wide as the crest, on the thread's end, is not joined at 1e-7 or
looser, on any size tried, and is at 1e-9 and at 1.37e-12. It refuses as
`BooleanDecision::ScrewStand`, or as `PierceCurvature` at a pitch of 0.5 mm:
beside the crest a flank's fit is off its screw by more than such a tolerance.

**A plane or a tool's end near a vertex of the crest's or the root's edge is
refused**, where a thread of fits alone was cut. The edge is cut every half
turn, and each cut leaves vertices at one height. A face within ten tolerances
of that height is refused (`Coincide::ThreadVertexOnFace`), with how far to
move it, unless it is on the vertex to within the tolerance along the edge. At
1e-9 that is 10 nm either way, and none of the heights below comes so near. At
1e-6 it is 10 microns, and these shares of the heights are refused, from either
end of the thread:

| pitch, mm | steps of 0.1 mm | steps of 0.05 mm | `k/n` of a turn, `n` to 24 |
|---|---|---|---|
| 0.25 | 0 % | 0 % | 17 % |
| 0.35 | 14 % | 14 % | 14 % |
| 0.45 | 11 % | 11 % | 12 % |
| 0.5 | 0 % | 0 % | 11 % |
| 0.7 | 0 % | 0 % | 8 % |
| 0.8 | 0 % | 0 % | 7 % |
| 1.0 | 0 % | 10 % | 7 % |
| 1.25 | 0 % | 0 % | 6 % |
| 1.5 | 0 % | 0 % | 5 % |
| 1.75 | 3 % | 3 % | 4 % |
| 2.0 | 10 % | 5 % | 3 % |
| 3.0 | 0 % | 3 % | 3 % |

Of heights with no pattern to them, about 21 microns in each half pitch are
refused, 4 % at 1 mm. What gives them back is an edge with no vertices to cut
it, `work/newverbs/a-helix-edge-is-stated-as-a-helix.md`.

## Done when

A plane at any height cuts a thread at 1e-6, and the cuts of
`crates/sweep/tests/screw_walls_turned_and_bored.rs` are made at 1e-7, or the
refusal names a tolerance at which they are.
