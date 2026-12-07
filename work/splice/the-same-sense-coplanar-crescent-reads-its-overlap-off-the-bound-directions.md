---
id: the-same-sense-coplanar-crescent-reads-its-overlap-off-the-bound-directions
kind: issue
title: first_order_overlap reads a coplanar pair's bounds by their directions, so a same-sense crescent's overlap is read on the jet; read it against each curved bound's wall
status: closed
closed: 2026-12-07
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

## Closed (2026-12-07): by the wall, sense-free

Two designers converged: the reader reads each curved bound by its curve, and the faces' senses play no part. `boolean::sectors::bounds_overlap` (the renamed `first_order_overlap`) reads each bound of one sector against the other's bounds through `within_curve_signs`, strictly: a curved bound against each curved bound's wall where it has one, else by its charged direction (`charged_side`); a straight pair by direction. `sector_overlap`'s opposite-sense (`direction_sense`) guard is gone, and so are `join::stands_on` and its decision `bool_rim_face_opposed`. `crescent` stays, reached only for the pairs of bounds `bounds_overlap` read along each other with no wall (an ellipse's) between plane faces, with no sense check. The aligned crescent of `a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose` builds every op at its closed form; its ∩ cells, and `review_4831_probes::p1`'s, build the seam form of TANG's `a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material` and are pinned there as witnesses until that row's typed refusal lands (the orchestrator's ruling on PR 8706). The later general form, one side reader that retires `crescent`'s ladder and `runs_into`'s parting loop, is noted on `a-tangent-curves-side-of-a-sector-bound-is-read-twice`.
