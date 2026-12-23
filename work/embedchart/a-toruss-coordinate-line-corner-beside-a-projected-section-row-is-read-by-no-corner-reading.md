---
id: a-toruss-coordinate-line-corner-beside-a-projected-section-row-is-read-by-no-corner-reading
kind: issue
title: A torus face's corner of a coordinate line and a sphere/torus section spline at a decided angle is read by no corner reading: reading_in's line arm admits a torus's parallel beside a wall image only
status: dispatched
opened: 2026-12-22
refs: [two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens]
branch: embedgate/torus-line-beside-a-row
priority: P1
cost: M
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

## What a fix needs

`reading_in`'s comment gives the reason for the scope. On a torus the
line argument (`leaves_line`) is made for a parallel, beside a wall image
whose `v` is linear in its parameter. A projected row has no such rate in
closed form, only its enclosures, which is what the sphere's arm reads.
First step: say whether `leaves_line` over a row's enclosures holds on a
torus, where both axes are periodic, for a parallel and for a meridian,
and measure the two pairs above. Which of the corners are reflex (the
line and the row then to be read as one run, `Reflex::OneRun`) was not
measured.
