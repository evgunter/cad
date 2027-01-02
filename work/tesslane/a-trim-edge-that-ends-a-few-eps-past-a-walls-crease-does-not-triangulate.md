---
id: a-trim-edge-that-ends-a-few-eps-past-a-walls-crease-does-not-triangulate
kind: issue
title: A wall's face does not triangulate where an edge ends a few ε past the wall's seam
status: open
opened: 2027-01-02
priority: P2
---

A closed spline wall with its seam inside one face is cut by a brick whose
level faces run over the seam to a corner 1.5 ε past it, at ε 1e-9. The body is
built, and its volume and counts are right. `mesh::tessellate` at δ = 0.02
refuses the wall less the brick, `Triangulation`, on the face left across the
seam. At ε 1.37e-12 it refuses what the two share, `SelfTouchingTrimLoop`.

The seam is a crease of the face's chart, so each edge over it has a boundary
point there (`Creases::crossings`, `crates/mesh/src/trimmed.rs`), 1.5e-9 from the
corner's own. That is far past the lane's rounding of a crease (2⁻⁴⁰ of the
chart). That the short side is the cause is likely and not traced.

The pose is `a_pocket_run_over_the_seam_into_the_band_of_it_builds_from_its_corner`
(`crates/sweep/tests/a_closed_spline_wall_cut_across_its_seam.rs`), which reads
the body and not its mesh. Main refused the cut itself before PR 11652.

## Done when

That row reads its meshes as its neighbours do.
