---
id: a-split-spline-seam-on-one-wall-never-joins-or-finishes
kind: issue
title: A spline seam on one round wall, split at a vertex that nothing else meets, refuses to join and to finish: the iso-family reading has no arm for a spline carrier
status: open
opened: 2026-12-27
priority: P3
cost: E
refs: [a-split-spline-edges-image-stands-a-turn-from-its-pieces]
---

Found by LATHE on main `2679730657`, beside the row that `refs` names.

## Finding

A round pin whose one seam is a spline on its wall. `Body::split_edge` cuts the
seam at a vertex that no other edge meets. `Body::join_edges` then refuses with
`JoinUndecided { reading: ChartClass(Image(ImageMismatch { image: Harmonic })) }`,
"a spline carrier has no {1, cos, sin, t} form; its image is the projected one",
and the body does not finish, by the same reading (`JoinUndecidedAtRest`). With
a straight seam the split joins back.

## Cause

`chart_iso_family` (`crates/geom-brep/src/pcurve_cache.rs`) answers `None` for a
spiric, and for a line or a conic that takes the general lane. It has no arm for
a spline, whose image is always the projected one, so the class derivation's
refusal leaves as an image that did not derive.

## Not weighed

With an answer of `None` the two pieces would finish as two edges and would not
join, though they hold one statement of one carrier. Joining them on that
statement is the other cure.

The same reading refuses a plain union, a cone's pocket filled again:
`work/sectarms/a-pocket-filled-again-on-a-cone-refuses.md` (P0).

## Ordinary booleans that reach it (SECTARMS, 2026-12-29)

A body cut by a rod and what the two share do not unite, and refuse with this
`ImageMismatch`: `(A ∖ B) ∪ (A ∩ B)`, `(A ∖ B) ∪ A`, `(A ∩ B) ∪ A`,
`(A ∪ B) ∩ A` and `(A ∪ B) ∖ (B ∖ A)`, for A a ball with its poles off the rod's
axis, a cylinder, a cone's frustum and a torus. With two more of the torus's they are 25 of 336 operations
at 1e-9. The poses are those of
`crates/sweep/tests/a_body_cut_by_a_rod_combines_again.rs`. The
first refuses in both orders, but for the torus, and the others in the one written.
