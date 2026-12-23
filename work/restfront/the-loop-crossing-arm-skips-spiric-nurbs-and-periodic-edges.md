---
id: the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges
kind: issue
title: tier 3's self-meeting arm skips a planar loop's spiric, NURBS and periodic edges, and every curved face's loops
status: open
opened: 2026-12-22
priority: P2
cost: M
refs: [tier3-never-checks-a-planar-loop-is-simple, validate-tier3-curved-boundary-containment]
---

What tier 3's self-meeting arm (`crates/topo/src/loop_crossing.rs`,
called from check 9's face loop in `crates/topo/src/validate.rs`,
`loop_crossing_errors`) leaves unread. DESIGN `[topology.tiers]`, "one
region per face", states the rule for every face.

- **Spiric, NURBS and periodic edges of a planar face.** The arm reads
  every two edges of a loop through `geom_brep::curve_pair::meet`, but
  only where both carriers are a `Line`, `Circle` or `Ellipse`. For the
  other kinds the reader's table (`geom_brep::curve_pair::method`)
  answers `Method::Walk`, whose cost no closed form bounds, and the arm
  runs on every planar face of every validated body. So a planar loop
  that crosses or touches itself along a spline profile edge or a torus
  section's spiric edge passes tier 3 with nothing handed to the gate.
  Every extruded spline profile has two such caps, each read as if its
  spline edges met nothing, against DESIGN's "Tier 3 never passes as
  apart two parts of the boundary it cannot read": hence P2.
- **Faces on curved surfaces.** The arm runs on planes alone.
  `validate-tier3-curved-boundary-containment` named that half and is
  closed (PR 6163, the region arm), which reads a loop's side and not
  whether it meets itself away from a shared vertex.

What would close it: for the first, the same `meet` behind a cost bound
(only pairs whose boxes meet, or a cap on the walk's pieces that
escalates past it), and a departure read off a NURBS end, since the
sector reading has none (`SelfMeetingUnread::Unsided`). For the second,
the sector reading about the surface's normal at the meeting, which the
corner arm already does at a pinch. A row for each: a planar sheet whose
NURBS edge passes through one of its own vertices, and a cylinder wall
whose loop does.
