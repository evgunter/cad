---
id: a-swept-pipes-bend-refuses-to-re-import-where-it-leaves-tangent
kind: issue
title: A pipe with a bend, exported and imported again, refuses at the circle where the bend starts
status: open
opened: 2026-12-23
priority: P0
cost: M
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
`geom_brep::coaxial_tangent_circle` (a pair on one axis). Two legs of a
sweep share neither a ruling nor an axis.

## The locus

A closed form: the two walls share the section's circle. Its plane holds
the torus's axis, or both tori's; its radius is the tube's, which the two
walls share; its centre is one ring radius from each torus's centre, and on
the cylinder's axis, which is normal to the plane.

**One thing to settle first**: `tangent_locus`'s contract is that each
carrier lies on one side of the other. That fails here (argued, not
measured): two legs of different curvature part from the circle in
proportion to the cosine of the angle round it, which changes sign, so
the surfaces cross at two points of the circle. So this is not one more
arm of that function, unless its contract is restated for its readers.

## Done when

The table's five bodies and the Klein bottle's loop re-import, each with
its volume and its faces' kinds unchanged.
