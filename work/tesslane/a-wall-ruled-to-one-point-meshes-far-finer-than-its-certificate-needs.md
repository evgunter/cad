---
id: a-wall-ruled-to-one-point-meshes-far-finer-than-its-certificate-needs
kind: issue
title: a spline wall ruled to one point is sampled at the general net's bound, so a flat triangle meshes to thousands
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: M
---


Found by LOFTMATCH building walls that come to a corner (PR 10577).

## The finding

A spline wall ruled from a curve to one point triangulates in the cone's
development and is certified by `NurbsCellGrid::cert_about`, which knows
that such a wall is straight along every ruling. Its lattice still comes
from the general net's bound, which does not.

Triangles in each face of a 20 x 10 rectangle lofted to a centred circle
of radius 4 at height 6 (four flat triangles, four quarter cones, two
caps), sorted, on `loftmatch/point-rim`:

| delta | the two caps | the eight walls |
| --- | --- | --- |
| 1e-1 | 114, 238 | 819, 819, 1591, 1591, 2818 x 4 |
| 1e-2 | 360, 754 | 8000, 8000, 11903 x 4, 16029, 16029 |
| 1e-3 | 1142, 2382 | 80194, 80194, 86732 x 4, 160210, 160210 |

A flat triangle needs one triangle at any delta, and a quarter cone of
rim radius 4 needs the chords of its rim: 11 at 1e-2. The boundary's own
chords are finer than that where the neighbouring face asks for it.

## What would settle it

The lattice step of such a face sized from what `cert_about` charges:
nothing along a ruling, and across it only the rim's curvature. The walls
are right as they are, and only cost more than they need.

## Why P1

`crates/mesh/README.md` `[mesh.sizing]` asks for the coarsest step the
certificate grants, and a gap that a design page discloses is at least P1
unless its effect is measured and small. This one is measured and large:
the first duct a document can now loft from a rectangle to a circle is
over 800 000 triangles at a delta of 1e-3, on flat triangles and cones.

## The tour's duct adapter (2026-12-26, DEMOS)

`duct_adapter` (`demos/tour/src/adapter.rs`), a hollow square-to-round duct
100 mm across, meshes to 51,120 triangles at δ = 5e-4, 12% of the 428,790 in
the tess-budget corpus. Its rows of
`docs/tess-budget-data/tess-budget-baseline.csv`, δ being 5e-4 for each:

| walls | faces | triangles each, outside / bore | grid | worst deviation |
|---|---|---|---|---|
| flat triangles | 6–9 / 22–25 | 1632 / 1519 | 32 × 26 / 31 × 25 | 5e-17 |
| cone pieces | 10–13 / 26–29 | 4238 / 3799 | 1170 / 1012 cells | 7.9e-5 |

They are 44,752 of the 51,120.

**It is the cross term, by the code and the numbers.** `split_steps` sizes on
`muu·h_u² + 2·muv·h_u·h_v + mvv·h_v² ≤ δ/2`.

- On a flat triangle `muu` and `mvv` are 0 and `muv` is 0.1, so
  `h_u·h_v = 2.5e-4 / 0.2`, which is 800 cells, and the counts rounded up are
  the 32 × 26. That 0.1 is the side of the square: on `(1 − v)·side(u) + v·P`,
  `S_uv` is `−side′(u)`, which lies in the wall's own plane. `muv` is the length
  of the whole vector, so it charges a change of speed within the plane as if it
  were bending.
- On an outer cone piece `muu` is 0.118 and `muv` 0.069. At the whole-patch
  bound's step the cross term takes 94% of the budget. Without it, `muu` alone
  asks for 22 columns and no row.

**What would do.** One triangle for a flat wall. For a quarter of the 40 mm rim,
5 chords keep a sagitta of 5e-4, and `cert_about`'s own bound, `muu·a²/8 ≤ δ`,
asks for 6 columns, so 6 triangles for a cone piece. The rims are cut finer than
that now, about 24 chords a quarter (from the round cap's 196 triangles), and a
wall that fans to those takes about 24.

Read from the code and the committed rows. Nothing was run with the term off, so
that the walls would still certify on the coarser lattice is **unconfirmed**, and
so is why the rims have 24 chords.

## Closed (2026-12-26)

Such a wall is triangulated along its rulings, each an edge from the point to
a point of the rim, with no node inside. The rim's chords are what
`cert_about` grants. The duct above, all ten faces:

| delta | before | after | a flat wall | a quarter cone |
|---|---|---|---|---|
| 1e-1 | 16444 | 44 | 1 | 5 |
| 1e-2 | 96784 | 124 | 1 | 15 |
| 1e-3 | 831260 | 356 | 1 | 44 |

A quarter cone's certificate is 0.57, 0.64 and 0.74 of delta, and its sampled
deviation 0.52, 0.59 and 0.69.

What still takes the general lattice is
`work/tesslane/a-spline-cone-with-a-hole-or-a-cut-apex-takes-the-general-lattice.md`.

A ruling is laid to no point past another on the same side of the wall. Where a
neighbour chords the ruling between them, the points are one line in space, and
laid past one of them it made a triangle with no winding: 4 of 81 cut ducts
refused `UnresolvedWinding` before that.
