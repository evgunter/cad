---
id: two-cones-on-one-axis-from-one-apex-have-no-union
kind: issue
title: Two cones of one slope on one axis from one apex, of two heights, refuse their union and their intersection
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [a-cone-with-its-apex-against-its-copy-refuses-normal-at-cone-apex, the-booleans-readers-of-a-cones-apex-take-its-half-from-an-edges-slope]
---

## Finding

One cone and the same cone cut at another height, one apex, one turned about the axis so
that their seams part. The union is the taller and the intersection the shorter. With
both seams straight:

| Operation | Shorter first | Taller first |
|---|---|---|
| `∪` | `NormalAtConeApex` | builds |
| `∩` | `NormalAtConeApex` | `NormalAtConeApex` |
| `∖` | builds | builds |

Seen at half-angles 1.4 and 0.5 rad, on both halves of the cone, four turns, heights of
0.05 and 0.142 against 0.1, at ε 1e-9 and 1e-6, on main and with PR 12099 alike. Against
its own copy, of one height, each operation builds.

**Where.** `boolean::fate`: a seam that lies on the other cone's wall divides it, and
`sector_piece` asks which piece holds a sector at the apex. `places` reads each corner of
the wall there about the wall's one normal (`normal_at`), and a cone has none at its apex.
The rest of the Boolean reads such a corner as a fan of rulings (`boolean::fan`).

## What brought it up

With the seam leaning toward the cone's other half (PR 12099's), main built 12 operations
of this family that refuse here, `∪` and `∩`, of 364 that it answers at each ε. Their volumes were right and
their results passed the finished body's gate. They built because the seam was read off the
cone it lies on, so nothing divided the wall there; the record of the edges' sides was wrong
with it. Read rightly, they refuse as the straight seam does.

## Done when

`places` reads a corner at a cone's apex by its fan (`ConeApex::azimuth_from` over the
corner's window), and both refused operations build, seams straight and leaning.
`boolean::apex_half_rows::a_leaning_seam_is_on_the_taller_cone_it_lies_in` holds the refusal
today.
