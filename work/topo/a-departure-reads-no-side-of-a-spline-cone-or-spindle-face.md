---
id: a-departure-reads-no-side-of-a-spline-cone-or-spindle-face
kind: issue
title: An edge's departure reads nothing against a spline, cone or spindle face, so an edge lying in one with no glue is read by its direction
status: closed
opened: 2026-12-24
priority: P1
cost: M
branch: topo/departure-every-kind
closed: 2026-12-26
---

## What

Where an edge goes past a vertex it shares with a face is its departure
(`geom_brep::curve_face::carrier_distance::departure`). It rests on a
distance to the face's surface, and `carrier_distance::reach` has none for
a cone, a spindle sheet or a spline: `departure` answers `Unread` there.

So an edge that lies in such a face, with no glue that says so, is not
read `On` for lying there (`crates/topo/README.md`, "An edge that lies in
the surface is on it"). `boolean::sectors::side_read` reads its direction
against the tangent plane instead, charged for the face's curvature, which
refuses, or ties and descends. Against a spline face the descent has no
certified bend and answers `On` with nothing shown
(`work/topo/a-corner-bound-tied-against-a-spline-face-reads-on-with-no-bend-shown.md`).

## Done when

The departure reads a side, or `On`, against a cone, a spindle sheet and a
spline, or the rule names the kinds it does not hold for and why.
