---
id: a-turn-between-the-stations-of-a-long-rim-stands-unmarked
kind: issue
title: Main passes an elbow whose rim turns from convex to concave between two stations, and a longer rim has them farther apart
status: open
opened: 2026-12-25
priority: P1
cost: M
---


**Main has this hole today**, at tilt 0.3 in the table below: a body that
should be refused passes at rest.

Found on `lathe/loft-exact-wall`, where a lofted arc became one wall and so
its rim one edge.

The unit circle as two half turns, vertices at 45° and 225°, lofted at
v-degree 1 to its copy turned 0.4 rad about an axis through `(1 + d, 0)`
tilted out of the plane. Along the bottom rim the wall leaves the cap convex,
then concave, over the stretch beside the axis. Computed in numpy from the
two circles, with `d` at 300 ε:

| Tilt | The crease turns over | Least `(n_cap × n_wall)·τ` there | Tier 3, rim cut in quarters | Tier 3, rim whole |
|---|---|---|---|---|
| 0.3 | 0.12 rad | −0.19 | unmarked, builds | unmarked, builds |
| 0.6 | 0.23 rad | −0.16 | `MixedDihedral` | unmarked, builds |
| 1.0 | 0.34 rad | −0.11 | `MixedDihedral` | unmarked, builds |

So the edge turns at all three, and what tier 3 says follows how many
stations fall in the stretch. The stations are a count for each edge, and an
edge that they do not settle stands unmarked, with no finding. The stretch
that the stations miss is what
`a-spline-faces-smooth-edge-walk-carries-no-drift-bound` left as unmarked.
The contact reader (`geom_brep`'s README, C7) reads a rim whole where it can
and finds such a turn on the tilted D.

Pinned by
`a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`).

**Not looked at:** why the contact reader does not settle these three.

**With PR 10888** (`loftmatch/turning-seam-build`) merged into that branch,
in a scratch merge on 2026-12-25, all three end the rim where the crease
turns and build, with ten edges in place of six. That is the loft's door. A
rim that another door lays is still read at its stations alone.
