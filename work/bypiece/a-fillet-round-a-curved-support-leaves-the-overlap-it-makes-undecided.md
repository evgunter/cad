---
id: a-fillet-round-a-curved-support-leaves-the-overlap-it-makes-undecided
kind: issue
title: A fillet round a post that fills into a neighbouring piece says the overlap undecided unless a corner of the piece lies in the fill
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Finding

A concave fillet is read against the other pieces of its assembly
(`beside`, `crates/sweep/src/blend/reach.rs`). An overlap is certain there only
where a point of the other piece lies where the reach is known to be all
material the band adds. Over a curved support no part of the reach is known to
be, so the only certain overlap is one where a corner of the other piece lies
in the fill (`added_material`, `crates/sweep/src/blend/surgery.rs`). A wall
that runs into the fill between its corners is said undecided.

- A post of radius 0.5 on a plate, its foot rounded at 0.3, beside a block
  whose wall stands at `x = 0.55`: undecided. The fill reaches 0.8 from the
  axis, so the two overlap.
- A ball that dips a little way into the fill of a plane–plane crease can go
  undecided too (`a_chamfered_cavity_meets_a_ball_island_where_the_oracle_says`,
  `crates/sweep/tests/blend_band_reach_oracle.rs`).

It is never said clear. The first is pinned in
`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`,
`a_fillet_round_a_curved_foot_says_what_it_reaches`.

## Owed

The part of the reach that is certainly added material, over a cylinder, a
cone, a sphere or a torus, as over a plane; and a point of a round face of the
other piece looked for in it.
