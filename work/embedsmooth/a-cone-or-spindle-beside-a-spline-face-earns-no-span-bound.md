---
id: a-cone-or-spindle-beside-a-spline-face-earns-no-span-bound
kind: issue
title: An edge between a cone or a spindle and a spline face never earns a class: the span bound has no turn for those kinds
status: open
opened: 2026-12-15
priority: P3
cost: E
---


## What

The span bound that lets a crease beside a spline face stand
(`WedgeWalk::covers`, `crates/geom-brep/src/edge_wedge.rs`) needs both
faces' normal turn over each span. An analytic face's is
`implicit_turn`'s, its least principal radius along the carrier
(`implicit::min_radius_of_curvature`), and it answers `None` for a cone,
whose curvature has no bound near its apex, and a spindle, whose sheets
bend without bound at their apexes. So an edge between a cone or a
spindle and a spline face never earns a class: it escalates at
`WedgeRung::Span`, unread, and check 4 leaves it `Unmarked`. C7
(`crates/geom-brep/README.md`) promises such an edge is classed as one
beside an analytic face is.

## Owed

A cone's turn over a span clear of its apex: its curvature at a point is
`cos α/ρ`, so over the carrier's points the least radial distance `ρ` the
span keeps from the axis bounds it. A spindle's likewise over a span
clear of its apex points. Neither is built until an edge reaches it; the
cost is a census row that reaches one.
