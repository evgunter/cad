---
id: a-poses-uses-read-their-ends-off-the-map-not-the-joints-enclosure
kind: issue
title: A pose's uses read their chart ends off the image's map, not the joint's one enclosure: a second reading of a joint inside the certificate's door
status: open
opened: 2026-12-09
priority: P3
---


Found by review A of PR 8821 (`embedsmooth/lift-corners`, MINOR-4), by
inspection.

## Finding

The certificate's door reads a stored face's joint as one enclosure:
`clearance::boundary_of` takes each use's two chart ends as
`clearance::image_ends` over `crate::pcurves::Lift::joint_reading`, the
hull of the joint's point and of both images' values there, so the use
leaving a joint and the use arriving at it hold one reading of it
(`crates/topo/README.md`, the lift row: "a joint has one reading in the
embedding certificate").

A pose of a sphere's chart is read by another path. `injective::present_posed`
lifts each edge through `injective::posed_use`, which re-mints the
carrier's image on the posed sphere (`geom_brep::chart_pcurve_over`) and
reads it with `clearance::chart_use`. `chart_use` (`crates/topo/src/clearance.rs`,
`chart_use`, ~4623) sets `Use::image` to `[end(t0), end(t1)]`, the
image's map at the edge's span ends. It holds no lift of the loop, so
nothing there reads the meet or the neighbouring image's value. Two
uses meeting at a corner of the posed chart therefore read that joint as
two values, each its own map's end: the second reading of a joint the
README row rules out, inside the door.

No row is known to move on it. The posed charts are a sphere's, whose
rows meet at a corner only where a parallel meets a meridian, and both
are minted from the same vertex.

One reader rests on the joint's one enclosure:
`injective::joint::Behind`, which says that none of a face lies behind a
line that a cell is cut at. Where two edges read their vertex at two places,
each within `2ε` of it, a clip may drop a strip under `4ε` high and as long as
the cell, on faces made by hand (a review of PR 9588, probe `rv_holds` with
`RVPART`; `presented_face_rows` draws the same). That is inside what the joint
concedes, and no more is lost: an empty cell is claimed only from a stretch of
an edge longer than the two may lie apart (`injective::joint::Stretch`). With
each joint read as one enclosure the strip would go too. The joint that closes
a loop round a period reads two ends the same way
(`crate::pcurves::Lift::joint_reading`).

## What a fix needs

The posed loop's lift, so its uses' ends read the joint through
`Lift::joint_reading` as the stored loop's do: either a `Lift` read over
the re-minted images (they are not stored on the body, so
`Lift::read` does not reach them), or `joint_reading`'s successor
(EMBED's `JointWhole`, PR 8362) over a chain built from them. The docs of
`chart_use` and `posed_use` name the gap until then.
