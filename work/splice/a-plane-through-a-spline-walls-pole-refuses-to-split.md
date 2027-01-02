---
id: a-plane-through-a-spline-walls-pole-refuses-to-split
kind: issue
title: A plane through a spline wall's pole refuses to split the body: the corner's normal is read off an irregular jet
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: H
branch: splice/pole-split
pr: 12176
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

## Closed

The corner's normal was the first of five refusals in a row, and the row's fix
is right in part: `S_uv × S_v` at one place of the side is there at a cone's
apex too, and only turns along it. So the whole side is read
(`geom-brep/src/collapsed_normal.rs`). Behind it stood the section, which
refused any wall with a pole on the plane; it is now read as whole lines of the
chart (`pair_section/spline_implicit/pole_lines.rs`), and the edge, its image
and the finished half keep what the section proved.

Rows: `topo/tests/a_plane_through_a_spline_walls_pole_splits_it.rs`, at ε 1e-6,
1e-9 and 1.37e-12.

Left, each on its row: `a-boolean-with-a-plane-through-a-spline-walls-pole-refuses`,
`halves-of-an-egg-cut-through-its-poles-do-not-unite`,
`a-plane-that-leans-through-a-spline-walls-pole-refuses-to-split`,
`a-pole-whose-second-control-row-says-no-direction-reads-no-normal`, and QUAD's
`a-half-turn-spline-walls-volume-takes-minutes-at-the-least-eps`.
