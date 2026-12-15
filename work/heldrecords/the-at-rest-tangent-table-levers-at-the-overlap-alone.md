---
id: the-at-rest-tangent-table-levers-at-the-overlap-alone
kind: issue
title: The at-rest tangent table levers its arms at the overlap alone, below the meet a record's touch is consumed over
status: closed
closed: 2026-12-15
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

## 2026-12-15 — built (PR 9314, `heldrecords/at-rest-table-reach`)

The census reads a face pair's tangency at rest with its lever arms over
the two faces' meet, as the glue door does, and through the review's
MAJOR-1 the C4 table's second order is levered across the locus, not
along it, at the door and at rest alike. Along a line, and round a
coaxial circle, the two carriers do not part, so the sagitta's arm is
the meet's farthest distance from the locus
(`contact_verify::TouchReach`, built once by `boolean::touch_reach`);
every other arm keeps the meet's diameter. `tangent_pair_at_rest` reads
the meet once and carries the reach on `RestTangent::Locus`, so the
table at rest has no recompute and no fallback; the public
`tangent_pair_relation` refuses where a face has no cover.

The two-rod strip was traced first: it is the glue door's table, the
pair meeting only along a seam, and main refused it before PR 8724 too.
With the transverse lever the door's table passes it, and the refusal
moves to the sector side reading at the seam phases (0, 0) and (0, π/2),
filed P1 as `two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase`.

Pins: a disc 3e-5 thick on the plate confirmed at rest, joined directly
and through a fold step's given verdict (red with the reach removed),
and the same-solid near-equal bore re-derived: a bore parting by under a
band escalates whatever its height or span (red with the second order
levered at the meet's diameter), and one parting by four bands reads
the defect. Measured over topo, editor-core and sweep at the default ε
and 1e-12 (slow set): no verdict moved on the suite.
