---
id: a-merge-restates-a-spline-walls-kept-edges-at-seconds-an-edge
kind: issue
title: A merge restates a spline wall's kept edges at seconds an edge, the wall's curvature arm read again for each
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## What

After a run of faces merges, `boolean::ops::describe_edges` restates the
boundary the merged face keeps, as intersections where it can. On a spline
wall of 18 by 3 control points with six kept edges
(`merge_faces::spline_rows::cut_wall`) that takes 16 to 18 s, this box, dev
profile. Everything else in the row takes under half a second. The domed
cube's top, 3 by 3, takes about 2.4 s.

Two of three stack samples of the merge stood in
`geom_brep::curvature_arm::chart_curvature_arm`, by way of
`pcurves::seam_reading` and `dihedral::classify_seam`; the third in
`ssi::certify::nurbs_limbs`. The arm is a bound over the whole net, and the
call reads it for one edge. BY SAMPLING: how often it is read again for
the same net was not counted.

The merges that reach this today are the ones that already committed, a
wall's faces sharing one edge. A wall whose faces share a chain now reaches
it too (PR 10489).

## Done when

A net's curvature arm is read once for a merge, or the kept edges keep the
certified descriptions they came with, and the two rows named in
`.config/nextest.toml` beside `spline_rows` leave the slow list, or their
cost is shown to be elsewhere.
