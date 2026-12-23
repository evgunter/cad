---
id: a-parallel-leg-by-the-crest-reads-a-spline-edge-off-its-torus-without-the-reach-that-costs
kind: issue
title: A torus's parallel leg near the crest reads a spline edge across its own nearly tangent plane, with no reach for how far the edge stands off the torus
status: open
opened: 2026-12-23
---


Filed by EMBED's `embed/leg-over-edge` lane, as the sibling of
`work/embed/a-region-reads-an-edges-plane-for-its-trim-though-the-edge-stands-off-its-torus.md`.

**What happens (by reading; no wrong answer has been seen).** The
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

**What was tried.** The strip between two Villarceau circles of the
torus (2, 0.5), each carried on the exact rational quadratic of its
whole circle, the face's tube moved by ±0.9e-9: 768 stations by the
crest, 1.5e-9 to 3e-7 from an edge, at 3e-4 to 0.1 radian from the
crest, at the bands (0.5e-9, 1e-9) and (1e-9, 1e-8). 576 read the right
side, 192 were not placed, none read the wrong one. Every parallel leg
sampled was blocked on the edge at the ring composite
(`RayFault::Blocked`), so the reading in question never answered there,
and the sample does not show that it cannot. A short spline arc oblique
to the crest, which the composite reads, is the case to try.

**A mend** would widen the reach as the arm does for a leg read across
an edge's plane (`OnSurface::stand`), from the edge's own certified
error, since a spline's stand off a torus has no closed form.
