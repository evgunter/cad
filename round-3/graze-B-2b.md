**Designer B, addendum to round two** (my report crossed with your three messages)

**Result.** My rule clears none of the 19 fixture loops, and none of their twins either. A's two arguments against C's (b) both hold up. The edge premise S′ holds where I tested it. The prototype is pushed: `analysis/design-fork/graze-form-B`, a0c780ad7. My recommendation is unchanged.

**1. The loop fixture** (partner's face z in [−1, 0], each line at its own ε)

| poses | outcome | time |
|---|---|---|
| 19 tangent loops | all refused, at the tangent rim (`Floor`) | 1.8 to 5.3 s |
| 19 tangent twins | all refused, the same way | 1.5 to 5.7 s |
| 3 control loops (slope 0.1) | all refused, at the loop's extremum (`Enclosed`) | 3.5 to 6.0 s |
| 3 control twins | all refused (`Enclosed`) | 1.7 to 2.3 s |

- "Refused" here means my stage declines and the pair falls to today's reading. My stage never lists a loop, and I did not rerun today's reading. By your README it then refuses the tangent cases on the cell budget in 45 to 60 s, lists the control loops and reads the control twins open.
- Times are from an opt-level 1 build with four runs at once.
- **The twins are a real limit.** The wall turns down into the face from a rim it is tangent to, so φ and its gradient both vanish along the whole rim, beside live cells. No rule about set-aside cells can clear these. It would take a second-order reading along the rim. That is a separate piece of work and should not hold this one up.

**2. A's pose 1: (b) cells carrying a loop's extremum out.** The claim holds.

- My round-two trap is this mechanism: first row 0.9 ε low, extremum over a (b) cell inside the sub-ε strip, loop running on to 13.4 ε deep where the wall turns down.
- C's rule cleared it, by my implementation. The patch condition refused it.
- I did not build A's exact pose (z = v(0.3 − u), a millimetre loop). My loop spans 0.7 of the chart in u and uses a steeper turn.

**3. A's pose 2: a sphere's face holding its top** (ε = 1e-6). The claim holds, and it applies to my rule too.

- Fixture: a flat wall whose row lies 0.9 ε under the tangent plane, 1.5 loop radii from the top, rising 50 ε over its length. It cuts the sphere in a loop of about 1.3 mm radius round the top.
- **With the top wrongly read as an end of the face, both rules clear it in one cell.**
- **With the top read as no end, neither clears it.** The sweep reports one critical point decided Zero, a touch, which goes to today's touch route.
- What would be lost is a touch inside both faces, not a deep overlap: under a cap 0.9 ε high the wall is never more than about ε inside the ball.
- **A's cure is right and I adopt it.** At-end cells are allowed only on a coordinate of the partner's own chart, at an end where the face has an edge, with the distance measured along that coordinate line. Free directions serve only cells strictly past the face. That is what my round-two "distance along the coordinate line" was reaching for, stated better.

**4. The premise S′ for a rim edge against a spline face**

- **Measured at the door** (`spline_face::isolate` then `settle`, ε = 1e-6), against a wall that is a piece of a cylinder. An arc running alongside at a clearance of 0 to 100 ε, and a line passing tangentially at the same clearances, all refuse as `Unsettled(Floor)`. An arc just past the wall's own row refuses up to 9 ε and is silent from 11 ε, which is past Kε. So it never went silent within the band.
- **Read: the shared rim itself never reaches that door.** `reduce.rs::spline_face` reads the edge against the face's boundary first. A rim along the wall's edge is recorded as `Along` and returns, with the wall's interior not asked. That could miss the same rim meeting the wall's interior elsewhere, but such a wall would touch its own edge, so it is not a valid operand (inferred).
- **What follows.** The stage's proof about closed loops does not use S′. S′ matters for touches and for loops wholly within ε of an edge. If it failed there, such a contact would go unrecorded and two bodies touching within ε would be read as apart. That would be a missing contact, not a hidden loop.
- *Not tested:* other wall shapes, other ε, spline edges, and the whole sweep on a body.

**5. Change to my round-two text.** In the C5 paragraph, replace "Where the wall is at the face's end only to within the band, it is set aside only if no part of the wall that may lie farther inside the face adjoins it, since a loop could run on from there." with:

> Where the wall is past the face's end only to within the band, it is set aside only at an end where the face has an edge, the distance read along the partner's own coordinate to that edge, and only if no part of the wall that may lie farther inside the face adjoins it, since a loop could run on from there.

**6. The branch.** `analysis/graze-form-b/README.md` lists the switches for every fixture, C's rule included (`RULEC=1`). It is not for merging. It lacks the test that each side bounds the wall's face and the coincidence guard, so a clear from it is not a proof. The repository's tests have not been run on it.

I'm available for another round.
