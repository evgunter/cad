---
id: a-spline-poles-fan-can-hold-a-triangle-edge-on-to-its-surface
kind: issue
title: A triangle on a spline wall's pole and two nodes of one lattice column stands edge-on to the surface
status: open
opened: 2026-12-30
priority: P3
cost: M
---

Found in PR 12352, which mends the pole's doubled sides.

A pole of a spline face is a row of copies in the chart. A copy beside a
lattice column can be joined to two nodes of that column. In space the
three points are on one meridian, so the triangle stands edge-on to the
surface: it has area, so `validate::check_winding` calls it resolved, and
its normal is along the surface and not out of it. `[mesh.winding]`
(`crates/mesh/README.md`) asks for outward.

Where copies on both sides of the column do it, the two sides are divided
(`crates/mesh/src/trimmed_doubled.rs`) and the triangles go. Where one side does it, the one
triangle stays. The mesh is closed, within its bound and the boundary of a
region.

**Measured** on random bodies at chords 0.2, 0.1, 0.05 and 0.02, counting
the triangles of every attempt with the pole on one corner and the other two
at one `u` to the bit: 100 of 3679 on 12 eggs (5 of 48 meshes), 39 of 1202
on lofts that end at a point (4 of 84 meshes).

A sphere's like triangle is read as a fold and cured. The spline arm reads
no fold (`TrimmedFace::folded`).

## Done when

No such triangle ships, or the page says why one may.
