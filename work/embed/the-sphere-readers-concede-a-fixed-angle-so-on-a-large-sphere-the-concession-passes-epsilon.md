---
id: the-sphere-readers-concede-a-fixed-angle-so-on-a-large-sphere-the-concession-passes-epsilon
kind: issue
title: The one-chart reading of a sphere concedes a cluster's width by its angle alone (chart_slack, 1.1e-14 rad), so on a sphere of radius above about 90 at 1e-12 it may pass a meeting wider than epsilon
status: open
opened: 2026-12-23
priority: P1
cost: M
---


## Finding

Filed by EMBEDGATE `pole-joints` (2026-12-23, PR 10055), at the
orchestrator's ask.

The one-chart reading of two faces of one sphere
(`injective::one_sphere_meets_on_shared`) conceded in the chart, by an
angle that knows neither the radius nor ε: `chart_slack`, which is
`few_ulps(2π) = 8 · 2.2e-16 · 2π = 1.12e-14` rad. The question may certify
no pair that meets off what it shares by more than ε.

**The pole, held to ε by PR 10055.** The shared-pole sliver (step 2)
conceded a meeting within `2R · 1.12e-14` of the vertex. PR 10055 ends
the band at a boundary box up to the slack short of a pole, where main did
so only by a few floats. So the bound was main's, and what reached it was
not. It therefore decides the concession in metres, by the angle where the
band really ends (`self_intersection_pole_concession`). At ε = 1e-12 the
limits are:

| a shared pole's joint, short of its latitude by | is read up to R of about |
|---|---:|
| 1 float | 1,125 |
| 2 floats | 750 |
| 4 floats | 450 |

At ε = 1e-9 each is a thousand times that. Past its limit such a joint is
in the band, as on main.

**The cluster.** Two copies of a shared meridian's row merge within the
slack of each other, and a meeting between them is read as beside the
row, however wide that is in metres. The bound, `R · 1.12e-14`, passes
ε = 1e-12 from R of about 90, and is 1.1e-11 at R = 1000. This is open.

**The session box** is 1000 in extent, so a whole ball reaches the
cluster's bound at 1e-12 and not at the default 1e-9. A small face on a
wider sphere was not looked at. R = 1e4 refuses `OutsideSessionBox`,
typed.

**What was not found is a wrong certificate on a body.** On frontiers
stated by hand there are both kinds: a disc about the pole two faces
overlap on
(`a_disc_two_faces_overlap_on_is_conceded_only_within_the_tolerance`), and
a strip between two rows of one meridian.

## Owed

- **The cluster's width taken to metres** by the record's radius and
  decided on the band, as the pole's strip is: its own width, and not the
  slack that bounds it, so that an ordinary large body is still read.
- **The slack's other readers**, `sheets` (a cell's overlap with a copy of
  its face) and `on_canonical_sheet`, and the other periodic charts: a
  cylinder's, a cone's and a torus's.
- **The reach's `few_ulps` of the parameter** (`present`'s clip and its
  touch) reads a cell 1 to 16 ulps from an edge as holding none of the
  face, which on a cylinder at `v = 1e3` drops up to 1.7e-12 m (found by a
  reviewer of PR 10076).
- A row at a radius where each bound passes ε.
