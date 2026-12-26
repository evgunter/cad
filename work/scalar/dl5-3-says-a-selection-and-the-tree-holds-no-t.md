---
id: dl5-3-says-a-selection-and-the-tree-holds-no-t
kind: issue
title: DL5.3 says a value-view door returns a selection and nothing else; the tree holds only that no T comes back
status: open
opened: 2026-12-03
priority: P2
design: true
parent: a-value-view-door-may-return-a-number-and-spline-walls-feet-do
---


## The sentence and the code

`crates/geom-core/README.md` DL5.3: "Code a dual reaches through its
value view returns a selection and nothing else, by its return type: no
`T` comes back".

The tree holds the part after the colon. What is read on a value view
is typed at `T::Value`, which generic code cannot turn into `T`
(`geom::places`' `compile_fail` rows;
`value_view::tests::no_fn_of_the_three_scalar_trait_files_returns_self_from_its_value_scalar`),
and an `f64` read off a view comes back as a `T` only through `from_f64`
or `from_place`, whose sites the gates list (`from_computed` answers at
`T::Value`).

It does not hold "a selection and nothing else". Value-typed structure
that is not a selection comes back from such code and is selected one or
more calls later, by convention:

- `crates/topo/src/ring_path/spline_wall.rs`: `WallPath::arriving`
  returns `(Vec3<V>, Vec3<V>, Lever<V>)` to `CarrierPath::lean`, which
  decides; `SplineWall::paths` returns `Vec<WallPath<V>>`.
- `crates/geom-brep/src/curve_face/cross.rs`: the `Proposal` and `Place`
  accessors (`value_point`, `bracket`).
- `crates/geom-brep/src/curve_pair/on_surface.rs`: `CoMeeting`.
- `crates/topo/src/region.rs`: `Landing`, `Places<T::Value>`,
  `traversal_value`.
- `crates/topo/src/sphere_region.rs`, `torus_region.rs`,
  `ruled_region.rs`: the three `outward_value`s.
- `crates/topo/src/solid_contain.rs`: `RayCrossings`, `EdgeMeets::mark`'s
  `RayHit` at `T::Value`, `face_geo_arms`' cells.
- `crates/topo/src/boolean/face_reading.rs`: `OnSpan::Joined`, and an
  `Undecided.window` payload at `T::Value`.

PR 8148 did not build a sealed "selection" bound on what such code may
return: these callers return structure to a reader several calls on, so
a bound on the first return refuses sound code or needs each reading
restructured into one function that ends in the selection.

## The choice

1. **The sentence is narrowed to what is held**: no `T` comes back, by
   type; value-typed structure may, and it leaves only as a selection or
   a payload (DL5.1's leaves), by convention and the two gates.
2. **The bound is built**: a sealed trait on what a value-view reading
   returns (`Sign`, a side, `bool`, integers, plain enums), and each
   caller above restructured to end in one. A unit per file family.

## Done when

DL5.3 says what the tree holds, or the bound exists and the callers
above meet it.
