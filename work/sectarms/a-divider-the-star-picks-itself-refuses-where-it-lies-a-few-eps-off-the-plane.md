---
id: a-divider-the-star-picks-itself-refuses-where-it-lies-a-few-eps-off-the-plane
kind: issue
title: A box cut by a plane tilted a few eps refuses: the star splits a straight corner at its bisector and escalates on that direction
status: closed
opened: 2026-12-24
priority: P0
cost: E
closed: 2026-12-24
pr: 10478
---

A box 2 × 2 × 3, cut across its middle by a plane tilted by a few ε (normal
`(a, 0, 1)`), refuses for `a` of 1, 2, 3 and 5 ε, and builds at 0, 0.3, 9
and 30 ε. It does so at ε 1e-6, 1e-9 and 1e-12 alike:
`SliverSector { reading: Escalated }` on `EntersRead::Enters`, with a
margin of `1.5·a`. A loft whose wall bulges widest at the cut refuses the
same way where the plane is 3 to 9 ε from the widest place, from the split
and, as `Escalated { decision: Coincidence(SectorSide, Moot) }`, from the
boolean on both sides (a square barrel, half-widths 1, 1.4, 1.4, 1 at
z = 0, 1, 2, 3).

**Why.** The plane crosses the edge squarely, so nothing about the solid is
in doubt. The vertex the crossing leaves has a straight corner on each
face, up the edge and down it, and `Star::walk` cuts a straight corner at
`n × b̂`, square to the edge
(`crates/geom-brep/src/sector_shape.rs`, `corner_shape`). That direction is
the kernel's own choice, and here it lies a few ε off the plane, where its
side reads in the band and is refused
(`crates/topo/src/splitting/neighborhood.rs`, `bound_reading`).

**A way.** `sector_shape`'s docs say that any interior direction with both
sub-angles under a half-turn serves. So a divider whose side reads in band
of the datum can be drawn again, away from the datum's trace in the face
(45° toward either edge, say), and its side is then a definite one. The star
is shared, so one change serves both engines.

## Read 2026-12-26 (nothing run)

Can the star draw the divider away from the datum where it is drawn today? By
reading, no: `Star::walk(body, vertex, tips, band)` and `corner_shape` are
given no plane and no partner. The split walks the star first and reads each
bound's side after (`bound_reading`), and the boolean's `Star::walk` calls in
`crates/topo/src/boolean/sectors.rs` pass no partner either.

- So either the walk takes a datum, or a divider is drawn again after its side
  reads in band. The walked star keeps enough to tell which bounds these are
  (`Leaves::Divider`).
- `sector_shape`'s straight arm also picks `n × b̂` for a corner in the band of
  straight, so "45° toward either edge" keeps both parts under a half turn
  there too.
- The same function's reflex arm (`−(â + b̂)`) and the walk's quarters of a
  slit tip are the kernel's own choice as well, and likely refuse alike.
- `work/splice/a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner.md`
  is the same choice of ray, in band of a partner's edge instead of a plane.
  A redraw that knows only a plane would not serve it.
- A step after the walk does take the datum on both sides:
  `Star::refine(datums, band)`, called with the plane in
  `splitting/neighborhood.rs` and with the partner's faces in `build_sectors`
  and `pair_sectors` (`sectors.rs`). It only adds cuts today.

## Closed (2026-12-24, PR 10478)

`star::place` cuts such a corner again, clear of the plane. The box builds
at every tilt above
(`a_divider_stands_clear_of_its_partner::a_box_splits_across_at_any_small_tilt`),
and the barrel at 3 and 9 ε either side of its widest, from the split and
from the boolean
(`a_plane_splits_a_loft::a_barrel_cut_beside_its_knot_is_two_halves`).
