---
id: two-flat-faces-side-by-side-are-read-by-two-copies-of-one-argument
kind: issue
title: Whether two flat faces share a place is argued twice, by the census and by the shell
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Two regions of a plane share a place where their outlines meet, or where one
lies inside the other. `topo` argues so twice:

- `apart_in_plane` (`crates/topo/src/census/in_plane.rs`): every two edges
  apart, and a point of each loop outside the other face. For two faces on one
  plane, or one that stands to the other's.
- `Facing::parted` (`crates/topo/src/shell/in_plan.rs`): the same, for two
  faces in two planes seen along a normal. It halves curved edges, which the
  census reads by one cover each, and it says whether what kept it from an
  answer was a touch or a reading in the band.

And the other way round, that some point lies inside both, by
`planar_interiors_meet` (`crates/topo/src/census.rs`) and `Facing::over`.

*Why they are two.* PR 12362 wrote the second. The first reads in space and on
the census's own snapshot, and takes a pair for unread where the second refuses
it by cause.

*What closes it.* One reader of two outlines in a plane, with the halving, that
both ask. The census would then part two coplanar faces whose curved edges run
near each other, which it leaves undecided now. Not tried: what that does to its
`BAD` counts, and to its time.
