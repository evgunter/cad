---
id: a-cone-wall-whose-spline-seam-leans-over-its-apex-has-no-volume
kind: issue
title: A cone wall cut at its apex refuses its volume where its spline seam runs within a few epsilon of the apex's plane
status: closed
opened: 2026-12-29
closed: 2026-12-29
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

## Closed 2026-12-29: the hull is read closer (PR 12099)

Where the hulls of a cap's edges do not decide the half, `require_cone_cap` reads each
spline again off the quarters of its knot spans, each its own hull. The gate is as it
was. The curve strays 0.4 ε, so its quarters' hulls stand in the zero, and the wall is
read on its half. An edge whose curve dips past the apex by more still refuses, in band
or as spanning (`a_spline_aslant_at_the_apex_is_held_by_its_curve_and_not_its_hull`, at
each ε). A cap that the hulls decide is not read again, so it costs nothing new.

Of the 750 operations, all 148 now build at ε 1e-9, and all 100 at 1e-6, each with the
straight seam's volume, faces and records. The half of a cone cut along that seam holds
`π r² h / 6`.

The pad for a spline off its cone is still its own row
([the-cone-cap-lane-charges-no-pad-for-a-fitted-edge-off-the-cone](../sectcone/the-cone-cap-lane-charges-no-pad-for-a-fitted-edge-off-the-cone.md)).
