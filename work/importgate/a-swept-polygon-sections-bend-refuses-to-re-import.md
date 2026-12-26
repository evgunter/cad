---
id: a-swept-polygon-sections-bend-refuses-to-re-import
kind: issue
title: A bar of hexagonal section swept through a bend, exported and imported again, refuses where the bend starts: its cones meet tangent along a ruling
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: M
pr: 10552
branch: importgate/polygon-bends
---


Found by the lane that made a round pipe's bend re-import (branch
`importgate/pipe-bends`), as a sibling its circle does not reach.

P0 by the same reading as
`a-swept-pipes-bend-refuses-to-re-import-where-it-leaves-tangent`: our own
sweep, exported by us, does not come back.

## What

A regular hexagon of circumradius 0.25 on `SketchPlane::xy()`, swept by
`path_sweep`, exported by `step_string` and read by `import_step`. A side
that is neither along the bend's axis nor square to it sweeps a cone, so
where two legs meet, their walls touch along the side itself, a straight
line that is a ruling of both. Both refuse at ε 1e-9, 1e-6 and 1e-12,
whether the hexagon has a corner toward the axis or is turned 0.2 rad:

| legs | refuses |
|---|---|
| turn 90° about x = 1, then 90° about x = −1, or about x = 2 | cone × cone: "two cones through one apex, or of one aperture on parallel axes, are classified by no reading of the section value" |
| turn 90°, straight 0.5, turn 90° | "a tangency of its plane and its cone with no closed-form locus" |

A square section (planes and cylinders only) and a rounded rectangle
(planes, cylinders and tori) re-import.

## Why

`tangent` in `crates/step-import/src/build.rs` builds a ruling from
`geom_brep::tangent_locus`, which reads planes and cylinders. A cone
reaches neither it nor `shared_section_circle`. The cone × cone pair does
not get that far: it goes to the pair section, whose pose no reading
classifies.

## The locus

The ruling both walls hold, the section's side at the joint: the cones are
tangent along it, or the plane is tangent to the cone along it. What else
the two carriers share was not worked out. As with the round pipe's circle, whether each wall lies on one side of the
other's carrier has to be read before a function that promises a side may
serve it. A plane tangent to a cone does lie on one side of it.

## Done when

The hexagonal bar's bends, with and without a straight between, re-import
with their volume and their faces' kinds unchanged.

## Closed by PR 10552 (2026-12-24)

`geom_brep::shared_ruling` builds the ruling from the two walls and
promises no side; import alone asks it, and states the edge as the row of
both walls' charts that `path_sweep` states.

The table above missed a second refusal. A single bend refused as well,
at the corner between two slanted sides: their cones share the bend's
axis and cross in a circle, which the section value did not classify for
one aperture and marched for two. `geom_brep::coaxial_cones_circle` builds
it.

Of what else the carriers share: two cones may part to either side along
the ruling, so no Boolean reads it. Hexagons and other polygonal sections,
sections of lines and arcs, and bends out of plane re-import with their
volumes at ε 1e-9, 1e-6 and 1e-12
(`crates/step-import/tests/a_swept_bar_round_trips.rs`).

Bars at the edge of the band still refuse, on two nearly equal rings or
with a corner or a slant just past it:
`a-bar-bent-on-nearly-equal-rings-or-with-a-side-or-corner-just-past-the-band-does-not-re-import`.
