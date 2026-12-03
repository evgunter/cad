---
id: a-census-overlap-corner-reads-a-tied-corner-at-first-order
kind: issue
title: The census's overlap corner reads a corner whose two sides leave along one ray at first order, where a whole turn but a horn reads as holding nothing
status: open
opened: 2026-12-03
priority: P3
cost: S
---


## What

Found by `embedcorner/tied-vertex` (PR 8097), its sweep for corner
readings that take a tied corner at first order. `crates/topo/src/census.rs` (`holds`, near :1849, under `OVERLAP_CORNER`) asks
`validate::wedge_holds_named`, which reads each sign at first order.
Where a corner's two bounds leave the point along one ray, the turn
reads Zero (or in band), and Zero is read as a straight or cusp wedge
holding nothing. That is right for a horn and wrong for the whole turn
but a horn, which holds every side apart from its ray: the census would miss
a side inside such a corner. In band it escalates, where the second
order would decide.

Tier 3's pinch corner now reads such a corner one order down
(`validate::ray_pair`, `wedge_holds_tied`); this caller does not. No
measured body is known to reach it (a whole-turn-but-horn corner at a
point another side leaves is a crossing).

## The shape to give

Hand `wedge_holds_tied` the pair readings `validate::ray_pair` gives,
as `pinch_corners_at` does, where the sides are half-edges of the body.
