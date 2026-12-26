---
id: arcs-nearly-on-one-circle-refuse-a-sweep-without-saying-so
kind: issue
title: A sweep past two arcs drawn nearly on one circle refuses without saying that they nearly share it
status: open
opened: 2026-12-26
priority: P3
cost: S
---

`path_sweep` (`crates/sweep/src/path_sweep.rs`) builds consecutive arcs
about one axis as one wall and arcs about two axes as two, and refuses
with `CoaxialUndecided` where it cannot tell. Two arcs that an author
draws on one circle, with coordinates written to about the tolerance, land
there: at ε = 1e-9, of 60 random circles of radius 0.05 to 1.05 drawn as
two arcs of 0.1 to 1.1 rad with coordinates rounded to 1e-9 m, the sweep
refuses 44 of 56 written as `Bulge` and 5 of 58 written as `Center` (the
rest refuse as paths). Rounded to 1e-10 m it refuses 7 of 60 and none.

The refusal asks "whether leg 2 turns about the previous leg's axis" and
offers to move the geometry. It does not say that the two arcs nearly
share a circle, or that drawing them as one arc, or giving both the same
centre, settles it.

Found by the review of PR 11479. The refusals are the same with and
without that change.
