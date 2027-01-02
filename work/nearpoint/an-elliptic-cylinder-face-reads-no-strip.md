---
id: an-elliptic-cylinder-face-reads-no-strip
kind: issue
title: An elliptic cylinder face whose boundary stands off its wall reads no strip, so its near and far forms part by about the stand-off times the area
status: open
opened: 2027-01-02
priority: P2
cost: M
---


## What

`[geom-brep.face-anchored.strip]` has a face read as its surface out to the feet of its stored boundary and the strip that joins the two. Neither reader of an elliptic cylinder's face takes the strip:

- The closed form (`elliptic::shape`, `crates/geom-brep/src/props/elliptic.rs:308`) uses the stored boundary's vector area for the wall's own, in its near form and its far one. That is what the round cylinder's did in `a-cylinder-face-off-its-surface-reads-no-strip`, so the two forms part by about the stand-off times the area, by where the anchor stands. This was read off the code and not measured.
- The rotational lane (`WallQ::Elliptic`, `crates/geom-brep/src/props/quad/wall.rs`) reads the region that the pcurves bound on the wall, and pads for the carriers' stand-off across the axis alone (`ChartArea::about`, `crates/topo/src/props/quad_lane.rs:598`).

It was found while the round cylinder's strip was merged with main, where the two walls share the lane's form.

## What could be reused

The elliptic wall is the round one stretched across its axis, and a stretch takes a ruled strip to a ruled strip. The stretched segments are oblique to the wall, by at most the ratio of the semi-axes. The clause lets a form read the strip of its own carrying where that is no more than 45° off the normal, so a wall whose semi-axes' ratio holds to that bound can read the round wall's strip times `a·b/R²`, and a flatter one needs its own feet.

## Done when

Both readers read the strip at `f64` and `Interval`, held against an independent reference with the boundary off the wall by up to the band, and the `slides` arm of `ChartArea::about` goes.
