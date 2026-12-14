---
id: the-at-rest-tangent-table-levers-at-the-overlap-alone
kind: issue
title: The at-rest tangent table levers its arms at the overlap alone, below the meet a record's touch is consumed over
status: open
opened: 2026-12-14
priority: P1
---


Found by the delta review of PR 8724 (`heldrecords/glued-meet`, MINOR-B,
2026-12-14).

## What

`boolean/mod.rs` `tangent_table_at_rest` → `contact_verify::tangent_locus_relation`
passes no reach, so the C4 table caps its lever arms at the overlap's own
extent (`contact_verify::table_extent`). The glue door, since PR 8724,
caps them at the larger of that extent and the two faces' meet's
diameter (`common_reach`, `ExtentBall::diameter`): the extent the touch
is used over (`crates/topo/README.md`, tier 3′). A record that reaches
rest by a route other than the door that decided it (a fold step's
given verdict, a merge, an import) is therefore certified below its
consumed extent. The review's mutant M3, the overlap's extent alone at
the door, under-reads `sweep review_4831_probes::p10_the_sliver_family`
at h = 3e-5. Door-glued pairs still confirm at rest, because the door
levers at least as far as the census.

## What was tried (PR 8724, not landed)

- The fix is small: a crate-internal `tangent_locus_relation_within`
  taking the reach, and `tangent_table_at_rest` passing `common_reach`
  for a line locus (not a circle, which the door levers at the circle's
  own extent). It builds.
- No pin was found cheaply. Two internally tangent walls sharing a
  3e-5 strip (`p10`'s geometry) leave no face–face record in an n-ary
  union. Two rods touching externally along a ruling, one 3e-5 tall,
  refuse in every member order (`a,b`, `a,c,b`, `b,c,a`) with
  `Escalated(Coincidence(Contact))`, `contact_tangent_second_order`
  1.8e-9 = κ_rel·h²/2 at κ_rel = 4: levered at the strip, not the meet.
  Two faces that only touch share a degenerate meet box, so
  `of_cover_boxed` may not widen the lever there. Which reading refuses
  (the door's table or the gate at rest) was not traced.
- Not measured.

## Owed

Give the at-rest reading the door's reach where the meet is derivable,
with a record that reaches rest by a non-door route as its pin; trace
the two-rod strip's refusal first; then measure over topo, sweep and
editor-core.
