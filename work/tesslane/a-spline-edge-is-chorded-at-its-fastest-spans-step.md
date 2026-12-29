---
id: a-spline-edge-is-chorded-at-its-fastest-spans-step
kind: issue
title: A spline edge is chorded at its fastest span's step throughout: a cone cut a millimetre off its axis asks 16,810 chords for the 42 it needs and its mesh folds or runs for minutes
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Filed by `shell/open-conic` (2026-12-24), reading why a cone cut close
beside its axis builds and does not mesh.

## What

`crates/mesh/src/chords.rs` (`nurbs_chord_count`, `Schedule::searched`)
sizes one step for a spline edge from the whole carrier's greatest `‖C″‖`
and cuts the span in equal parameter steps of it. A section's arc runs
over many orders of speed: a hyperbola's, on integer knots, is fastest in
its last span and turns only in the middle one. So every span is cut at
the fastest one's step.

Chords asked at `δ` 5e-3 by a hyperbola on a cone a metre high, the plane
`d` metres off the axis, and what its spans ask when each is sized by its
own `‖C″‖`:

| `d` | whole carrier | span by span |
|---|---|---|
| 0.3 | 46 | 24 |
| 3e-2 | 553 | 35 |
| 1e-2 | 1,674 | 44 |
| 1e-3 | 16,810 | 42 |
| 1e-4 | 168,200 | 45 |

What the body then does: 0.1 and 3e-2 mesh at every `δ` asked (2e-2 to
2e-4); 1e-2 refuses `FoldedTriangle` on the cone face at 5e-3 and meshes
at 2e-2, 1e-3 and 2e-4; 1e-3 refuses `FoldedTriangle` after 23 s at 2e-2
and ran past 50 s at the finer ones; 1e-4 refuses `UnresolvedWinding`.
The bodies themselves pass every tier and measure to their closed form.

## Fix

Ask per knot span: the schedule takes a piece's share of the carrier's
chords as the piece's share of the parameter (`asked(share, …)`); with a
bound per span (`geom::NurbsCurve3`'s per-span bounds, which
`curvature_hi_over` reads) the share is each span's own count. The floor
the schedule keeps beside the count assumes the uniform share and has to
follow it. Every spline edge's mesh moves, so the digests re-pin.

## An edge on a short run of its carrier (measured 2026-12-24)

The bound is also read past the edge's own span. On the cut at `d = 3e-2`,
with each edge holding the hyperbola's arc over the whole region, the far
piece of the wall's edge asks 43,521 chords and needs 68 by the bound over its
own run. `chord_join` hides this today by cutting an open conic's
chord to its span (`geom::NurbsCurve3::cut_to`); it goes when this does
(`work/sectarms/a-section-chord-cut-as-its-own-net-never-rejoins.md`).

Tried and not landed: `chords.rs`'s `rational_carrier_m_bound` took the edge's
`(t0, t1)` and read `geom::curves::SpanDers` over it, halving the worst of 32
pieces and keeping the lesser of that and the whole's bound. It gave the cut
net's counts (128 with 16 equal pieces, where the cut net gives 68). The moved
pose still refused `Triangulation` with the arc carried whole, so another of
the mesher's readings takes the whole carrier too; I did not find which.

## Rows

`crates/sweep/tests/cone_join_lane.rs`
`a_cut_near_a_cones_axis_builds_as_one_far_from_it_does` meshes the cut at
3e-2 and not at 1e-2 and 1e-4 (`Meshes::NotAsked`): ask all three.
