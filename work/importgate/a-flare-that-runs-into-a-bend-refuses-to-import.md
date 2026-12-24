---
id: a-flare-that-runs-into-a-bend-refuses-to-import
kind: issue
title: A flare that runs tangent into a bend refuses to import: two tori tangent along one's meridian circle and the other's parallel
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found by the lane that made a taper into a bend re-import (branch
`importgate/tapered-bends`).

## What

A hand-written STEP file: a pipe of radius 0.25 m bends 1 rad on a ring of
1 m and opens out at once on a flare, a fillet of radius 0.1 m revolved about
the pipe's line, tangent to the pipe where it leaves it. It refuses at ε
1e-9 at the circle where the two meet, whether the flare turns 1 rad or a
full quarter:

```
a tangency of its torus and its torus with no closed-form locus
```

P3 because no body of ours was found that states it. It was not looked for
further than `path_sweep`, which makes none. A sweep united with a revolved
flare, or a fillet at the foot of a bent pipe, would.

## The locus

The circle is the bend's section and the flare's innermost parallel: the
bend's spine touches the flare's axis where the flare is as wide as the
tube. `geom_brep::shared_section_circle` reads two tori as two bends joined
end to end, which these are not, and `geom_brep::coaxial_tangent` needs one
axis. The reading that serves a cylinder beside a bend (`on_the_axis` in
`crates/geom-brep/src/section_circle.rs`) serves it with the flare's width,
its ring less its tube at the station of its centre, for the cylinder's. A
ring's outermost parallel is the same with its ring plus its tube, and at
any other station the two cross, which is
`geom_brep::crossing_section_circles`'s to answer.

## Done when

The flare imports with its volume.
