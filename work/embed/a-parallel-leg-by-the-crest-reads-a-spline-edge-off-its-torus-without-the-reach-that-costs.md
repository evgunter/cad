---
id: a-parallel-leg-by-the-crest-reads-a-spline-edge-off-its-torus-without-the-reach-that-costs
kind: issue
title: A torus's parallel leg near the crest reads a spline edge across its own nearly tangent plane, with no reach for how far the edge stands off the torus
status: dispatched
opened: 2026-12-23
priority: P0
cost: M
branch: embed/leg-by-the-crest
---


Filed by EMBED's `embed/leg-over-edge` lane, as the sibling of
`work/embed/a-region-reads-an-edges-plane-for-its-trim-though-the-edge-stands-off-its-torus.md`.

**What happens.** The
direction table (`direction`,
`crates/geom-brep/src/curve_pair/on_surface.rs`) reads a spline edge
across a torus's parallel leg's own plane, which is tangent to the torus
along the crest and all but tangent near it. A root is a point of the
edge. Where the edge stands `m` off the torus, a point of it in the
leg's plane has its foot up to `m / tan θ` from the leg, `θ` the angle
between that plane and the torus there, and an edge oblique to the leg
then crosses it that far along from the root. The meeting's reach is the
search's bracket alone (`reach_of`), and holds nothing for it. A spline
edge is a fitted section, so it stands off its torus by up to its
certified error as a matter of course.

**The demonstration** (PR 10052's review, at `TorusFaceRegion::contains`):
the strip between two Villarceau circles of the torus (2, 0.5), each on
eight rational quadratics that are exactly its arcs, one centred on the
crest crossing, the face's tube moved ±0.9e-9 under them, stations 3e-4
to 0.1 radian from the crest. At the band (0.5e-9, 1e-9) 56 of 512
stations read the wrong side, up to 7.5e-8 m from the edge's foot, and at
(1e-9, 1e-8) 16 of 512. With the face not moved, none.

**The mend.** The edge is read across a surface square to the torus along
the leg (`SurfaceCurve::square`), and not across the leg's plane: a point
off the torus has its foot down the torus's normal, so such a surface is
met where the edge's foot meets the leg, however far off the edge stands.
No reach is owed, and the edge's certified error is not asked.

- By the crests it is the coaxial sphere through the leg, square to the
  torus there. It leaves `m²/2P` at `m` off, `P` its radius.
- By the equators it is the cone of the torus's normals, exact. Within 8
  bands of an equator the cone's nappes merge and the leg's plane stands
  for both, `m·|sin v|` from them.
- Between that plane and about `√band` from the equator the crossing
  reading cannot tell the cone's nappes apart (its past-the-band reading
  divides by the edge's greatest distance from the apex), so a parallel
  leg there gives no reading. The meridians and the aimed paths place
  every station of the rows all the same.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before
any draw): a wrong side is a silent wrong verdict, on a short argument
about a near tangency that two reviews have now had to look at twice.

**Moved** from `work/cpair` 2026-12-23, id unchanged.
