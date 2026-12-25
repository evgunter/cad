---
id: a-round-rim-ends-at-no-oblique-or-curved-face
kind: issue
title: blend: a blend along a round edge ends at no flat face that leaves the edge's axis, and at no curved face
status: open
opened: 2026-12-25
priority: P1
cost: H
refs: [a-round-rim-ends-at-no-mitre-and-no-patch, chamfer-ends-in-a-curved-end-face]
---

A blend along a round edge ends at a flat face that holds the edge's axis,
or at a corner with a second requested edge
(`crates/sweep/README.md`, "Where a band ends, and where it turns"). Its
other ends refuse:

- **An oblique flat face**, `UnbuiltEnd::ObliqueEndFace`: the arc of a disc
  cut by a chord off its centre, requested alone. The section of a torus
  is a spiric, which has a stored carrier where the face is parallel to
  the axis, as on every such plate. A frustum's is a conic, and has one.
- **A curved end face**, `UnbuiltEnd::CurvedEndFace`: the straight edge of
  a half-disc plate, requested alone, ends against the arc's wall. A
  cylinder band's section there is a space curve. The straight chamfer's
  share of it is `chamfer-ends-in-a-curved-end-face`. A wedge of a bored
  ball, rolled along a meridian arc, runs into its bore the same way.

At a corner whose two edges round alike, requesting both of them builds,
and neither refusal says so.
