---
id: a-leaning-end-on-a-cone-beside-another-wall-refuses
kind: issue
title: A cone cut on a slant beside another wall does not open where the two end at different heights
status: open
opened: 2026-12-24
priority: P3
cost: M
refs: [a-wall-does-not-end-square-at-an-opening]
---

## Finding

Where a slanted plane cuts a cone, the wall ends on a patch between the cut
and its image on the inner cone (`cone_patch`, `crates/topo/src/square_end.rs`).
That patch is built where the cut goes all the way round, or where it runs
smoothly into the walls beside it. Beside a wall that ends at another height it
refuses:

> a cone beside it is cut on a slant and ends beside a wall that ends at
> another height: cut the opening square to the cone's axis

An example is a wedge of a cone with a slanted top. A wedge of a cone with a
flat top refuses too
(`a-wedge-of-a-cone-or-of-a-balls-zone-does-not-open-at-its-flat-top`), and for
the same reason: the inner edge between the two walls is a hyperbola.

## Done when

It opens with the wedges of that row, or where the joint is flat.
