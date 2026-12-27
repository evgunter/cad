---
id: a-swept-pipes-bend-refuses-to-re-import-where-it-leaves-tangent
kind: issue
title: A pipe with a bend, exported and imported again, refuses at the circle where the bend starts
status: closed
opened: 2026-12-23
closed: 2026-12-24
pr: 10467
priority: P0
cost: M
branch: importgate/pipe-bends
---

Found by the lane that put the Klein bottle's loop on `path_sweep` (PR 10224).

P0 by `work/README.md`'s "a normal verb broken on normal geometry": the
shape is any bent pipe, both ends of the trip are our own, and it does not
come back. It is not P3's interop with other tools, though a file of
theirs meets the same refusal.

## What

`path_sweep` along legs that meet tangent, exported by `step_string` and
read by `import_step`, refuses at ε 1e-9:

```
NotYetSupported { entity: Edge, what: "a tangency of its torus and its torus with no closed-form locus" }
```

A solid disc of radius 0.25, swept from the origin:

| legs | refuses at |
|---|---|
| turn 90° about x = 1, then 90° about x = −1 (**the smallest S-bend**) | torus × torus |
| the same, 30° each | torus × torus |
| ring 1, then ring 2 to the other side | torus × torus |
| ring 1, then ring 2 to the same side | torus × torus |
| turn 90°, straight 0.5, turn 90° (**a plain pipe**) | cylinder × torus |

In the Klein bottle's loop it is edge #107 of the file: half of the circle of
centre (1.2, 0, 1.8) and radius 0.275, between two tori of ring 1.2 and
tube 0.275, centred at (1.2, 0, 3) and (1.2, 0, 0.6). The loop fitted by
`sweep_body` that it replaced does re-import.

## Why

`tangent` in `crates/step-import/src/build.rs` builds a tangent edge's
carrier from `geom_brep::tangent_locus` (planes and cylinders, a ruling) or
`geom_brep::coaxial_tangent_circle_by` (a pair on one axis). Two legs of a
sweep share neither a ruling nor an axis.

## The locus

A closed form: the two walls share the section's circle. Its plane holds
the torus's axis, or both tori's; its radius is the tube's, which the two
walls share; its centre is one ring radius from each torus's centre, and on
the cylinder's axis, which is normal to the plane.

The two walls share their normals along that circle too, so it is a tangent
locus whichever side of the other each wall lies on.

**What to settle first**: `tangent_locus` also promises that each of its
carriers lies wholly on one side of the other ("the separation invariant",
in its docs), and these do not. Measured on the exact surfaces, with one
wall read at arc length s past the circle and φ the angle round it from the
torus's axis side:

| pair (tube 0.25) | distance / s² at φ = 0 | at φ = 180° | sign changes, s = 0.1 | s = 0.001 |
|---|---|---|---|---|
| cylinder, ring 1 | −0.667 | +0.400 | φ = 89.43°, 270.57° | 90.000°, 270.000° |
| rings 1 and 1, opposite sides | +0.600 | −1.667 | 91.15°, 268.85° | 90.000°, 270.000° |
| rings 1 and 2, opposite sides | +0.500 | −1.071 | 90.86°, 269.14° | 90.000°, 270.000° |
| rings 1 and 2, the same side | +0.214 | −0.278 | 90.29°, 269.71° | 90.000°, 270.000° |

(The ratios are at s = 0.001.) So the walls part at second order, to
opposite sides on the inside and the outside of the bend, and cross through
each other at the circle's two points 90° from the bend's plane. The signs
are the same before and after the circle.

Who reads the promise, all in `crates/topo/src/boolean/`:

- `reduce.rs`, `curved_face_arm`: a covered line with an end on the other
  carrier is a touch and never an entry, because its residual has one sign.
- `mod.rs`, `GluedPairs::index` and `GluedPairs::one_sided`: a verified
  tangency along a line or a coaxial circle certifies a side in both
  directions.

The boolean's own table for a tangency along a rim already leaves these pairs
out, for this reason (`mod.rs`, `tangency_certifies_side`: two tori, or a
torus and a cylinder, joined along a meridian "diverge quadratically past
it, so each crosses the other's continuation").

The importer (`build.rs`, `tangent`) needs the circle alone and reads no
side. So a function of its own for the shared section circle, which promises
no side, would serve it without a change to `tangent_locus`'s contract.

## Done when

The table's five bodies and the Klein bottle's loop re-import, each with
its volume and its faces' kinds unchanged.

## Closed by PR 10467 (2026-12-24)

`geom_brep::shared_section_circle` builds the circle from the two walls and
promises no side; import alone asks it, and states the edge as the row of
both walls' charts that `path_sweep` states. The table's five bodies, a
hollow pipe, the Klein bottle's loop and a second bend in any plane
re-import with their volumes, at ε 1e-9, 1e-6 and 1e-12
(`crates/step-import/tests/a_bent_pipe_round_trips.rs`).
