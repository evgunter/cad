---
id: two-pieces-one-curved-face-divides-tie-though-a-members-own-wall-tells-them-apart
kind: issue
title: Two pieces that one curved face divides share a name, though each lies beside a different wall of its own member
status: open
priority: P1
cost: M
opened: 2026-12-24
---

## Finding

Where one face divides another and meets both its pieces, `Borders` cites
that one face for each, so the two tie: a pick of either is ambiguous. That
is the rule (`crates/editor-core/src/names/README.md`, N2: the walls that
divide the face *here*). In each pose below the pieces do differ in the
finished body, by a neighbour that divided nothing in the operation:

| Pose (`n7`) | The tied pieces | The one divider | What differs |
|---|---|---|---|
| `col_rod_S_90_0`, `col_rod_S_0_0` | the upper collar's wall, either side of a groove | the groove's wall | an earlier slot's two side walls |
| `col_flat_U_90_0`, `col_flat_U_0_0` | the back of a plate standing through the collar's wall | the collar's wall | the plate's own two end faces |
| `cap_post_U_s15` | each side of a post through a ring's cap, above and below | the ring's cap | the post's own two end faces |

The scenes are in `review-probes/ring-through-a-wall/n7.py` on the branch
`borders/ring-through-a-wall-review`.

Main `a49f608ca5` names the first four apart, and in the fifth it ties two
names of the ring's instead. The collar's wall and the ring's cap were still
in halves there, cut along a seam that no author wrote, and the names
cited a half each, or kept a qualifier the wall had from the slot. PR 10527
glues the halves, so a pick that resolved there is ambiguous after it.

Two more poses tie here and not on main: `n4` `tube_90_0_axx_p0` and
`tube_200_10_axx_p0`, a slotted stacked tube split lengthwise, whose two
section faces lie between the same outer and inner walls. Main's outer wall
is in halves there too, and where the collars' seams line up
(`tube_0_0_axx_p0`) main ties the two as well. Nothing in the finished body
differs between them but their place, so the change below would not part
them.

It is not a missed wall. Asked of the finished bodies (which face lies
across each edge of the tied pieces), the only face that borders both
pieces and took area from their parent is the one cited.

## What would tell them apart

N2 would have to read a neighbour that is no divider: the parent's own
edges that a piece keeps, as a split does with `Keeps`. That is a change to
the ratified rule, so it is Ev's to decide.

## A flat face that an author drew ties too (2026-12-26, PR 11252)

On main `de775e13e`: a U-shaped plate (the polygon (0,0) (6,0) (6,4) (4,4)
(4,2) (2,2) (2,4) (0,4), height 1) less one block that takes away y < 2.5. Its
two prongs are left. The top is two pieces that one wall of the block divides,
and they share one name; so do the two of the bottom. Each piece borders side
walls of the plate that the other does not, which would tell them apart. The
same plate with its notch cut by a block names all four, since the notch's walls
are then the cut's.

PR 11252 adds ties of this kind on a torus. A ring's cap keeps the edge between
its tube's two bands, and a tilted plane can cut the lower band into two pieces:
the cap (`tube(1, 0.3)` less x < 0.8) and a block whose face passes through
(1.1, 0, 0) with its normal leaning 0.5 radians up from +x, intersected, leave
band pieces round (0.9, -0.92, -0.05) and (0.9, 0.92, -0.05) under one name. On
main the two bands were one face, and that face was one piece. These two are
mirror images: each borders the same faces, so the walls of a member do not
part them, and what this row asks for does not either. That tie goes when the
cap is one face again
(`work/secttorus/a-cut-round-a-torus-cap-crosses-no-edge-and-refuses.md`).
