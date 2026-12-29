---
id: a-spheres-poses-group-its-circles-by-their-lifted-axes-alone
kind: issue
title: A sphere's poses group its circles by their lifted axes alone, and a turned circle's two arcs get a pose each
status: open
opened: 2026-12-23
---

## Finding

`injective::one_line` (`crates/topo/src/injective.rs`) says two directions are one only where each lifts to a point. A direction a rigid motion turned lifts to a bracket, so it is not one line with anything, itself included. `planes_through` had this fault with the planes of a rim's arcs and now asks the circles the body stores first (`on_one_plane`).

**`pose_circles`** still asks the lifts alone. It groups a sphere face's circles by axis, one pose each, so a turned circle cut into two arcs would get two poses about one axis. That costs a second lifted boundary and a second try per cell; it decides nothing wrongly. Read off the code; no body has been traced to it.

The other readers of `one_line`:
- `planes_through`'s chain of line edges on one line. That is `work/embedsmooth/a-both-shared-straight-chain-one-line-only-to-a-rounding-falls-to-the-two-line-cross-product.md`.
- `one_stored_line`, which says whether two line edges are on one stored line. No refusal is known from it: where it says no, a straight corner is presented as two pieces.

**A body at `Interval` stores no point circle** (`Rim::stated` is `None`), so there `on_one_plane` has only the lifts to ask. Two arcs of one turned circle still get a plane each, but each plane now holds the other arc to the band, so a pair whose cell holds both is parted.

**What a pair over a box still loses.** Where a box moves two arcs of one circle and the faces on them together, the value read of a side holds the motion twice, once in the arc and once in the side. So the pair is refused once the box moves it by more than about ε/2 either way (`two_arcs_moved_together_over_a_box_part_their_faces_while_it_is_narrow`), though the two arcs are one circle at every point of the box.

## Fix

Ask the circles' stored axes for the poses first, exactly.
