---
id: a-toruss-coordinate-line-corner-beside-a-projected-section-row-is-read-by-no-corner-reading
kind: issue
title: A torus face's corner of a coordinate line and a sphere/torus section spline at a decided angle is read by no corner reading: reading_in's line arm admits a torus's parallel beside a wall image only
status: closed
opened: 2026-12-22
refs: [two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens]
branch: embedgate/torus-line-beside-a-row
priority: P1
cost: M
pr: 9971
closed: 2026-12-23
---

## Finding

From `embed/stuck-junction-trace` (2026-12-22, main `cf43dad81f`, f64,
ε 1e-9, depth 40, 65,536 pairs). The spline-edge union of
`sweep::all germ_sphere_torus_placements::a_ball_against_a_donut_carries_onto_the_torus_and_builds`
(donut ∪ moved ball) has its torus in three faces: `6v1`, `8v3` and
`10v1`. They meet along the torus's own seams, coordinate lines of its
chart. Asked over two of them alone:

| pair | asked on | reads |
|---|---|---|
| `8v3`, `10v1` | main | `Uncertified { Edge 5v3, Departure }` |
| `6v1`, `10v1` | main with the run switches below | `Uncertified { Edge 6v3, Departure }` |

Both faces of each pair are `Structural` at the shared line's ends, and
`first_order` refuses them as stuck together with no lens. The gate's ask
over the whole solid does not reach these pairs on main, because `5v7`,
`6v1` refuses first. With that pair certified (the run through a straight
angle admitted by scratch switches), the solid refuses at `8v3`, `10v1`
after 54 splits.

**The corner.** The shared edge is a coordinate line of the torus
(`5v3`, `7v5`, `6v3`: a circle with an iso use). The other edge is the
sphere/torus section's spline, a projected row read by its enclosures
(`Form::Row`), not shared. The two lean apart by a decided amount: 0.36 m
at 10v1 and 0.37 m at 11v1 on `8v3`, and 0.013 m at 9v1 and 0.13 m at
12v1 on `6v1` (`curves_lean`; the band is 1e-9).

**The site.** `reading_in` (`crates/topo/src/injective.rs:13970`), its
line arm. On a torus it admits a next edge that is another coordinate
line, or a wall image beside a parallel
(`curve.wall().is_some() && parallel(e)`), and answers `None` for
anything else. A cylinder's, a cone's and a sphere's arms admit a
projected row. So the corner is unread at any depth.

## What reads it

`reading_in`'s line arm admits a projected row beside either of a torus's
coordinate lines, read as a sphere's is ([`leaves_line`], no run at a reflex
corner). The argument is at the arm. Every corner of this shape in the
landing census is convex, 21 to 159 degrees, so none needs the run.

## When it reaches the gate

It lands on the embedding gate with or after PR 9880. Without that PR a
newly certified pair is slow, since every cell derives the spline edge's
reading again: 18.3 s against 1.0 s on the rod across's pair, the same 52
splits.

## What the nine bodies do next

Measured on `embedgate/merge-main` `eb80d42a81` with PR 9880's diff on top
(f64, ε 1e-9; the longer tests capped at 20 minutes, two donuts not
measured). Every torus pair asked there that was refused at this corner
certifies. One body reads `Embedded` whole: twelve faces of
`a_general_pose_builds_to_its_volume`. The rest stop at another corner:

- a torus against a plane across the section spline: both 45 degree cuts,
  the plane nearly through the axis, the rest of the general pose;
- a cylinder or a sphere against a torus where the spline runs straight on
  (`a-shared-section-edge-running-on-along-an-unshared-one-at-a-straight-angle-is-read-by-no-run-on-a-sphere`):
  the rods, the drum, the spline edge.

A reflex corner of a row and a spiric is its own row:
`a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner`.
