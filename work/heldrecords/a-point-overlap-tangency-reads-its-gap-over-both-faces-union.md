---
id: a-point-overlap-tangency-reads-its-gap-over-both-faces-union
kind: issue
title: A tangency whose faces' extents along the line meet at a point reads its gap over both faces' union, refusing a long rod on a plate's edge
status: open
opened: 2026-12-14
priority: P2
cost: M
---


Found by the delta review of PR 8724 (`heldrecords/glued-meet`, MINOR-A,
2026-12-14).

## What

`boolean/mod.rs` `verify_distinct`: where the two faces' extents along
their tangent line meet along a length, the glue door's table reads the
overlap (PR 8724). Where they meet only at a point or not at all, it
still reads `line.span`, the union of both faces' extents, at the
union's own extent. No touch along the line is recorded there
(`locus_through_both_faces` requires a length), and the class is used
by `sectors::tangent_lump` at the shared vertex. But the table's touch
row reads the gap at every station of the union, so a lean the meet
tolerates reads as a gap where only one face is.

## Witness

A plate (−2..298)×(−2..2)×(0..1) and a rod of radius 0.5 about (0, 2.5),
standing on the plate's top edge (z from 1), leaning ε/150 about x
toward the plate's y = 2 face: their extents along the ruling meet at
z = 1. At the default ε, on PR 8724's head:

- the rod 300 long refuses `Escalated(Coincidence(Contact))`,
  `contact_tangent_gap` −1.003e-9, the gap about 150 up the rod;
- the same pose with a rod 1 long builds.

On main (`98ddaa2650`) both refuse earlier, `Escalated(Coincidence(TangentLocus))`
on `pc_axis_plane_parallel` (−2.20e-9 and −1.99e-9), the carriers read
over the union. So the PR moves the short rod to built and leaves the
long one refused; nothing it built before refuses now.

## Owed

Decide what a point-overlap tangency's table reads: the class is used
at the shared vertex alone, so its stations may belong at the meet (the
door's reach), not the union; measure, since this arm carries the 13
rows a pad-widened point overlap reddened in PR 8724's first attempt
(stacked rods, `reach_continuation`, `join2_r2_probes`,
`glued_pair_rows`).
