---
id: a-departure-reads-no-side-of-an-elliptic-cylinder
kind: issue
title: An edge's departure reads nothing against an elliptic cylinder's face, so an edge lying in one with no glue is read by its direction
status: open
opened: 2027-01-02
priority: P1
cost: E
---


## What

`geom_brep::curve_face::carrier_distance::departure` answers `Unread` for an
elliptic cylinder, which has no one reach
(`carrier_distance::reach`). The kind's faces do have corners that a Boolean
reads (`crates/topo/src/sector_face.rs`). So an edge that lies in such a face with
no glue is not read `On` for lying there, and one that leaves it is read by its
direction at the corner, charged for the face's curvature
(`crates/topo/README.md`, "An edge that lies in the surface is on it").

BY INSPECTION, in the merge of main into PR 11599: the kind landed while that PR
gave a cone and a spline a departure.

`carrier_distance::foot` reads an elliptic cylinder, and the crossing door reads
a line, a circle and an ellipse against one. What is missing is a reach over a run
(`reach_over`), which the certificate of a stretch on the face needs, and the crossing
door for a spline edge.

## Done when

The departure reads a side, or `On`, against an elliptic cylinder, with a row for
an edge along a ruling and one for an edge that leaves to each side.
