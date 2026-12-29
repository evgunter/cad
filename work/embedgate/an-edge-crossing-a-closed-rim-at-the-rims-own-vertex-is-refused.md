---
id: an-edge-crossing-a-closed-rim-at-the-rims-own-vertex-is-refused
kind: issue
title: An edge that crosses a closed rim at the rim's own vertex is refused, whichever record states the crossing
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## Finding

Found by a review of PR 12004. The unit drum with no seam, whose top circle has its one vertex at
azimuth 0, and a part with an edge on the ruling there, from height 0.3 to 1.4: it crosses the
circle at that vertex. The body is valid, and the ties and the sides read. It is refused with
either record of the crossing:

- **The vertex on the edge:** the confirm refuses, `UnrecordedContact { EdgeFaceOverlap }`.
  `census::read_on_boundary` names the circle as crossed there, since a closed edge holds its own
  vertex inside it, so an edge–edge record is wanted. No operation writes the vertex's record:
  the vertex has no identity of its own, and an operation records the circle's meeting
  (`Declared::at_conventional`).
- **The two edges' meeting:** the confirm passes. The question refuses, `Unsupported`, "a face
  whose rim a tie cuts where the cut does not read": the cut is at the circle's own end
  (`clearance::PointTies::cuts`).

An edge that ends at that vertex passes with either.

## Fix

The second is the one that matters. A closed rim cut at its own vertex is not cut there: the
meeting's name and the vertex's are one. Join them, or place the cut at the end. The first would
follow by naming the vertex before the edge in `read_on_boundary`, if a record of it is ever
written.
