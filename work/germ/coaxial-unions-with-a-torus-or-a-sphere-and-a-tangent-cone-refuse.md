---
id: coaxial-unions-with-a-torus-or-a-sphere-and-a-tangent-cone-refuse
kind: issue
title: A cone unioned with a sphere it is tangent to refuses at f64, and a cylinder unioned with a coaxial torus or sphere escalates at Interval
status: closed
opened: 2026-10-29
priority: P2
cost: M
refs: [coaxiality-of-two-revolution-carriers-is-tested-five-ways, 6023]
closed: 2026-12-24
pr: 10471
branch: importgate/coaxial-blends
---

Found by INTENT stage 6 PR A (`work/intent/tangent-and-coaxial-scenes-are-in-the-corpus.md`),
writing the scenes stage 6 proves. Three unions of full revolves refuse
at `f64` at the default ε, each pinned by
`coincidence_door::the_curved_stage6_scenes_refuse_at_their_unions`
and standing beside the corpus registry for it
(`corpus::stage6_beside_the_registry`):

- **Cylinder × coaxial torus.** `corpus::shaft_and_bearing::rounded_mouth`:
  a ring revolved about its `y`, its bore's mouth a constructed profile
  fillet (a ring torus, major 5/8, minor 1/8), and a revolved shaft of
  radius 9/16, between the bore's and the mouth's, placed on the ring's
  `axis` output. The union refuses `CurvedBooleanUnsupported { operand:
  A, face, kind: Torus }`, with no escalation.
- **Cylinder × coaxial sphere.** `corpus::shaft_and_bearing::with_a_ball`:
  the same ring and a shaft of the bore's radius, and a revolved ball of
  radius 3/4 centred on the shaft's axis below the ring, turned so its
  poles lie across the axis and its seam circle square to it (no edge of
  the ball crosses the shaft's wall). The union refuses
  `CurvedBooleanUnsupported { operand: A, face, kind: Cylinder }`. With
  the ball's poles on the axis, its meridians crossing the wall, it
  refuses the same. The ring and shaft alone union green.
- **Cone tangent to a sphere along a circle.** `corpus::cone_on_sphere`:
  a sphere of radius 5/4 and a cone, apex `(0, −25/16)` and base the
  chord `y = −1`, `ρ ≤ 3/4`, whose wall is tangent to the sphere along
  its base rim, both revolved about one `y`. The union refuses
  `CurvedPierceUnsupported { operand: A, face, edge, band }` after
  in-band escalations on `conic_quadric_sub_side` and
  `conic_quadric_sub_clear`.

INTENT stage 6 PR C (`work/intent/a-sketch-continues-tangent-to-a-surfaces-trace.md`)
reaches the third refusal by construction too.
`intent_s6_c_trace::a_cone_drawn_on_a_sphere_runs_tangent_to_it_along_its_rim`
draws the cone's half-section on a frame of the sphere's space. It
runs along the base chord to where the chord leaves the sphere's
trace, then along the trace's tangent there to the axis, and the cone
is revolved from it. The generator's distance from the
centre is the sphere's radius. The union still refuses
`CurvedPierceUnsupported`, and that test pins the refusal. So
constructing the tangency instead of typing it does not reach the
boolean's missing tangent arm.

So the section value's `CylinderTorus` and `CylinderSphere`
classifications, which `boolean::glue::section_door` records as
`Coaxial` at `CoaxialCylinderTorus` and `OnCarrier` at `CoaxialSphere`,
are reached by no document: on 2026-10-29 the per-row door census
(`coincidence_door::census_the_door_per_row_over_the_corpus`) holds no
row at either site, and INTENT stage 6 PR B (the door proving a
coaxial row from one `Axis` read twice) has none to prove. The raising
sites are not measured here:
`CurvedBooleanUnsupported` is raised at a dozen sites in `boolean/`.

**Done when** each union evaluates, or refuses at a site that says why,
and the pins above are flipped: the two `shaft_and_bearing` scenes then
join the registry, and stage 6's census counts their coaxial rows.

## 2026-11-02: the cylinder × coaxial sphere and torus unions build at f64 (SECTARMS stage 3b-i)

On branch `sectarms/cylinder-carried-closed-form`, the join's carried
lane chords closed-form components (`chord_join::carried_chord_spec`).
The coaxial pair's two circles are now cut as the circles they are, so
`corpus::shaft_and_bearing::with_a_ball`'s union builds at `f64` at all
three ε.
- The door records four `OnCarrier` rows at `CoaxialSphere`, so a
  document now reaches that site.
- At `Interval` the union escalates, so the scene stays beside the
  registry.
- `corpus::shaft_and_bearing::rounded_mouth`'s union (cylinder × coaxial
  torus) builds at `f64` too, at its exact volume. The door records two
  `Coaxial` rows at `CoaxialCylinderTorus`, proven by one construction.
  It escalates at `Interval`. Both scenes are pinned by
  `coincidence_door::the_coaxial_stage6_unions_are_green_at_f64_on_their_coaxial_rows`.
- The tangent cone scene refuses as before.

## 2026-12-24: what is left

The cylinder × coaxial torus and sphere unions build at `f64`, held by `the_coaxial_stage6_unions_are_green_at_f64_on_their_coaxial_rows`. Left are their escalation at `Interval` and the cone tangent to a sphere, whose union still refuses `CurvedPierceUnsupported`.

## Closed

Each of the three unions evaluates, at `f64` and at `Interval`, at every ε.
- **Cone tangent to a sphere** (PR 10471): the boolean glues the two walls along their circle. `coincidence_door::a_cone_typed_tangent_to_a_sphere_unions_along_its_rim` holds the closed-form volume, the door's rows and the `Interval` body, and `intent_s6_c_trace::a_cone_drawn_on_a_sphere_runs_tangent_to_it_along_its_rim` the constructed cone's volume.
- **Cylinder × coaxial torus and sphere**: `the_coaxial_stage6_unions_are_green_at_f64_on_their_coaxial_rows` holds both at `Interval` too, so the escalation noted above is gone.

None of the three joins the corpus registry. The two `shaft_and_bearing` scenes stay beside it by choice (`the-rounded-mouth-scene-is-green-at-every-lane-but-stands-beside-the-registry`). The cone's union refuses at a dual, as every glued tangency does: `every-glued-tangency-refuses-at-a-dual`.
