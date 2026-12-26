---
id: a-spline-walls-folded-triangles-are-read-by-no-check
kind: issue
title: A spline wall's triangle that faces backwards is read by no check, and such meshes are made
status: open
opened: 2026-12-24
priority: P1
cost: M
---

`crates/mesh/README.md` (`[mesh.winding]`) has every triangle's normal point the way its face does. The analytic arms hold it: `trimmed.rs`'s `Mesher::folded` reads each triangle against the surface, and a rim drops a point that folds one. On the spline arm `folded` answers `false` for "not read", and `check_mesh`, `check_winding`, `check_volume` and the deviation bound all pass a triangle that lies across the wall's normal.

**Such meshes are made, on main.** The half loft of radii 1, 1.3, 1 at z 0, 0.5, 1 (degree 2), cut level at `z = 0.4375001`, the part below, ε 1e-9, δ 1e-3: 248 wall triangles lie in the cut plane and face backwards (dot −0.148 with the wall's normal). The cut ends 1e-7 past a line of the wall's bound, and a node laid on that line by the strip alone stands a hair under the rim. Found by the review of PR 10680, whose fix cures that cause: a strip lays no node that its neighbour's clearance would refuse.

**What is left here** is the reading: the spline arm should read each triangle against its wall's normal, as the other arms do, so that another cause is refused or mended and not returned. Two are known, both in `a-spline-wall-shorter-than-its-rims-sagitta-across-a-bound-line-folds`: a short wall across a line of its bound, and a loft with two close stations at a rim. The wall's normal at a triangle's corners is a point evaluation, so the cost is one of those per node.

**Done when** a row holds a folded triangle on a spline wall that the mesher itself catches, and the slow spline rows' cost is measured with the reading in.
