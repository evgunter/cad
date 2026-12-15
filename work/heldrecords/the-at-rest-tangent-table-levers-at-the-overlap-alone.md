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
the two faces' meet, as the glue door does. The C4 table's
orientation and first-order arms keep the meet's diameter. Its
second-order arms (so, the deferred reading, the crescent and the bend)
are levered at the reach, from the locus, of the region both faces
occupy, at the door and at rest alike
(`contact_verify::TouchReach::across`, built once by
`boolean::touch_reach_of`). Along a line, and round a coaxial circle,
the carriers do not part, so the meet's length along the locus is no arm.

The first pass of this PR levered `across` at the meet's far range from
the locus. The delta review (MAJOR-1) found that loose: `Cover::meet`
folds `range_about` to the lesser of the two whole parts' ranges, not the
reach of what they share. So a bore whose two sheets overlap in a narrow
offset window read the second order over the wider sheet and decided a
cusp. `geom_brep::cover_reach_about` now caps that range by the meet's
box in axes aimed along the locus. Pins:

- topo census
  `a_near_equal_bore_in_one_solid_reads_its_second_order_across_the_ruling`,
  offset-window cases, escalate at 1e-3, 1e-2 and 0.1 shared; red with no
  box cap.
- topo `the_glue_door_reads_a_near_equal_bores_second_order_where_both_sheets_are`,
  the same at the door; red under `across = whole` and with no box cap.

`tangent_pair_at_rest` reads the meet once and carries the reach on
`RestTangent::Locus`, and the door carries its meet once too. The public
`tangent_pair_relation` refuses where a face has no cover. The callers
with no reach (the surface-level door, degenerate overlaps, and the rim
arm's `bend_changes_sign`) lever at the overlap's own extent, as
`contact_verify::table_extent` lists.

The two-rod strip was traced first: the glue door's table refuses it.
At seam phase (0, 0) the faces meet only on the ruling, and the door
refuses it in band at every height. At (0, π/2) the sector side reading
refuses. Both are on the P1 row
`two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase`.

Other pins: a disc 3e-5 thick on the plate, confirmed at rest, joined
directly and through a fold step's given verdict (red with the reach
removed). The same-solid near-equal bore: a bore parting by under a band
escalates whatever its height or span (red with the second order
levered at the meet's diameter), and one parting by four bands reads the
defect.

Measured on the box-capped head (`e5b6f95928`, probe against merge base
`6c34ee4217`): kissing cylinders whose seams lie on the touching ruling
refuse at the door with margin 0, because the half-wall pair that meets
only on the ruling has no arm across it. Sweep reds at the default ε for
`a_*` went 17 → 33; at 1e-12, `[h-q]` went 6 → 9 and `[r-z]` went 1 → 9. This
is a design fork (each face's own reach against the meet's), reported to
the orchestrator. The PR does not land as it stands.
