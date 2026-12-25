---
id: a-union-of-two-cone-collars-and-a-post-depends-on-member-order
kind: issue
title: Two stacked collars of one cone united with a post through the upper one have 11 faces in four member orders and 10 in the other two
status: closed
priority: P1
cost: M
opened: 2026-12-24
closed: 2026-12-25
---

## Witness

Two full revolves of height 2 about `z` with their seams at the angle 0,
radii 1.2 to 1.0 and 1.0 to 0.8, the second standing on the first, and a
block from (-2, 0, 1.5) to (0, 2, 5), as three members of one union. Listed
(upper, post, lower) or (post, upper, lower) the body has 10 faces and no
seam on the upper collar's wall. In the other four orders it has 11, the
seam the post opened standing between two pieces of that wall, and other
names. The volume is the same. This is against `docs/DESIGN.md`
`[operations.operators]`. Main refused those four orders
(`SeamSidesShape::InsideOneParent`) and built the two, before the branch of
PR 10527.

## Why

Where the post meets the upper collar before the lower one arrives, that
wall is a run of its own and merges whole. Otherwise its two pieces lie in
one run with the lower collar's wall, which closes the period, so the run
is skipped. On a cylinder or a torus the merge then glues the part the seam
divides (`Body::wrap_parts` in `crates/topo/src/merge_faces.rs`). It does
not on a cone, where a run may also be skipped for an edge that dangles at its
free end. That is a choice and no missing read: the merge can tell a free end
from the apex (`Body::plan_strut_prune` in `crates/topo/src/strut.rs`), and
PR 10527 left cones as they were (`Body::prunes` and `Body::wrap_parts` ask
for a chart with no singular point). Without that gate a cone could take the
cylinder's rule, under which two collars and a post give one result in
every order. Three collars do not, on a cylinder either:
`work/topo/a-unions-stacked-coaxial-walls-finish-as-one-face-or-two-by-member-order.md`.

## Closed (2026-12-25)

By the same change (`crates/topo/README.md`, `[topo.seams]`): a cone is asked
whether its wall winds, as a cylinder is, and keeps an edge only where its
free end is the apex. All six orders have 10 faces and one set of names, and
three stacked collars with a post agree in all 24. The door test is
`two_cone_collars_and_a_post_name_alike_in_every_order`.
