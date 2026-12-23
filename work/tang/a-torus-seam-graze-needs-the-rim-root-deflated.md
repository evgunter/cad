---
id: a-torus-seam-graze-needs-the-rim-root-deflated
kind: issue
title: A G1 torus chain declared a Seam stops at the graze of an edge leaving the rim: a torus×torus seam certifies no side
status: closed
opened: 2026-10-02
priority: P1
cost: M
closed: 2026-11-29
---


## What

The lily's stem chain (`crates/sweep/tests/mate7a_torus_rest.rs`,
`the_g1_tube_chain_declared_a_seam_stops_at_the_crossing_layer`): two
tube segments on rings 5 and 1.1, tube 0.06, meeting G1 along a shared
meridian circle. With the walls declared `Seam` and the junction discs
`Rest`, every seam verifies (`boolean::verify_seam_declaration`). Then
segment A ∪ segment B refuses `CurvedPierceUnsupported` on A's outer
equator circle (radius 5.06), against B's torus wall. That edge leaves
the rim, and it touches B's carrier there with a double root.

## Why the seam's cover does not reach it

C4's one-sided cover needs the parent carrier to lie in one closed side
of the target carrier. A torus × torus seam does not give that: past
the rim, the two tube centrelines diverge quadratically (≈ 0.355 s² at
arc length s), so each tube surface crosses the other's continuation
before s ≈ 0.58. So `boolean::tangency_certifies_side` withholds the
cover for a torus with a cylinder or a torus. The crossing found there
lies outside B's face trim, but the cover argues from carriers, not
trims. Forcing the cover's kind row (a local experiment) changes
neither order's refusal.

## What would build it

The circle × torus root lane (`geom_brep::curve_face::circle_torus`) could take the
verified seam as the licence for the double root at the rim end. It
would deflate that root and certify the remaining roots as it does
any other's. That is an edge-local certificate, sound where the global
side is not.

The lily's stem: `torus-declared-rest-lane-banked` item 3. The sibling
piece is `a-torus-meridian-lying-on-a-torus-is-unsettled`.

## Re-pointed from the D10 hold (2026-10-08)

Waits on `intent-stage4-is-built`, not on the whole program: the proposed fix takes the verified declared Seam as the licence to deflate the rim root (seam_certifies_side); declared seams retire at stage 4. (INTENT's re-homing of the parked rows, `work/intent/log.md`.)

## 2026-10-08: the meridian piece is landed (TANG, `tang/torus-meridian-lies-on`)

The rim semicircles now record as meridians lying on the partner torus.
So this row's graze is the only door in both orders: A ∪ B stops at A's
outer equator (radius 5.06), and B ∪ A at B's (radius 1.16), each
against the partner's torus wall. Forcing the KIND table's cover for
torus × torus (`boolean::tangency_certifies_side`, a local experiment)
changes neither refusal, so the fix this row names, an edge-local
deflation in the root lane, is still the route.

## Released by INTENT stage 4 E (`intent/s4-e-glue-on-zero`) (2026-10-09)

E makes the seam a verdict. The glue door declares a pair the witness lane verifies as a seam itself, including two faces ending on one circle (`crates/topo/src/boolean/glue.rs:98`, `tangency`, through `rim_wedge::shared_rim`). The licence the fix names therefore exists undeclared too. The graze is unchanged: `the_g1_tube_chain_declared_a_seam_stops_at_the_crossing_layer` still pins `CurvedPierceUnsupported` (`crates/sweep/tests/mate7a_torus_rest.rs:940`). The fix stands: an edge-local deflation of the rim root in the circle × torus lane, licensed by the verified seam.

## 2026-10-10: the fixture stops earlier now (CONTACTHOLD, `contacthold/tangent-locus`)

The seam "verified" only because `contact_verify` subtracted the
jet schedule's span bound (1.21 m on this meridian rim) from each
sample's residual. With the verify side carrying it, the declared
seam escalates at the witness lane (`contact_tangent_on_1`), before
the graze, in both orders. The test is re-pinned as
`the_g1_tube_chain_declared_a_seam_escalates_at_the_witness_lane`.
Reaching the graze again waits on
`a-torus-meridian-rims-span-bound-is-wider-than-the-band`.

## Parked on INTENT stage 4 (2026-10-12)

This row acts on declared contacts: a declared `Seam` / `Rest` pair, or a declared tangency. D10's stage 4 retires the declared pairs, the undeclared refusals and the stored tangent-joint flags, so widening it now would widen a path D10 is removing. It is parked on `intent-stage4-is-built` and is re-read against the built code when that row closes (TANG orchestrator).

## The D10 hold has lifted (2026-11-03)

`intent-stage4-is-built` closed on 2026-10-24, and INTENT closed on
2026-10-30 with D10's umbrella row (#6103,
`docs/doc-ledger/intent-leaves-the-tracker.md`), so the stage-4 parking
above no longer stands. The row still waits on
`a-torus-meridian-rims-span-bound-is-wider-than-the-band` (open); when
that lands, its first step is the re-read against the built code.

## Closed (2026-11-29, TANG, `tang/tangent-witness-limb2`): moot

Re-read against the built code, as the row asked. The graze is no
longer reached by any operation on the fixture, so there is nothing for
a deflated rim root to license:

- The G1 tube chain glues its shared meridian as a rim JUNCTION (the
  routing's π seam, opposite departures, both rim edges convex), not as
  a tangency, so the meridian's witness lane is never asked
  (`crates/sweep/tests/mate7a_torus_rest.rs`,
  `the_g1_tube_chain_is_one_bent_tube`: `rim_door` reads `Junction` on
  both torus walls). A ∪ B and B ∪ A each build one solid at the two
  segments' Pappus volumes' sum, tier 3 and 3′ sound.
- ∖ and ∩ on the chain pass the crossing layer and refuse at the
  fallback's extent (`subtract_and_intersect_on_the_torus_rest_fixtures`:
  `FallbackExtentUnsupported` in every order), not
  `CurvedPierceUnsupported` at the equator's graze.
- Measured on this branch (the tangent witness reading C2's limb 2) at
  ε 1e-9, 1e-6 and 1e-12: all three `mate7a_torus_rest` chain rows pass
  (`the_chain_fixture_is_g1_with_one_shared_rim`,
  `the_g1_tube_chain_is_one_bent_tube`,
  `subtract_and_intersect_on_the_torus_rest_fixtures`).

The fallback extent the ∖ and ∩ rows stop at is
`a-declared-seam-subtract-and-intersect-stop-at-the-fallback-extent`'s
class, not this row's.

