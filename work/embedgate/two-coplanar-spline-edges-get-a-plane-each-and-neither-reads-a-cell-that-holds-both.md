---
id: two-coplanar-spline-edges-get-a-plane-each-and-neither-reads-a-cell-that-holds-both
kind: issue
title: Two shared spline edges in one plane get a plane each, and neither reads a cell that holds both
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

`injective::planes_through` (`crates/topo/src/injective.rs`) builds a plane near
each shared spline edge (`spline_plane`) and holds that edge and its ends to it
by the band. It holds no other edge: not a second shared spline edge in the same
plane, nor a conic or a line in it. So where one cell of a pair holds two
coplanar spline edges, one face's side on each, neither plane lists both, and no
plane parts the cell. Read off the code; no body has been traced to it.

Conics no longer have this fault: each conic's plane holds every other shared
conic to the band, and a conic's plane is not offered a spline.

## Fix

Offer every shared edge to the plane by the band, as conics are (`split_on`).
The value read along a face's own side then decides. It widens what certifies,
so it is a unit of its own, with the rows that the conics have: overlaps past ε,
and a face whose zero has no value read (`Unread::Row`), refuse.
