---
id: two-meridian-helpers-state-a-spheres-meridian-on-different-seams
kind: issue
title: Two meridian helpers state a sphere's meridian on different seams, one through a bare (radial, axis) pair
status: review
pr: 8873
branch: onehome/one-spelling-chores
opened: 2026-11-30
priority: P2
cost: C
refs: [carrier-frames-the-production-mints]
---

## What

A sphere's meridian at an azimuth is stated by two helpers. They parameterise the same circle differently:

- **`geom::pole_form::sphere_meridian`** (`crates/geom/src/pole_form.rs:29`).
  - Normal `axis × d`, seam `axis`.
  - So `θ = 0` is the pole.
- **step-import's `meridian`** (`crates/step-import/src/build.rs:1189`, used by `generators_through`).
  - Normal `radial × axis`, seam `radial`.
  - So `θ = 0` is the equator point.

The two `θ`s differ by a quarter turn, and the normals are reversed. A reader that takes one helper's parameter for the other's lands a quarter turn off.

Step-import's helper takes its two directions as a bare `(Vec3, Vec3)` tuple, `(radial, axis)`, so the two can be swapped at a call site without a type error. Both its inputs are directions already decided (`checked_direction` in `generators_through`). They could be passed as held `UnitVec3`s, as `sphere_meridian` takes them.

Found in review of PR 7935 (S4, S6).

## Shape

One meridian door with one stated seam convention. Its directions are held (`UnitVec3`), not a bare pair. Each caller states which point is `θ = 0`. The `generators_through` caller reads its parameter only through the curve, so either convention serves it.
