---
id: a-filleted-rods-flat-cap-holds-its-closing-point-twice-and-does-not-mesh
kind: issue
title: The flat cap inside a tee's filleted end circle holds its closing point twice, 2e-18 m apart, and does not mesh
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: M
pr: 10703
branch: canal/rod-cap
---

A rod of radius 10 mm from z = −40 mm to 40 mm, united with a rod of
radius 6 mm and length 40 mm along x, then only its end circles (the two
of the pipe and the branch's one) filleted at 1 mm. The body builds and
passes tier 3. `mesh::tessellate` at a chord of 1e-4 m refuses the pipe's
flat cap at z = −40 mm:

> UnresolvedWinding: corners (0.009000000000000001, −2.204e-18, −0.04),
> (0.00887…, −0.00152…, −0.04), (0.009000000000000001, 0, −0.04)

Two of the three corners are one point made twice. The cap's one edge is
the fillet's trim, a circle run back over [−2π, −0]. Its vertex holds the
circle's point at −2π, whose y is the rounding of sin 2π, and the point at
−0 has y = 0.

Measured at ε 1e-6 on `canal/fitted-volume` at `5e6ae333e51`, which holds
the main it had merged and does not touch the mesher. It was measured
again with the closed run's shared carve of `canal/carve`, and the
refusal and the cap's trim are the same. Nothing in it is a fitted
band's.

The same pipe alone, its two end circles filleted at the same size and
meshed at the same chord, has the same trim and the same vertex, and
meshes. What makes the difference on the tee is not known, nor is which
side owes the cure: the blend, which could put the vertex on the seam's
own point, or the mesher, which could take a closed edge's two ends from
its vertex.

## Done when

The body above meshes closed.

## Closed (2026-12-24, PR 10703)

The mesher owed it, in the division of the turn (`crates/mesh/src/division.rs`).
The cap's edge already took both of its ends from its one vertex. What
stood beside the vertex was an interior chord point.

- **What it was.** A rim's end is a line of its run, named by its angle in
  `[0, 2π)`. The low fillet's chart reads the seam 2.4e-16 under zero,
  since its vertex is the circle's point at −2π, and `rem_euclid` rounds
  that to 2π itself, so one line had two names, 0 and 2π. The reading that
  joins lines standing together starts past the turn's widest gap. It
  measured the gap from 0 to 2π as none, and where every end of the run is
  at one of the two names it started among the ends at 0 and made two
  lines of them. The ends at 0 are met in edge-key order, and the first
  went over to the line at 2π. That first one was the cap's own, so its
  rim stood on the line at 2π alone, and took a chord point on the one
  at 0.
- **Why the pipe alone meshes.** A whole wall lays no lattice, so its two
  fillets are two runs, and each reads the seam one way. A hole in the
  wall makes it lay one, and joins them.
- **Why bodies near it mesh.** The tee filleted at its low end alone had
  the same two lines, but every rim stood on both. A hole with sides along
  the rims puts ends elsewhere in the turn, and the reading starts there.
- **The smallest body** is the pipe with both ends filleted and a square
  hole whose sides run slantwise. No branch is needed.
- **The cure.** The angle is read by `Period::at_or_above`, whose window
  leaves out its open end, in one place (`Map::line`). No tolerance moved
  and no points are merged.

Rows: `a_filleted_rods_cap_meshes` (the pipe whole and pierced, and the
tee) and `division::tests::an_end_a_rounding_under_zero_is_the_line_at_zero`.
