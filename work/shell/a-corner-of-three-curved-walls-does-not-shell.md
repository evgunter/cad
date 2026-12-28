---
id: a-corner-of-three-curved-walls-does-not-shell
kind: issue
title: "a run with two branches that overlap each other does not shell: a corner of three curved walls has no root"
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the review of `shell/marched-moved-edge` (PR 10381).

A run of radius 10 mm with branches of radii 6 and 5 mm whose loops overlap, so
that the three walls meet in a corner. Shelled by 1 mm it refuses at that corner:
`solve_corners` (`crates/topo/src/replace_face.rs`) places a corner as a root of
one surface along an edge between two others, and the spline lane's root
(`SectionLane::root`) serves a plane alone. Each edge at the corner is a marched
section of two cylinders, and the third surface is a cylinder. Branches clear of
each other shell.

A fix roots any analytic surface along a marched carrier, through the crossing
table (`geom_brep::curve_face::cross`) that the plane's root already reads.
