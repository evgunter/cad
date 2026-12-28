---
id: a-strut-a-few-bands-from-a-vertex-builds-a-wall-the-body-cannot-be-measured-with
kind: issue
title: a strut 2e-8 m from a vertex is accepted, and the body then has a wall whose area is undecided
status: open
opened: 2026-12-24
priority: P3
---


A strut's end is asked to be apart from its side's two vertices
(`StrutRead::EndWithin`, `crates/sweep/src/strut.rs`), at the linear band.
An end 2e-8 m from one passes at ε 1e-9, and the wall between the two
struts is then 2e-8 m wide. What happens next, at v-degree 1:

- **a square of side 2 to the same square, one above it**, cut 6.7e-9 to
  2e-8 m along a flat wall: the body builds, and its volume and surface area
  refuse, "whether the face's area is positive is undecided", since the
  face's area of 6.7e-9 lies in the band. From 3.3e-8 m on it measures.
- **a circle of radius 1 to one of radius 0.5**, cut within 1e-7 m of a
  vertex: the body refuses at rest, the angle between two faces at an edge
  being undecided. The recourse there speaks of the angle, and not of the
  strut.

Neither body is wrong. Wanted: the match refuses an end so near a vertex
that its wall cannot be decided, and says to end the strut at the vertex or
further along; or a narrow wall is accepted by the readers after it. The
width that suffices depends on the wall's length, so it is no constant
multiple of the band.

## Measured: how wide a wall of an arc has to be

A 270 degree arc of radius 5 lofted 8 m to one of radius 3 and cut at the
fraction `f` of both. The two walls beside the cut are cuts of one arc and
meet smoothly, but the seam is read like any edge's
(`crates/sweep/README.md`, "Where a loft's walls are cut"), from walls whose
control points are rounded. A wall `w` wide is tilted by about a last place
over `w`, and bent by about a last place over `w²`.

| ε | cuts refused for the bend, and its reading in metres |
| --- | --- |
| 1.37e-12 | `f` = 5e-4 to 1.3e-3, up to 1.05e-11 |
| 1e-11 | `f` = 1e-4 and 3e-4, 9.5e-11 and 1.7e-11 |
| 1e-9 | `f` = 3e-5, 8.5e-9 |
| 1e-8 | `f` = 1e-5, 8.3e-8 |

So this is not a matter of the least ε: at each ε tried (1e-10 too, for the
tilt alone) some cuts refuse, and narrower ones can build. The largest bend was 2.6e-15 / `w²`, with `w` on
the shorter rim, so a wall of an arc this size is safe from about
`sqrt(1e-14 / ε)`: 3 mm at 1e-9, 85 mm at 1.37e-12. Under the least ε the
tilt refuses too, from `f` = 1e-4 down, and from 1e-6 down it is past ten
times ε and reads as a crease that turns from convex to concave
(`MixedDihedral`), which is a decided word for a rounding.

`a_wide_arc_is_cut_where_the_fraction_says` holds which cuts must build.

Besides the two ways out above there is a third: the loft says that a cut
of one arc is smooth, and the finish takes its word. That changes what the
README says of such a seam, so it needs a ruling first.
