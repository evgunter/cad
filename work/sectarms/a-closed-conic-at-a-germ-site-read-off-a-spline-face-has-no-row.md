---
id: a-closed-conic-at-a-germ-site-read-off-a-spline-face-has-no-row
kind: issue
title: sectors::closed_reach can read a closed conic off a partner's spline face (ClosedReach::Off), and no row builds a boolean that reaches it
status: open
opened: 2026-12-14
priority: P2
cost: M
---



Filed by the fix pass of PR 8993 (`sectarms/join-spline-edge-in-face`),
from its review's MINOR m3.

## What

`topo::boolean::sectors::closed_reach` reads a closed edge leaving a germ
site against each of the partner's faces around the site through
`slit::carrier_on_surface`. Since PR 8993 that reading reads a line, a
circle or an ellipse against a spline face by the chart's arm
(`slit::chart_crosses`, `geom_brep::NurbsLane::chart_meetings`). So a
closed conic edge at a germ site against a partner's spline face, which
read `Placed::Unread(SplineFace)` and refused
`GermEdgeCarrierUnsupported { closed: true }`, can now read
`Placed::Off`, and `closed_reach` answers `ClosedReach::Off`: the edge
only touches the germ at the site.

`Off` is the right answer there by the arm's contract (isolated
transverse meetings only, no piece of the span on the chart). What is
missing is a row: no test in the tree reaches `closed_reach` with a
spline face among the partner's faces, before or after the change (a
grep for `GermEdgeCarrierUnsupported` and `closed_reach` in the test
trees finds only the error's own formatting rows).

## Done when

A boolean row builds a body whose germ site has a closed conic edge
(a circle with one vertex, such as a cylinder's rim) leaving it along
the germ, tangent there to a partner's spline face, and reads it
through `ClosedReach::Off` to its volume; or the reading is shown
unreachable and the arm says so.
