---
id: a-span-on-the-surface-near-the-least-eps-is-certified-by-one-reading-and-not-the-other
kind: issue
title: near the least eps, a span that the end rule's run reading certifies on a surface from end to end is not certified by the within-band reader, so it still reads as a crossing or a refusal
status: open
opened: 2026-12-25
---


Filed by SPLICE's span-lies lane, 2026-12-25.

## The finding

"This stretch of the carrier is within the band of this surface" is certified twice:

- by the within-band reader (`crates/geom-brep/src/within_band.rs`, `read`), which the pose asks whether a span lies (`curve_face/pose.rs`, `lying`);
- by the end rule's run (`curve_face/carrier_distance.rs`, `run_reading`), which joins a root to an end.

Measured on random spans of a line and a circle with both ends within ε, on a cylinder, a sphere, a cone and a torus of 1 cm to 100 m (`analysis/splice/span-lies/two_certificates.rs`, 6,000 draws a run; those with an end off are left out):

| ε | spans | the reader finishes | the run is on, the reader stops at its limit | no run is read, and the reader stops | they contradict |
|---|---|---|---|---|---|
| 1e-6 | 5,734 | 5,734 | 0 | 0 | 0 |
| 1e-9 | 5,805 | 5,805 | 0 | 0 | 0 |
| 1.37e-12 | 5,915 | 5,578 | 262 | 75 | 0 |

Wherever the reader finishes it says "within", and the run, where one is read, is on. The 75 are circles on a cone, which has no run reading for them.

Of the 262, 125 are refused by the pose and the other 137 are read by the carrier's roots, as every such span was before: a crossing inside, or an end's. So near the least ε the answer for a span on the surface from end to end turns on its carrier again, which C5 says it does not. `cross::owed_ends` still holds an end by a meeting joined to both ends for this case alone.

Nothing wrong was seen to come of it: the seam, rim and bar batteries hold no wrong volume at 1.37e-12.

## What would close it

One certificate for the claim, or a second asked where the first stops: the run reading finished on every span above but a cone's circles. What it lacks is a margin for `Pose::Lies` to carry, and the reader's charge for rounding, which is what stops the reader. Then `cross::owed_ends`' hold for a meeting joined to both ends goes, but on a closed carrier.
