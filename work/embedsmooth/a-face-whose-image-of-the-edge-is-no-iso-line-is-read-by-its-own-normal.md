---
id: a-face-whose-image-of-the-edge-is-no-iso-line-is-read-by-its-own-normal
kind: issue
title: A spline face whose image of the edge is no iso line of its chart is read by its own normal and not about the edge
status: open
opened: 2026-12-24
priority: P3
cost: M
---

C7 (`crates/geom-brep/README.md`) reads how two faces meet as the angle between the directions in which they leave the edge, seen along the edge's own tangent. For a spline face that direction is the chart's derivative across the row that the edge is (`EdgeOnRow::at`, `crates/geom-brep/src/contact.rs`). Where the face's image of the edge is no iso line of its chart, as where a boolean cuts across a wall (`Pcurve::Fitted` and the like), there is no such row, and the station reads the chart's own normal (`FaceJet::Chart`, `crates/geom-brep/src/dihedral.rs`).

**What it costs.** The trace on the chart strays from the edge within ε. Where it does so over a short length, its own direction leans off the edge's, and the normal read is not square to the edge. The angle that enters is the stray's slope, as on a ripple, and it is no angle between the faces. The whole-edge reader takes no such face, so only the stations and the turn bound read it.

**What would close it.** At a station, the direction across the edge is any chart direction off the image's own; with the edge's tangent it gives a normal square to the edge. That needs the image's derivative at the station, which a fitted image has.

**Done when** a station on a face that the edge cuts across reads the normal about the edge, with a row that ripples such an image within ε.
