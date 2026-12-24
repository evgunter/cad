---
id: two-curved-edges-in-no-common-plane-have-no-side
kind: issue
title: Two fitted curves, or two steep cuts that touch, on a curved face have no side
status: open
opened: 2026-12-23
---


`edge_side` (`crates/geom-brep/src/claim/edge.rs`) reads two edges in one
plane by a walk, and on a curved face by a wall through one of them: a
line's and a circle's, and an ellipse's, which is the plane it lies in.
What is left, where the two leave within 60° of each other and leave the
plane square to the face's normal by more than the band's zero, refuses
unread. A corner of 60° or more reads `EdgeSide::Apart` and is not
affected. Two edges of a curved face leave that plane by about `L²/(2R)`,
`L` the longer's length and `R` the face's radius: past 1e-9 m on a face
of 1 m radius from 45 µm on.

- **A fitted section curve against a second one**, on any curved face
  (`Unread::NoCommonPlane`).
- **One fitted section curve stated twice, once each way**, on any curved
  face: the two are one edge, as where two bodies share a face whose rim is
  such a curve and store it in opposite directions. Any length past the
  45 µm above meets it. Stated twice the same way it reads together.
- **Two oblique cuts of a shaft, both steeper than 60°, that touch each
  other at the point** (`Unread::Wall`): each cut's plane meets the shaft's
  face at under 30° there. A shaft pointed by two cuts leaning opposite
  ways whose ridge line touches the shaft at one point is one. Of 4,044
  pairs of cuts tilted by 0° to 82° at six azimuths, over lengths of 0.05
  to 2 radii, these 90 refuse and the rest read their side. An ellipse
  against a fitted curve is as the first of these where the cut is that
  steep.
- **Two ellipses that run together over a part and are not stated alike**:
  an ellipse's plane bounds a side and no distance, so they do not read
  together.

What would answer them: for two splines, the walk in the face's own chart;
for steep cuts, the same.
