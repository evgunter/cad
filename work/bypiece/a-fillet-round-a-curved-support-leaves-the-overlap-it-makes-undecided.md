---
id: a-fillet-round-a-curved-support-leaves-the-overlap-it-makes-undecided
kind: issue
title: A blend that fills into a neighbouring piece over a curved support, or into a round piece, can leave the overlap undecided
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Finding

A concave blend is read against the other pieces of its assembly
(`face_beside`, `crates/sweep/src/blend/reach.rs`). An overlap is certain where
a point of the other piece lies where the reach is known to be all material the
band adds. Over a crease of two planes that is the whole reach, and a flat face
with straight edges is read there exactly (`crates/sweep/src/blend/reach/beside.rs`).
Two cases are not:

- **A curved support.** No part of the reach is known to be all material, so
  the only certain overlap is one where a corner of the other piece, or the
  middle of one of its edges, lies in the fill (`added_material`,
  `crates/sweep/src/blend/surgery.rs`), or where the piece holds the middle of
  the fill.
- **A round face, or a flat one with a round edge**, whose own edges are read
  at sampled places. A ball that dips a little way into the fill of a
  plane–plane crease can go undecided
  (`a_chamfered_cavity_meets_a_ball_island_where_the_oracle_says`,
  `crates/sweep/tests/blend_band_reach_oracle.rs`).

It is never said clear. The first is pinned in
`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`,
`a_fillet_round_a_curved_foot_says_what_it_reaches`.

**What is left of a rest beside such a fill can go unread** (2026-12-29, PR
11327). A post of radius 0.5 on a plate, its foot chamfered at 0.3, and a block
over x 0.5 to 0.8, y -0.5 to 0.3, half under the fill: `fillet(p) ⊔ q` records
the rest of the block on the plate, and the blend says the overlap and 11 pairs
unread, with no record of it.

## Owed

The part of the reach that is certainly added material, over a cylinder, a
cone, a sphere or a torus, as over a plane; and a point of a round face of the
other piece looked for in it. And the rest beside the fill on record.
