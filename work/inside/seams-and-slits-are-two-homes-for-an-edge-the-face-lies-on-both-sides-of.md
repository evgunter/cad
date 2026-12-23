---
id: seams-and-slits-are-two-homes-for-an-edge-the-face-lies-on-both-sides-of
kind: issue
title: An edge the face lies on both sides of has two homes: surface_cycles drops seams, region::mark_slits marks slits, and the planar readers see neither
status: open
opened: 2026-12-10
priority: P3
cost: M
---

Found in the review of PR 8919 (lane `inside/region-arc-unsettled`).

## What

The face lies on both sides of an edge in two shapes, and each has its
own home:

- **a seam, a wrap edge or a spur**: one edge, both its half-edges in
  the face's loops. `surface_boundary::surface_cycles` drops it, so the
  curved region doors never see it (`region::boundary`'s doc);
- **a slit**: two coincident edges, one arc's copies run opposite ways,
  as the parting builds them (`boolean/slit.rs`). `region::mark_slits`
  marks them, and the region doors read them in the boundary pre-pass
  alone.

The planar readers see neither rule. The planar loop walk and the chart
region count crossings by parity, so a seam's or a slit's two crossings
cancel there by construction; the solid door's running count sums a
twin pair to zero. These are three different reasons for one fact.

## The repair

Decide whether "an edge the face lies on both sides of" gets one home:
a boundary view that names each such edge or pair once, which every
reader consumes, instead of a drop in one place, a mark in another, and
arithmetic that happens to cancel in a third. At minimum, state the
rule once and have each reader cite it.
