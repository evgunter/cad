---
id: a-crease-beside-an-edges-end-splits-off-a-sliver-which-refuses
kind: issue
title: import: an edge beside a creased wall, whose own printed spline has a crease just inside its end, is split into a sliver
status: open
opened: 2026-12-26
priority: P2
cost: M
---

An edge may run along a part of its spline, and the split at a crease knot
(`crates/step-import/src/knot_split.rs`, `split_edges`) cuts an edge beside a
wall whose own chart has a crease wherever a crease knot of the edge's printed
spline stands strictly inside the edge. One just inside an end leaves a sliver.
`geometry::spline_trim` reads a vertex within the band of the domain's end as
that end; nothing reads a crease so.

Between faces with no crease nothing is cut, since the build carries the edge on
a curve it makes of the faces and never on the printed spline. Two sets of files
with a crease slid beside a vertex were read there at 1e-9, as stated and at an
uncertainty of 1e-6 and 1e-5, and every one imports: 720 of a wedge between two
cylinders (from the review of PR 11562; at 1.37e-12 too), and 200 of a slot in a
bowed spline wall.

Beside a wall with a crease of its own no such file has been tried, on main or
here, so whether the sliver refuses there, and whether main reads the file, is
not known. No file of the corpus has one.

## Done when

A file with a crease slid beside the vertex of an edge on a creased wall is read
at each ε, or refuses for a reason that names the crease.
