---
id: the-value-channel-readers-keep-twins-of-their-scalar-readers-by-hand
kind: issue
title: The value-channel readers keep hand-written twins of their scalar readers: outward/outward_value three times, traversal/traversal_value, and ahead_of beside Ray::ahead
status: open
opened: 2026-12-02
---


## Finding

Filed by GERM's lane `germ/u4d-spline-arms` (PR 8019), at review.

Ruling B moved the ray walk and a region's landings onto the value
channel (`T::Value`). Each reader there got a second, hand-kept copy of
a reading that already existed at `T`:

- `Legs::outward` / `Legs::outward_value` (`crates/topo/src/region.rs:918`,
  `:922`), implemented three times:
  - `sphere_region.rs:551`/`:556`;
  - `ruled_region.rs:746`/`:750`;
  - `torus_region.rs:497`/`:501`.
- `RegionEdge::traversal` / `traversal_value` (`region.rs:572`, `:577`).
- `solid_contain::ahead_of` (`crates/topo/src/solid_contain.rs:2929`) beside
  `geom::Ray::ahead` (`crates/geom/src/curves.rs:1146`).

Each pair spells one formula twice: the `_value` side is on the face's
data lowered by `without_tangent` / `value_view`. Nothing ties the two
copies together, so a fix to one does not reach the other.

**What it needs:** one spelling of each, generic over the scalar. Either
the `T` reader is the value reader applied to the data lowered once, or
both are one generic function called at `T` and at `T::Value`. The
`value_view` of `Curve3`/`Surface` is the model.
