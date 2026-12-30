---
id: a-split-spline-seam-on-one-wall-never-joins-or-finishes
kind: issue
title: A spline seam on one round wall, split at a vertex that nothing else meets, refuses to join and to finish: the iso-family reading has no arm for a spline carrier
status: closed
opened: 2026-12-27
closed: 2026-12-29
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

## Closed

The pieces are joined on their statement (`edge_join::spline_corner`): two
stretches of one stated carrier that meet end to end are one edge, and the seam
comes back with its own carrier and interval. A spline beside any other curve in
one chart is a corner where the two definitely turn, and refuses by name where
they run on into each other. Rows:
`a_spline_seam_on_a_round_wall_is_cut::a_split_turning_seam_joins_back` and
`a_ruling_that_a_spline_carries_on_refuses_to_join`.
