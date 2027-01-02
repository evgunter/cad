---
id: an-edge-that-runs-smoothly-across-a-closed-walls-seam-is-left-in-two
kind: issue
title: An edge cut across a closed spline wall's seam is left in two, with a vertex on the seam
status: open
opened: 2026-12-26
priority: P2
---

## What

A section that crosses a closed spline wall's seam inside a face is two arcs
of the listing, one on each side of the chart, and the Boolean joins them at
a vertex it mints on the seam (`mint_joints`,
`crates/topo/src/boolean/node.rs`). The edge is smooth there and neither
solid has a corner, so the vertex is no part of the shape. The body is right
and passes the at-rest checks; it has one edge and one vertex more for each
crossing.

**A section that goes once round the wall is no longer so** (PR 11652): it is
listed as a loop (`BranchEnd::Ring`), so a level or a tilted cut, a pocket's
level floor and roof and a notch's level floor each leave one whole edge over
the seam. Their counts are pinned in
`crates/sweep/tests/a_closed_spline_wall_cut_across_its_seam.rs`.

What is left is a section that runs off the wall before it is once round, as
a plane that leans across the seam gives. It is two arcs, and
`a_leaning_pocket_across_the_seam_has_its_volume` pins what it leaves, faces,
edges and vertices of the intersection, the difference and the union:

| Partner | With the vertices | Without |
| --- | --- | --- |
| a leaning pocket's brick, two crossings | 6 14 10, 9 20 14, 9 20 14 | 6 12 8, 9 18 12, 9 18 12 |

## What a fix has to settle

An edge over the seam needs an image that crosses it and one carrier for the
two fits. The image exists: a curve over a closed wall's seam is followed in
the chart's cover (`crates/geom-brep/README.md`, C2). The carrier would be a
single fit to both arcs, certified across the joint as one branch.

## Done when

The counts of that row are those of the right-hand column.
