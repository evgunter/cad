---
id: the-same-sense-coplanar-crescent-reads-its-overlap-off-the-bound-directions
kind: issue
title: first_order_overlap reads a coplanar pair's bounds by their directions, so a same-sense crescent's overlap is read on the jet; read it against each curved bound's wall
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
branch: splice/sense-free-coplanar-overlap
---


Found by `review-curved-refuses-the-germ-plane-invariant-since-7920`'s lane, which moved every other vertex-pair reader of a curved bound's side to the bound's departure.

## What

`boolean::sectors::first_order_overlap` (with `sector_overlap`) decides whether two coplanar sectors overlap. It reads each sector's bound directions against the other's bounds at their reaches. It is the one vertex-pair reader of a curved bound's side left on the bound's direction.

The lane tried moving it to the curve's departure, in two forms:
- **The departure from the face across the bound.** This turned `a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose` red ("aligned, one segment: A ∪ B: `SingleSiteSectionLoop`"). Two designers traced that to `first_order_overlap` taking the curve reading past `sector_overlap`'s opposite-sense guard, which reads a crescent between aligned faces as a touch (`a-crescent-between-aligned-faces-is-read-as-a-touch`).
- **The departure from the bound's own wall** (the surface through the bound square to the face). Measured with every other reader on the departure: the same row red.

With `first_order_overlap` on its directions, the row is green and `review_curved` holds. So it stays on its directions here.

## Question

How a same-sense coplanar crescent reads its overlap: by the bound's wall, by `sector_overlap`'s opposite-sense guard extended to it, or otherwise. Whatever the answer, the wall reading for this reader is part of it.
