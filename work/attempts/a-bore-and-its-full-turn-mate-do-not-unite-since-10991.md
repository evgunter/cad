---
id: a-bore-and-its-full-turn-mate-do-not-unite-since-10991
kind: issue
title: A bore and its full-turn mate no longer unite: an arc is left Unplaced since a tie is read no farther than both sheets run (PR 10991)
status: closed
opened: 2026-12-26
priority: P0
cost: M
closed: 2026-12-28
---


A collar and the shaft that fills its bore, flush over a full turn, refuse
their union with `LineMaterialUnread { why: Unplaced }` at ε 1e-9. They
built before.

**Bisected**, each side from its own binary: green on `ae439362674`, red on
the merge `7fea6952022` (PR 10991, "a tie is read at the corner's reach").
These rows of `sweep`'s slow set turned with it:

- `rest_mate_every_op::full_turn_bore_unions_are_the_closed_form`
  (r 0.5, length 1, azimuth 0, turned 1.1 about (1, 2, 3));
- `full_turn_bore_mate::a_bore_split_on_its_own_carrier_unions_off_the_seam_at_every_span`
  (azimuth 60°, turned 0.7 about x through (1/4, -1/2, 1/8));
- `a_section_a_few_eps_wide_is_cut::the_pieces_of_a_corner_12_eps_wide_hold`
  ("Corner, 12 eps wide: a flush Boolean refuses"). Whether the cause is the
  same is not traced.

By reading, and not traced: a reference is now read no farther than both tied
sheets run, and here no other sheet answers for one arc, so it stays without
a side. A SECTARMS lane traces which arc, and builds the cure if ATTEMPTS has
nobody free for it. The rows were not run at 1e-6 or 1.37e-12.

Done when the three rows are green at the three ε.

## Four more rows are red with it (2026-12-27, IMPORTGATE)

On main `221dbb2a461` at ε 1e-9 all five rows of `full_turn_bore_mate` refuse
as above, not only the one listed:

- `a_shaft_on_the_bores_seam_unions` (azimuth 0);
- `a_shaft_off_the_bores_seam_unions` (60°);
- `a_shaft_a_quarter_turn_off_the_bores_seam_unions` (90°);
- `a_bore_split_on_its_own_carrier_unions_at_the_seam_azimuth` (0).

Each stops at the collar ∪ the shaft, flush, turned 0.7 about x through
(1/4, -1/2, 1/8), with `LineMaterialUnread { why: Unplaced }`. So it is any
azimuth, and a one-face bore as well as a split one. Whether they turned with
PR 10991 was not bisected.

## Traced and mended (2026-12-28)

There were two causes, and neither is the rule that a reference is read no
farther than both sheets run.

**The seven bore rows: a run was measured wrongly.** The edge left unread runs
along the end cap's divider, and the reference that used to answer is the wall's
own, drawn beside its divider. That divider is the axial ray from the rim, along
which the wall runs 1. `star::run::face_run` gave it 8.5e-17. It ends a run at the
first edge the ray meets, seen square to the tangent plane, and the rim's arc on
the far side of the cylinder is seen through the ray's start. Whether rounding
put that arc ahead of the start or behind it turned with the pose. A run now ends
on the side of the face that the vertex sees, at the face's outline if no edge of
that side ends it.

**The corner 12 ε wide: a reference was missing.** The cap there is 12 ε deep.
Its four references, the centroid and the bisector of each of its two wedges,
stand 6 to 8 ε off the wall over their runs, which is in band. The ray between
the two wedges stands the whole 12 ε off it, and is as much a direction of the
sheet. It is now a reference too, after the others and over its own run.

What is left is an edge met by its cover
(`a-spline-edge-on-a-faces-far-side-shortens-its-run`).
