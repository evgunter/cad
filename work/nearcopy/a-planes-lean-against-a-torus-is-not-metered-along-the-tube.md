---
id: a-planes-lean-against-a-torus-is-not-metered-along-the-tube
kind: issue
title: A plane square to a torus's axis within the band is read as square near the tube's top, where it can meet the tube many bands from the circle
status: open
opened: 2026-12-27
priority: P2
cost: M
---

## The finding

`SectionPoseRead::PlaneTorusNormal` (`crates/geom-brep/src/intersect.rs`,
`axis_normal_reported`) decides that a plane is square to the axis by
`‖a × n‖·(R + r)`: how far the section's circles stand off the *plane*. How far
they stand from the curve where the plane meets the *tube* is that over the
sine of the angle between the two, which goes to nothing toward the tube's top
circle. So a plane that leans by less than ε over the torus and cuts just under
that circle is read as cutting two parallels, and the edge that is made on them
can stand many ε along the tube from where the bodies meet.

A spheroid did the same at its pole, and ended in `JoinDesync` ("a site lies on
no component of its section"), the words of a broken kernel. There the lean is
now metered at the wall's radius of curvature about the axis
(`SectionPoseRead::PlaneSpheroidRim`, PR 11789).

**Read in the code, not measured** on a torus.

## What would close it

The lean metered along the tube, as the spheroid's is, or the measurement that
shows no such pose is reached; with a row of cuts a few hundred ε under the top
circle, leaning by half an ε.
