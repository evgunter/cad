---
id: a-torus-face-is-stuck-at-a-vertex-of-its-section-with-a-plane
kind: issue
title: A torus face is Structural at a vertex of its spline section with a plane, so the pair refuses there
status: open
opened: 2026-12-23
priority: P1
cost: M
---


## Finding (2026-12-23)

Measured on main with PR 9971, PR 9880's diff and the one-shared straight
run (`embedgate/one-shared-run-probe`) together, f64, ε 1e-9, each refusing
pair asked alone (`embedgate/torus-line-beside-a-row-ab-probe`). A torus
face and a plane share a section spline. In cells that hold a vertex of the
section the torus is `Unpresented::Structural` at that vertex, and the pair
refuses `Uncertified`, `Departure`, where the plane is stuck there too or
splits to the depth floor beside it.

| test | a pair | the torus is stuck at |
|---|---|---|
| `germ_coplanar_conic::every_op_refuses_or_answers_its_closed_form` | plane `3v3`, torus `5v1`, edge 16v1 | 8v1 |
| `germ_interior_oval::the_corner_bar_builds_its_lenses` | plane `1v11`, torus `3v1`, edge 8v5 | 12v1, 14v1 |
| `germ_plane_torus_frame::the_donuts_corner_bar_builds_at_its_end_squares` | plane `1v11`, torus `3v1`, edge 8v5 | 12v1, 14v1 |
| `germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body` | torus `3v1`, plane `5v5`, edge 14v5 | 12v1, 14v1 |

`germ_torus_doors::subtract_and_intersect_reach_the_doors_union_does` has the
same exits on its first body (torus `4v1`, planes `7v5` and `1v7`), beside
more cells where both faces are `Local`.

The landing census put the exit at `graph_read`'s return for a reflex corner
(`crates/topo/src/injective.rs`). Not re-traced here.

**Angles not measured**, nor which edges meet at each vertex. If the corners
are reflex, this is near
`a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner`,
filed on PR 9971. That is the first thing to measure.

## Measured on small bodies: the corner is reflex (2026-12-24)

From the rest ask's hunt, on main `f268050575`. A donut united with a box, or
with a rod across it, is stuck so at 20 mm in under 2 s. The vertex is where an
edge of the box, or the rim of the rod, leaves the tube: a section spline meets
a spiric there, and the torus turns by about 265 degrees at the box and 277 at
the rod. So on those bodies it is
`a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner`,
which has them. The four tests above were not measured again.

**One body has no section spline.** A bent tube (`tube_along_arc`, bend 20 mm,
section r 4 mm, 1.5 rad) united with a box whose lower face leans 0.4 rad and
clips the tube's flat end: torus `3v1` and plane `5v3` across a spiric, Edge
13v1, both `Structural` at 8v1, refused in 0.4 s. There the spiric meets the
tube's end circle at about 170 degrees on the torus. On the plane it meets the
chord that the flat end cuts, and the plane face turns by about 334 degrees.
Which reading each lacks was not traced.

## A donut that bulges out of a prism in two places (2026-12-25, from SCALAR)

One more sound body that the question refuses, perhaps for the same reason: the
donut `R = 1.5`, `r = 0.5`, united with a hexagonal prism along its axis. On main
`40be0580752` at ε 1e-9, all faces and 65,536 pairs, it is
`Uncertified { a: 3v1, b: 10v3, shared: Edge(27v1), arm: Departure }`, a prism
plane and a torus face, after 126 s at the dev profile. The two torus faces alone
are `Embedded`. Not traced to a cell, so whether the vertex is a reflex corner
here is not known. It runs as
`crates/sweep/examples/two_torus_regions_probe.rs` on
`scalar/probe-two-torus-regions`.

## Read 2026-12-26 (nothing run)

Which reading does the torus lack on the bent tube, "One body has no section
spline"? Read off `reading_in` (`crates/topo/src/injective.rs`): the shared edge
there is a spiric, a wall image. Beside a wall image that function gives a
reading only where the next edge is another wall image (`Reading::Wedge`,
`Reading::Walls`) or a parallel (`(straight && parallel(o))`, `Reading::Wall`).
The tube's end circle is a meridian of the torus, so the corner likely gets
`None`, whatever its angle. That is a different gap from the reflex one, and a
fix to the reflex row would not reach it. The plane's side was not looked at.

For the section-spline bodies the code agrees with the reflex reading. A
projected row beside a wall image at a decided angle is `Reading::Curve`.
`graph_read` then runs the two together only if `runs_through` (no periodic
axis), `walls_run` (both wall images) or a straight run holds, and none does. The
two-piece reading is closed too: `is_notch` admits a torus only for
`Reading::Wedge`, and `Reading::Curve` only on a cylinder off a conic.
Next step: treat the meridian beside a shared spiric as its own unit.

## 2026-12-28: the meridian beside a spiric is read, where convex

`reading_in` gives a meridian beside a wall image a reading from either edge, so
the bent tube's torus corner, at about 170 degrees, is no longer one that nothing
reads. The plane's corner there is reflex, and the bent tube was not run again.
