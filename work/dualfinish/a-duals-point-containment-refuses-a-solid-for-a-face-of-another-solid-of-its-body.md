---
id: a-duals-point-containment-refuses-a-solid-for-a-face-of-another-solid-of-its-body
kind: issue
title: A dual's point containment and role reads refuse a solid for a face of another solid of its body, which f64's walk of the selection never reads
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Found by the review of `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` (`boxfinish/piece-sort`).

## The finding

At a dual a role is its base's read on the body copied out (`AtRestPolicy::roles_at_base`, `topo::props`). The copy is of the whole body, and where the base refuses it, no role is read (`MassPropsError::BaseUncopied`).

So a dual refuses a solid's role, its point containment and its sort for a record of ANY solid of its body. `f64` reads only the selection's own faces.

On `pieces_dual_rows::a_needle_beside_a_pending_cube` (a needle a solid of its own, beside a cube whose surfaces are pending):

- `point_in_solid_of(needle, far)` at `f64` answers `Ok(Out)`, reading the needle's side off its own faces;
- at `Dual64` the same query refuses `PendingFace` for a face of the OTHER solid (`solid_contain::uncopied_refusal`).

The same holds for the piece sort: a solid's undecided shell refuses the sort for a pending face elsewhere in the body.

## Why the switch does not remove it

The switch (`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`) makes a dual's FINISH copy out once and run the base's. But a dual build's Booleans and splits read roles and point containment at the dual before any finish, and each such read copies the whole body. A body the base refuses to copy is refused at the finish anyway, so the difference is one of which door refuses first, and for which solid's record. It is never between building and refusing.

## The shape of a fix

Copy out only the selection's solid (its shells, faces, loops, edges and their links) for a role read, or read the role on a sub-body. The copy-out map has no per-solid entry today (`copy_out::copied_out`). The same per-solid copy would also cut the cost the switch row records: a copy per role read re-certifies the whole body.

- 2026-12-20 — moved from BOXFINISH to DUALFINISH by the track split (BOXFINISH log, 2026-12-20).


## Read 2026-12-26 (nothing run)

Still so. The dual's `AtRestPolicy::at_base` (`topo::props`) calls
`copy_out::copied_out(body, tol)` on the whole body and then asks the
question of the copy, and `roles_at_base` turns a refused copy into a
refusal for every selection. The selections reach `at_base` only inside
`RolesAsked`, after the copy is made, so a per-solid copy needs them (or
their shells) handed to `at_base` beside `asked`. `at_base` is generic over
the question (`lane_seal::AskedAtBase`), so one place to put it is a method
on that trait that says which faces the question reads.
