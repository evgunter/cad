---
id: a-census-overlap-corner-reads-a-tied-corner-at-first-order
kind: issue
title: wedge_holds_named's two callers outside tier 3 (the census's overlap corner, the split's cone corner) read a corner whose two sides leave along one ray at first order, where a whole turn but a horn reads as holding nothing
status: closed
opened: 2026-12-03
closed: 2026-12-24
priority: P3
cost: E
---


## What

Found by `embedcorner/tied-vertex` (PR 8097), its sweep for corner
readings that take a tied corner at first order; the dual review
consolidated the two filings into this one row. Two callers ask
`validate::wedge_holds_named`, which reads each sign at first order
(it hands `wedge_holds_tied` no pair readings, `TiedPairs::UNREAD`):

- `crates/topo/src/census.rs` (`holds`, near :1849, under
  `OVERLAP_CORNER`): the census;
- `crates/topo/src/splitting/section_cones.rs` (near :199, under
  `CONE_CORNER`): the split's cone corners (SPLITDOOR's ground; its
  row `the-splits-cone-corner-reads-a-tied-corner-at-first-order` is
  closed into this one).

Where a corner's two bounds leave the point along one ray, the turn
reads Zero (or in band), and Zero is read as a straight or cusp wedge
holding nothing. That is right for a horn and wrong for the whole turn
but a horn, which holds every side apart from its ray, so a side
inside such a corner is missed; in band it escalates where the second
order would decide. Tier 3's pinch corner reads such a corner from the
tie tier 3 keeps (`validate::TieReads::ray_pair`, `wedge_holds_tied`).
No measured body is known to reach either caller with one.

## The shape to give

Hand `wedge_holds_tied` the pair readings `TieReads::ray_pair` gives,
as `pinch_corners_at` does, where the sides are half-edges of a body
whose tier-3 facts the caller holds. The census's line wedges
(`strictly_inside`, `LINE_WEDGE`) read an edge's wedge, not a vertex's
corner, and are not this row's.

## Closed

`wedge_holds_tied` and `TiedPairs` are gone, and so is what they were
proposed to carry. Both callers read `geom_brep::claim::corner::corner_holds`,
which orders two edges along one ray by the side of the other each first
stands on, so a whole turn but a horn holds the edges that stand in it
(rows `claim::corner::rows::a_corner_between_two_arcs_holds_what_runs_between_them`).
A corner whose two bounds run together, `Holds::OneBound`, is not read as
holding nothing in the census: it refuses there. In the split's cone corners
it holds nothing, and the other corner at the point reads what crosses it.
