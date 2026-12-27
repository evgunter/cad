---
id: a-crease-beside-an-edges-end-splits-off-a-sliver-which-refuses
kind: issue
title: import: an edge beside a spline face, whose spline has a crease just inside its end, is split into a sliver
status: open
opened: 2026-12-26
priority: P2
cost: M
---

An edge may run along a part of its spline, and the split at a crease knot
(`crates/step-import/src/knot_split.rs`, `split_edges`) cuts an edge beside a
spline face wherever the knot stands strictly inside the edge. A crease just
inside an end leaves a sliver. `geometry::spline_trim` reads a vertex within the
band of the domain's end as that end; nothing reads a crease so.

Between two analytic faces nothing is cut, since the build carries the edge on
the faces' own section and never on the printed spline. There the review of PR
11562 slid a crease beside the vertex of a wedge's arc, 720 files at each ε, and
all of them import, at 1e-9 and at 1.37e-12, as stated and at an uncertainty of
1e-6 and 1e-5. While those edges were cut too, the sliver refused at
`Reading::EdgeSection` or at the at-rest gate.

Beside a spline face no such file has been tried, on main or here, so whether the
sliver refuses there, and whether main reads the file, is not known. No file of
the corpus has such a crease.

## Done when

A file with a crease slid beside the vertex of an edge on a spline wall is read
at each ε, and one that the file's band places on the vertex splits nothing.
