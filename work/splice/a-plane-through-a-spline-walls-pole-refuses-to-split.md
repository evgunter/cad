---
id: a-plane-through-a-spline-walls-pole-refuses-to-split
kind: issue
title: A plane through a spline wall's pole refuses to split the body: the corner's normal is read off an irregular jet
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: splice/pole-split
---

Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall.

`topo::split` of an egg (a NURBS wall of revolution that ends on its axis)
by any plane that holds the axis refuses
`Reduce(WallSection { face, why: NoNormal })` at once: as a quarter turn, in
four walls and in two, with a rational meridian and with a polynomial one,
whether the plane runs along meridian edges or between them. A spheroid
stored as a net does the same. The same planes cut a wall of revolution
that has no pole.

**Why** (read off the code, not stepped through). `sector_face::spline_normal`
asks `geom_brep::chart_normal_beside` for the face's normal at the vertex.
At a pole the wall's side is one stored point, so the jet's derivative along
it is zero, `regular_jet` answers irregular, and the split words that as
`NoNormal`.

**A fix to check.** The surface has a normal there. Where `S_u = 0` along
the collapsed side, it is the direction of `S_uv × S_v` at the corner's
place on that side, for a side that `chart_singularity::collapsed_sides`
names. Where that product vanishes, or the normal turns along the side (a
cone's apex), the refusal stands.

**Rows:** the egg cut by a plane through its axis, along its meridian edges
and between them, as a quarter and in full, each half against half the
closed form.

P1: `the-egg-and-the-elliptic-prism-meet-the-bar` asks for an egg cut by a plane.
Filed by SPLINEWALL.
