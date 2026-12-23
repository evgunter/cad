---
id: a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung
kind: issue
title: A sphere or torus arc on a spline wall refuses at rest at 1e-12 and on a ten-metre wall: the lane's image of the arc is the pcurve mint's finest rung, which misses its foot path by about 5e-10 of the wall's size
opened: 2026-11-12
priority: P0
cost: M
branch: sectarms/one-image-function
pr: 7537
status: closed
closed: 2026-12-22
---


Filed by the `sectarms/spline-curved-at-rest` lane (stage B of
`the-join-reads-a-spline-implicit-section`).

## What

The at-rest arm for a sphere, cylinder or torus beside a spline wall
(`edge_nurbs::curved_nurbs_limbs`) derives the wall's image of the
carrier as the pcurve mint does (`edge_nurbs::general_chart_image`):
feet at a fixed schedule, interpolated at degree 5 through up to 257 of
them. Limb 2 then bounds `|S(P(t)) − C(t)|` through that image, so the
image's own miss of the carrier's foot path is charged to the edge.

Measured on the carry rows' wall against the sphere of radius `0.4·s`
(`spline_implicit::rest_rows`), at the default ε = 1e-9:

| s | carrier (the trace's) | the door's limb-2 bound | carrier's foot distance | finest image's worst miss |
|---|---|---|---|---|
| 1 | cubic, 554 spans | 2.7e-11 m | 5.0e-13 m | 5.1e-10 m |
| 10 | cubic, 985 spans | 6.0e-11 m | 4.7e-13 m | 3.8e-9 m |

The worst miss is at the span's end (`t ≈ 0.999`), between two carrier
knots, not at one. So the carrier is on both surfaces to 1e-12 and the
door certified it with a pcurve fitted on the carrier's own
parameterization (`ssi::ends::fit_states`); rest's image is the coarser
object.

What refuses, by ε row (each a refusal on the image, never on the
carrier: `PlaneNurbsRefusal::Limb { limb: ImageMiss }`, or
`CertifyError::Escalated { check: PlaneNurbsHullValue }` where the miss
lands in the band):

- ε = 1e-6: nothing; the sphere at s = 0.01, 1 and 10, the cylinder and
  the torus all certify.
- ε = 1e-9: the sphere at s = 10 escalates (miss 1.31e-9 m at a break).
- ε = 1e-12: the sphere at every s and the torus refuse (1.3e-12 to
  1.7e-11 m). The cylinder's arc, straight in the chart, certifies.

The degree-1 image `plane_nurbs_limbs` reads misses the same arcs by a
fraction of a millimetre (4.6e-4 m for the ball of radius 0.25 across
the loft prism's flat wall), which is why the curved lane climbs at all.

## Witnesses

- `crates/geom-brep/src/pair_section/spline_implicit/rest_rows.rs`
  `a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it`
  holds the table above as a measured tripwire (`image_holds`).
- `crates/sweep/tests/a_partner_across_a_lofted_wall_is_joined_on_its_section_value.rs`
  `a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest`: at
  ε = 1e-12 the union stops at the chord's certificate on this miss;
  at the other rows it passes the join.

## Headroom where it certifies

The rows that certify do so narrowly. At s = 1 and the default ε the
image's worst miss is 5.1e-10 m against ε = 1e-9 m, and a review of
PR 6879 measured the rest of the way: the image shifted by 4e-10 chart
units flips the arm from certifying to
`Escalated { check: PlaneNurbsHullValue }` (2.19e-9 m at a shift of
1e-9; `ImageMiss` 4.2e-8 m at 2e-8). The same sphere with either
surface stood half of ε off the arc is therefore not held to certify
by any row: `the_stand_off_is_decided_on_the_runs_band` reads the
sphere at s = 0.01, where the miss is 1.3e-12 m. At s = 100 the arm
escalates on a miss of 2.17e-9 m.

## The two lanes read different images for one role

Since PR 6879 the residual × NURBS door (`edge_nurbs::residual_nurbs_limbs`)
reads the wall's image of the carrier two ways: beside a plane the
degree-1 interpolant of the schedule's feet (`chart_image`), beside a
sphere, cylinder or torus the mint's climbed image
(`general_chart_image`). One role, the image limb 2 and the tube are
read on, has two answers by the partner's kind, chosen in one `match`
in that door. Whichever candidate below is taken should end that.

## The choice this leaves

C2 says rest re-derives the door's certificate and that the image is
evidence limb 2 decides; no clause says which image rest derives for a
fitted arc that bends in the chart. Three candidates, none built:

1. An image in the carrier's own spline space: its feet at the
   carrier's Greville points, interpolated on the carrier's knots, as
   the trace fits its pcurve on the carrier's parameters.
2. The door states its pcurve (`SsiBranch::pcurve_b`, already on the
   carrier's parameter), the edge certificate reads it as it stands
   (`EdgeCurve::certify_stated`, the `OnPair` lane's shape), and the
   face stores it as the edge's row. **This changes what a face
   stores** (the trace's pcurve in place of the mint's climb), so it
   is a design fork: it goes to designers (`docs/prompts/designer.md`)
   before it is built, not to an implementer.
3. A finer rung on the mint's climb, which moves every stored
   `Pcurve::General` that reaches it.

The same miss stands behind the plane's lane, which reads the degree-1
image alone
(`a-planes-carried-arc-across-a-flared-spline-wall-misses-its-own-image-at-rest`),
and the stored row of the same chord on the wall's face is the mint's
climb too, so whichever is chosen should serve both.

## Decided (Ev, PR 7032, 2026-11-17)

Decided with `a-node-arcs-chord-misses-its-at-rest-chart-image`, whose "Decided" section holds the answer: one partner-blind image function of the carrier, the wall and the band, on the carrier's own knots, called by the trace, the mint and rest, with a continuation projection and no stored-fit fallback.

## Re-banded P0 (2026-11-25)

This is teapot wall 3's stop at ε 1e-12: a chord of the belly's sphere
on a spout wall escalates `Escalated { check: PlaneNurbsHullValue }`,
missing by 1.01e-12 m (`demos/tour/src/teapot.rs`, `wall3_pinned`). It
is therefore a blocker of the P0 umbrella `splice/curved-demo-joins-build`
and carries its band.

## Lily wall 8 at ε 1e-12 stops here too (SPLICE, 2026-12-06)

Measured on `splice/torus-composite-about-the-core` (the torus composite posed about the tube's core). The tour's lily wall 8 (`demos/tour/src/lily.rs` `wall_probes`, the long leaf unioned into the stem) used to stop at 1e-12 in the torus × spline section's march, on the fitted carrier's limb 2 against the thin stem torus (R 5, r 0.06). It now marches and the join mints the section edge. That edge's at-rest certificate escalates on the leaf wall's image of the arc: `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: Escalated { check: PlaneNurbsHullValue, sample: u32::MAX, cause: Indeterminate { margin 4.9599574704491596e-12, band (1e-12, 1e-11), predicate "ssi_hull_value_chart" } } })))`. This is the same shape as teapot wall 3, a torus arc on a spline wall rather than a sphere's. The probe pins it here (`walls::CURVED_JOIN_STOPS`).

## Teapot wall 3 builds at ε 1e-12; lily wall 8 still stops here (2026-12-15)

The tour walk at ε 1e-12 in PR 7537's CI (head `afbd656211`) found teapot
wall 3's union no longer refusing (`demos/tour/src/walls.rs:90`), so its
probe is retired: `teapot::wall3_probe` asserts at every ε that the
union builds and the joined pot meshes, and the teapot's
`walls::CURVED_JOIN_STOPS` entry is gone. The same walk passed lily wall
8's probe first, so at 1e-12 the lily's union still refuses with its
pinned shape (`Escalated { check: PlaneNurbsHullValue }` on the leaf
wall's image of the torus arc), and this row stays in lily wall 8's
`CURVED_JOIN_STOPS` entry and the umbrella's `blocked_on`.

## Closed (2026-12-22, `sectarms/demo-joins-remeasure`)

PR 7537's one image function is what this row's "Decided" asked for, and
no witness stops on the image on main `cef6ddf28e`:

- `rest_rows`' arcs hold at every ε row, the sphere's at `s = 0.01`, 1, 10
  and 100 (`a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it`,
  as PR 7537 rewrote it; not re-run here);
- `a_partner_across_a_lofted_wall_is_joined_on_its_section_value`'s seven
  rows pass at 1e-6, 1e-9 and 1e-12 with the arm that accepted an image
  miss at 1e-12 deleted;
- teapot walls 3 and 4 build at 1e-12, and lily wall 8 is built there and
  stops at its result's volume;
- the lofted cylinder less a ball, whose 1e-12 arm still expected this
  refusal and was red for it, gets to the same volume stop
  (`a-trimmed-faces-round-cost-does-not-count-its-images-own-knots`) and is
  pinned there.
