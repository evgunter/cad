---
id: a-cone-wall-whose-spline-seam-leans-over-its-apex-has-no-volume
kind: issue
title: A cone wall cut at its apex refuses its volume where its spline seam runs within a few epsilon of the apex's plane
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

Found by EMBEDGATE, on the branch that has the boolean read a cone's apex on the half
its face lies on. A cone's wall with a spline seam that leaves the apex toward the
other half refuses its volume once an operation has cut it there, and the operation
then refuses `ResultInvalid`.

**The body.** The cone of `census::apex_seam_rows`: 80.2° at the half-angle, 0.1 high,
its seam within 0.4 ε of its ruling and 14.3° off it at the apex. Less a cube of side
0.03 with a corner at the apex, turned so that the cone's side crosses it. The
difference builds, and its gate answers `VolumeUncomputable`, `Escalated` at
`ConeFaceRead::Nappe`, the margin −1.64 ε. With the seam a line the same difference
builds.

**Why.** `require_cone_cap` (`crates/geom-brep/src/props/curved.rs`) asks that every
edge's heights along the axis lie on one half. A spline's are read off its control
hull, and near the apex that dips below the apex by a few ε. That is in band, so it
refuses. The face is on one half: `offset_nappe::face_nappe_reading` says so off its
corners.

**How often.** Of 750 operations drawn with that seam, 148 refuse so at ε 1e-9, and
all 148 build with the seam straight. On main they stop earlier, at the join.

By reading, no door of ours leaves such a seam: it takes an operand made through the
API's edge door. So no body that a user draws is known to meet this.

## A way to read it

Take the half from the face's corners, and charge the volume for the sliver by which
the hull passes the apex. An edge that goes decidedly past it still refuses. The pad
for a spline off its cone is its own row
([the-cone-cap-lane-charges-no-pad-for-a-fitted-edge-off-the-cone](../sectcone/the-cone-cap-lane-charges-no-pad-for-a-fitted-edge-off-the-cone.md)).
