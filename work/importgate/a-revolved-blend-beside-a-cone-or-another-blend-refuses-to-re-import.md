---
id: a-revolved-blend-beside-a-cone-or-another-blend-refuses-to-re-import
kind: issue
title: A turned part with a fillet beside a cone, or two arcs in a row, refuses to re-import: coaxial_tangent has no cone × torus or torus × torus arm
status: closed
opened: 2026-12-23
priority: P0
cost: E
branch: importgate/coaxial-blends
closed: 2026-12-24
pr: 10471
---

Found by the lane that put the Klein bottle's loop on `path_sweep` (PR 10224).

P0 by `work/README.md`'s "a normal verb broken on normal geometry": a
turned part with a filleted taper is everyday, and our own export of it
does not come back.

## What

A full revolve, exported by `step_string` and read by `import_step`, refuses
at ε 1e-9 with "a tangency of its torus and its cone with no closed-form
locus", or "its torus and its torus". Profiles in metres, as (radius,
height), revolved about the height axis:

- **A cone, its blend and a cylinder**: (0, 0), (1, 0), (0.5, 0.5), an arc of
  radius 0.3 tangent there to (0.4121, 0.7121), up 0.3, and back to the axis.
  Torus × cone.
- **Two arcs in a row**: (0, 0), (1, 0), (1, 0.5), a tangent arc to
  (0.7, 0.8), a tangent arc to (0.4, 1.1), and back to the axis.
  Torus × torus.

The Klein bottle's bulb is the first: edge #74 of its file, the circle at
z = 2.4429 of radius 0.3118 between the flare's cone and the neck blend's
torus (ring 0.55, tube 0.275).

A fillet against a torus wall is the second too (PR 10369): a half-round
groove of tube 0.3 in a flat, its rim filleted at 0.05, refuses on the edge
where the band leaves the groove's wall. Its chamfer comes back.
`crates/step-import/tests/verbs_chamfer_roundtrip.rs`
(`blends_round_a_shared_axis_round_trip_through_step`) holds both, and its
fillet turns to a round trip when the arm is built.

## Why

`coaxial_arm` in `crates/geom-brep/src/pair_section.rs` names the kinds that
`coaxial_tangent` can read: cylinder × sphere, and a sphere, a cylinder or a
plane against a torus. Cone × torus and torus × torus are not there, so both
answer `Ok(None)` before any pose is read.

The locus is a parallel of the shared axis, where the meridian line and the
meridian circle, or the two circles, touch at one point.

**The cone needs one check more than the pairs already there.** The two
tori fit the contract `tangent_locus`'s docs state for coaxial pairs, that
each carrier lies on one side of the other. A cone's carrier goes on
through its apex, and its second nappe can meet the torus elsewhere. In the
bulb it does not: the nappe's meridian line passes 0.678 from the tube's
centre, whose radius is 0.275. In general the arm has to read that, or not
promise a side. `topo` reads the same kinds list
(`crates/topo/src/boolean/glue.rs`, `coaxial_tangent_kinds`) and
`coaxial_tangent` itself (`boolean/mod.rs`, `coaxial_circle`), so an arm
added here also changes what a declared contact there is asked. Cone ×
sphere is missing too, and was not tried.

Not the same cause as `a-swept-pipes-bend-refuses-to-re-import-where-it-leaves-tangent`,
whose pairs share no axis.

## Done when

Both profiles and the Klein bottle's bulb re-import, each with its volume
and its faces' kinds unchanged.

## The joined Klein bottle (2026-12-24, PR 10298)

The tour now draws the bottle as one body, the union of its bulb and its
loop. Since PR 10467 its re-import (ε 1e-9) passes the loop's bends and
stops here: `NotYetSupported { entity: Edge, what: "a tangency of its torus
and its cone with no closed-form locus" }`, the bulb's own blend beside its
cone. The tour's run writes the file and does not read it back.

## Closed

`geom_brep::coaxial_tangent` reads cone × torus, cone × sphere and
torus × torus, and still promises that the pair meets on the one circle
and nowhere else: a torus that touches one nappe and meets the other
answers `Unread` there. `geom_brep::shared_curves` lists the circle that
the two touch along on each nappe and promises nothing of the other,
and import reads those, so a dish whose cone's other nappe crosses
its rim's torus comes back too. Both profiles above, the bulb, and four more parts
re-import at ε 1e-6, 1e-9 and 1.37e-12 at their closed forms, with their face
kinds unchanged
(`crates/step-import/tests/a_turned_blend_beside_a_cone_or_another_blend_imports_as_built.rs`).
A spindle torus has no section arm and no STEP export
(`work/export/a-spindle-sheet-exports-as-degenerate-toroidal-surface.md`).
The joined Klein bottle's file has not been read back since: the bulb's
blend, where it stopped, is what `the_klein_bottles_bulb_imports_as_built`
holds.
