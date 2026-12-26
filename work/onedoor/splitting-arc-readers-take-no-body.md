---
id: splitting-arc-readers-take-no-body
kind: issue
title: "[topo.homes] arm 1: splitting's arc readers (pieced_arc, spiric_arc, spline_arc) and order take no Body and stay in an engine"
status: open
opened: 2026-11-03
priority: P2
---


Found by `crossing-doors-leave-topo-for-geom-brep`'s shape sweep (2026-11-03): files under `boolean/` and `splitting/` none of whose `fn` signatures (test modules aside) names `Body`, an arena key or a boolean record type.

- `crates/topo/src/splitting/pieced_arc.rs`, `spiric_arc.rs`, `spline_arc.rs`: an arc read against a region by its pieces (`PiecedArc`, `PieceBall`, `Ray`, `SpiricArc`, `Oval`). `torus_region.rs` reads them across the engines (`engine-leaves`' `boolean-names-splitting` line for it), which is the cross-engine shape `[topo.homes]` refuses.
- `crates/topo/src/splitting/order.rs`: `exact_band`, `in_plane_frame`, `lex_cmp`, `sort_indices_by_point`, `sort_along_line`, `sort_along`; its one engine type is `SplitPlane` (an origin and a unit normal).

Each is a reading of carriers or points, so arm 1 sends it to `geom-brep`; `ConicRows`/`ArcRows` in `splitting/containment.rs` would be checked by the same test when they go.

## 2026-11-25: the region skeleton reads the pieced arcs too (INSIDE)

`inside/sphere-chord-region` moved the torus door's oval boundary
reading into the region skeleton as `region::pieced_edge_hit`
(`crates/topo/src/region.rs`), which the sphere door now also reads a
spline arc through (`splitting::spline_arc::SplineArc`,
`sphere_region::SphereFaceRegion`'s `on_edge`). `engine-leaves`'
`names-splitting` pins moved with it: `torus_region.rs` 18 → 8,
`region.rs` 14 → 29 and `sphere_region.rs` 4 → 10, the two rises
citing this row. Moving the arc readers out of `splitting` takes
`region.rs`'s and `sphere_region.rs`'s sites with them.

## 2026-12-16 — out of the engine, not yet to geom-brep

`pieced_arc`, `spline_arc` and `spiric_arc` moved from `splitting/` to the topo crate root with the loop containment (`census-engine-items-are-private-to-their-engine`), so the cross-engine reads are gone. Arm 1's move to `geom-brep` stays this row's: they still read `crate::validate::decide`, `crate::rows` and `SpiricOval`, and `spiric_arc` holds a `SurfaceKey`.

## 2026-12-24 — what is left of `order.rs` (PR 10682)

The split's join no longer orders its crossings, so `exact_band`, `in_plane_frame`, `lex_cmp` and `sort_indices_by_point` are gone, and `SplitPlane` with them. What is left there for arm 1 is `sort_along_line`, `sort_along` and the runs they read, which take keys and a band.

## Read 2026-12-26 (nothing run)

Two of the ties to topo listed on 2026-12-16 are small. `SpiricOval`
(`spiric_oval.rs`) holds only `geom` types and a scalar, and names no
`crate::` path, so it can move with the arcs. The `SurfaceKey` in
`spiric_arc.rs` is only passed on to `containment::arc_crossings`, which
uses it as an identity: the arc and the ray's plane are both keyed by it,
so that the reading takes them as on one face. geom-brep's own
`Charted::held` takes a `SurfaceKey`, so the type is no obstacle. The
larger tie is `crate::rows`: that module imports the read
enums of topo's engines (`CensusRead`, `ContainRead`, `LoopRead`,
`TorusRegionRead` and others), so `ArcRows` has to be split out of it
before `pieced_arc` can leave.
