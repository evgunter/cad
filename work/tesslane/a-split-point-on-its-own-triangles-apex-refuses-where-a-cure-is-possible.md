---
id: a-split-point-on-its-own-triangles-apex-refuses-where-a-cure-is-possible
kind: issue
title: a split point on its own triangle's apex refuses Triangulation where a cure is possible; no body reaches it today
status: open
priority: P3
cost: M
refs: [the-join-splits-a-side-through-a-pole-at-the-pole-vertex, a-split-point-1e-13-from-a-held-vertex-is-minted-as-a-second-vertex, 8331]
opened: 2026-12-07
---


Filed by PR 8331.

## What refuses

`join::split` reads every side's split point against the vertices its patch holds (`join::landing`) before it cuts any, and refuses `TessellateError::Triangulation` where a point is the apex of one of its side's triangles to `f64`. A cure exists: split the side at the apex and mint nothing (the other triangle's two halves on the apex, the quad's other diagonal). PR 8331 built it and took it out again, because no body reaches it.

## Why nothing reaches it today

On a face whose lane reads folds on its own triangles and whose apex has a normal, a triangle whose apex is its side's split point stands across the surface, and `validate::folded` reads it as a fold first; the fold's cure re-lays the face before the join sees it. The rod by the ball's pole (`spline_section_trims::a_thin_rod_by_a_balls_pole_meshes`, ε 10⁻¹²), which reached the cure before main's fold read, now runs one fold round on the cap and hands the join no side. What can still reach it, by reading and with nothing built: a face whose apex has no normal (`AnalyticRow::normal_at_singular_points()` false: a cone's apex, a spindle sheet's), and a face whose lane reads no fold on its own triangles.

## Measured (PR 8331's fix list 4, item 1a)

The rod pose moved to a cone's apex through the public doors: the cone of base radius 1.2 and half angle 30° about `y` (apex a vertex), less and with a rod of radius 0.1 along `z` whose wall passes `gap` below the apex, at δ 2·10⁻¹, 7·10⁻², 2·10⁻², 2·10⁻³.

- ε 10⁻¹² and 10⁻⁹, gap 10⁻² (a∖b and a∪b) and 10⁻⁴ (a∖b): every cell meshes, and `landing` is never called (the census splits no side).
- gap 10⁻⁶ (both ε) and 10⁻⁹ (ε 10⁻¹²): the boolean refuses before meshing, `GermSectionUnbuilt { a_kind: Cone, b_kind: Cylinder, why: Carry(March(TubeProbeSilent { rungs: 2 })) }`, raised by `topo`'s section germ march.
- gap 10⁻⁹ at ε 10⁻⁹: `Escalated { decision: Coincidence(VertexOnCurvedFace, Moot) }`.

A spindle sheet was not tried.

## What would re-open it

A body through a public door whose join hands `split` a side whose point is its own triangle's apex. That body is the cure's first row.

2026-12-30 (PR 12352): a body did reach this, once the mesher no longer
panicked on it first: an egg turned 270 degrees with its side one spline wall.
The wall and the wedge's flat side both laid the triangle on the pole and the
first two points of their shared edge. The spline lane now divides that
triangle (`Ear`, `crates/mesh/src/trimmed_doubled.rs`), so the join is not
handed it. No body is known to reach it again.
