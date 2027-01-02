---
id: main-red-a-spheroid-lanterns-edge-does-not-certify
kind: issue
title: Main red (the slow set): tier 3 refuses the lantern of spheroids, whose edge's stored curve does not certify
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P2
cost: E
---

A slow row of `sweep`, red on plain main `4c336bbfb19` and `365fdae3026` at each of ε 1e-9, 1e-6 and
1.37e-12, alone (`cargo nextest run -p sweep --test all --ignore-default-filter -E
'test(tier_3_answers_a_spheroids_body)'`):
`a_spheroid_face_is_read_at_rest_as_its_spheres::tier_3_answers_a_spheroids_body_as_its_spheres`
(`crates/sweep/tests/a_spheroid_face_is_read_at_rest_as_its_spheres.rs:115`):

    assertion `left == right` failed: lantern
      left: ["an edge's stored curve does not certify against its faces: the kernel cannot yet check an edge of this kind"]
     right: []

So the lantern whose sphere is restated as a spheroid is refused at rest, where the lantern itself is
not. The ball, the bands and the dome before it in the row's list agree. The three bodies after it
are not reached.

**What turned it (read, not yet run): RESTFRONT's PR 10868** (merge `a314e535e3c`). It turned between
`0a429e6f53a` and `4c336bbfb19`. Since that PR a revolve states a latitude rim as a shared row of both
its walls (`sweep::swept::rest_shared_row`). The row's admission rule, `wall_row`
(`crates/geom-brep/src/description.rs:616`), takes a plane, a cylinder, an elliptic cylinder, a cone, a
sphere or a torus, and has no arm for a spheroid. The test builds the lantern on a sphere and then
restates the stored surface as a spheroid of equal radii, under the rim's stored row, so the certificate
finds an image on a wall that the rule does not admit.

**A body revolved as a spheroid is not refused.** Its build asks the same rule, gets no row, and stores
the witness crossing as before. `a_spheroids_revolve_is_at_rest` passes at 1e-9 with that PR merged in:
bands between two planes and between two cones, domes and whole spheroids, full turns and wedges.

**It is not an edge whose faces run on within the band.** The lantern's sphere and cone lean about 8°
apart at the shoulder, and its sphere meets the base at a right angle.

**Done when** the lantern of spheroids is at rest again. An arm for the spheroid in `wall_row` may do it,
if the row's certificate holds on that chart, which nobody has checked. It is in the slow set, so a
merge's fast set does not show it.

## Closed (RESTFRONT, `restfront/spheroid-row`)

`wall_row` admits a spheroid. Its chart holds a parallel by its latitude and a meridian by its
azimuth exactly, since the latitude is the angle that the meridian ellipse turns by. The row's
certificate and its contact read the spheroid's own chart and normal, which
`row_contact::tests::a_spheroids_parallel_is_a_row_met_by_its_own_normal` holds at radii 1 and 0.3 and
at 1 and 3. `a_spheroids_meridian_is_a_row` holds that a meridian is a row there, and says nothing of
the normal, which lies in the meridian's plane at any radii. `wall_row` names every kind of surface, so
a new kind does not compile until it is placed there. A
body revolved as a spheroid states the row too
(`an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid::a_spheroids_latitude_rims_are_rows_of_both_walls`).
