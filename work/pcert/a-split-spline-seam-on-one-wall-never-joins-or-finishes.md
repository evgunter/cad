---
id: a-split-spline-seam-on-one-wall-never-joins-or-finishes
kind: issue
title: A spline seam on one round wall, split at a vertex that nothing else meets, refuses to join and to finish: the iso-family reading has no arm for a spline carrier
status: closed
opened: 2026-12-27
closed: 2026-12-30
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

## Mended (2026-12-30, PR 12243): the pieces join on their one statement

`chart_iso_family` answers `None` for a spline whose image is the projected one, and the
edge join (`edge_join::joined_at`) then reads whether the two pieces are one carrier, as
it does for a locus that a pair leaves open. A split seam joins back, and until it is
joined the body refuses to finish, as with a straight seam
(`a_split_seam_joins_back`, `crates/sweep/tests`). Two splines stated apart that meet at
such a vertex refuse the join by name, as they did.

An elbow notched on one side of its bend met the same refusal at its union, at a corner
and not at a split: the notch's outline stays on the bend as a fitted edge and a circle,
and a vertex that those two alone meet at was asked for the family of each. It is no
joinable vertex, and the union builds.
