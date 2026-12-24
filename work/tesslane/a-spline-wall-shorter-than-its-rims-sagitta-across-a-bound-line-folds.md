---
id: a-spline-wall-shorter-than-its-rims-sagitta-across-a-bound-line-folds
kind: issue
title: A spline wall shorter than its rim's sagitta times its slope, across a line of its curvature bound, meshes with triangles facing into the body
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [how-near-a-bound-cell-a-wall-is-cut-sets-its-whole-lattice]
---

Half the round loft of radii 1, 1.3, 1 (`crates/mesh/tests/a_cut_beside_a_bound_cell_meshes.rs`),
between `z = 0.437499` and `z = 0.437501`, at ε 1e-9. The line at 7/16 is in
the middle of the wall, so the wall is two bands a micron tall. Triangles of
the wall whose normal faces into the body, against the wall's closed form:

| δ | wall triangles | facing in | least cosine |
|---|---|---|---|
| 1e-1 | 172 | 80 | −0.148 |
| 1e-2 | 556 | 256 | −0.144 |
| 1e-3 | 1756 | 496 | −0.106 |
| 1e-4 | 5556 | 0 | 0.281 |

Between 0.43749 and 0.437501 it is alike. The mesh is closed, within δ, and
passes `check_winding`; `[mesh.winding]` promises that each triangle winds
outward from its own face. A wall as short that crosses no line
(`0.43 … 0.430002`, `0.45 … 0.4501`) has none.

How tall such a wall can be grows with δ, as the rim's sagitta does. Between
0.4374 and 0.4376 (200 µm) 48 triangles face in at δ 1e-1 (least cosine
−0.080) and none at 1e-2; between 0.4365 and 0.4385 (2 mm) none does at 1e-1.
Across the line at 0.5, where the wall has no slope, none does at any height.

**Cause, as read and not traced further.** Neither band is a strip beside the
other (`nurbs_cert::is_trim_strip`), so the nodes on the line keep a clearance
of a band's own height. A node a micron under a rim makes, with two of the
rim's chord points, a triangle in the plane of the rim, wherever the rim's
sagitta times the wall's slope is more than that micron. Two
close knots lay such nodes too, where the thin span is at a rim: the half loft
of radii 1, 1.00003, 1.00006, 1.3, 1 at `z = 0, 1e-4, 2e-4, 0.5, 1`, cut at 0.6,
has 20 triangles facing in at its base rim at δ 1e-1 (least cosine −0.41), and
with its first stations 1e-6 apart it has them at 1e-2 and 1e-3 as well.

**A strip beside raised rows is the same gap.** A strip past a cut keeps the
clearance of the band beside it (`BandSchedule::clearing_step`), and where the
plane's choice raised that band's rows, their step is the raised one, which can
be as small as the strip. On that last loft, cut 1e-5 past the line near
`z = 0.576261` at δ 1e-2, 40 triangles face in, with the rule or without it.

The chart lane reads no fold on a spline (`trimmed::TrimmedFace::folded`
answers false there), so nothing refuses.

**What would hold it**: the clearance of a node on a bound line read against
what the bound asks of a row there, and not the height the trim leaves; or the
spline arm reading folds.
