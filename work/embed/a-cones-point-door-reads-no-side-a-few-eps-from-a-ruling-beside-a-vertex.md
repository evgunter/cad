---
id: a-cones-point-door-reads-no-side-a-few-eps-from-a-ruling-beside-a-vertex
kind: issue
title: A cone's point door reads no side for a station a few ε from a ruling's plane beside a vertex, so a set cleared of every stop is undecided
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Found by `embed/near-region-singular-charts` on the body two tipped cones share, with the rest ask wired in a scratch merge.

**The witness.** `a_cone_apex_meets_a_vertex::the_body_two_tipped_cones_share_is_refused_within_a_few_splits` (`crates/sweep/tests/a_cone_apex_meets_a_vertex.rs`), f64, ε 1e-9: edge `4v3` (a circle) against the cone face `6v5`, just past its head.
- `near_region_lifted` (`crates/topo/src/cell_region.rs`) clears all of the face's stops of the set, and each stop carries a certified error, so the station is placed at the band `(ε/2, ε)`.
- The station stands 9.18e-9 from the nearest vertex and 1.8e-9 from the plane `y = 0`.
- The door (`crates/topo/src/ruled_region.rs`) refuses: `Escalated` on `bool_ruled_region_component`, its margin the enclosure `±7.4e-9`. At the band `(ε, K·ε)` it refuses sooner, on `bool_contact_vertex`.
- Edge `6v3` against the same face, its mirror image, refuses on the same row at `±3.1e-9`.

The direction is safe: no side is named. The rest is `Undecided Cuts`, and it needs the station's side.

**The cause (2026-12-23): two rulings that meet only at the apex.** Read path by path on `embed/trim-error-without-locus` with main and the rest ask merged. The station lies on the parallel through the vertex, since `4v3` is an arc of that parallel, 9.8e-9 round it from the vertex. Edge `20v1` is the ruling from that vertex to the apex.
- **The parallel legs**, both ways, are read without a refusal. The station's parallel runs through the vertex, so I expect their closest crossing to be that vertex, which names no side; that last step was not printed.
- **Every leg along the station's own ruling** is refused against `20v1`. The two rulings are about 1e-8 rad apart and cross only at the apex, so rounding puts the crossing anywhere within a few ε along them: that is the enclosure. The row asks which ruling the crossing lies on, and at the apex it lies on both.

So it is neither the station's box nor a far origin. It is no part of the near-stops question either: every stop of this face carries an error, and the station is placed at it.

**What would mend it.** Two distinct rulings of one cone meet at the apex and nowhere else. An edge along a ruling, decided off the leg's ruling at the station, has no crossing with the leg short of the apex, and a leg toward the apex ends there open. `region::landings` could answer *no landing* for that pair from the kinds alone, with no search.

**What the argument has to hold for (EMBED orchestrator, 2026-12-23).** The edge as stored is a line within its error of a ruling, not a ruling. At 1e-8 rad an error of 1e-9 moves its crossing with the station's ruling by up to 0.1 along it, so on the leg toward the apex the kinds alone do not say there is none. On the leg away from the apex the edge lies wholly behind the station. The unit is `embed/cone-door-two-rulings`.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a mistake is a silent wrong side, in the door every curved placement on a cone asks, on a short argument.
