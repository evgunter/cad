---
id: no-body-row-holds-the-rate-under-a-plane-between-the-faces
kind: issue
title: No finished body pins the composed rate under a plane between the faces: a creased pair is read under a carrier, and the sum put back turns no body row red
status: closed
closed: 2026-12-14
opened: 2026-12-01
priority: P2
cost: M
---

**Closed: superseded** (2026-12-14): the rate it asks a row for (the sine composed under a plane between the faces) is not read on the head: beside what two faces share the question asks distances (`topo::clearance::part_distance`), not a rate.


Found by `embed/near-run`'s mutants. The embedding question's rate
beside a shared cell is the sine of the angle between the two faces,
one from a right angle on (`injective::Opening::sine`,
`crates/topo/src/injective.rs`), where it was the two faces' sines
summed. With the sum put back (`if false` for the right-angle arm, and
`a + b` for the composed sine), the unit rows turn red
(`a_wide_wedge_reads_one_under_the_plane_arm_and_its_sine_under_the_carriers`,
`the_pairs_rate_is_the_sine_of_its_angle_and_each_side_is_its_enclosures_sign`)
and **no finished-body row does**.

Measured on the body built to hold it
(`near_run_bodies::rows::a_wall_whose_foot_passes_under_a_band_beneath_its_shared_edge_is_never_certified`,
`crates/topo/src/near_run_bodies/rows.rs`: a wall at a right angle to
the next, hanging a fraction of the band over its foot): with the sum
back the pair refuses at 0.5, 0.72, 0.8, 0.9 and 0.97 of the band and
holds at 1.05 and 1.2, exactly as without it. The shared edge is a
crease, so `departure` reads the pair under one face's carrier
(`Opening::Off`), where nothing is summed, and a pair stuck there
refuses before a plane between the faces is tried.

A plane between the faces (`Opening::Between`) decides only where the
carrier arm is barred: a tangent seam near, one face against itself, or
a vertex shared alone.

**What to do**: a finished body, built by Euler ops, on which
`Opening::Between` is the reading that decides and a part of one face
stands between `1/√2` and one band from the other at a right angle (or
the like past it): never `Embedded`, and red with the sum put back.
A pair that shares a vertex alone is the likeliest (its angle is the
row
`the-angle-between-two-faces-at-a-vertex-shared-alone-is-not-stated`).
