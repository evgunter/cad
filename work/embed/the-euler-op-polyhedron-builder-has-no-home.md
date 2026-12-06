---
id: the-euler-op-polyhedron-builder-has-no-home
kind: issue
title: the Euler-op polyhedron builder (named corners and face cycles to a planar body) lives as copies on probe branches and in tongue_rows' test support, with no home
status: open
opened: 2026-12-06
priority: P3
cost: S
---


## Finding (embed/wedge-clears review, 2026-12-06)

`crates/topo/src/tongue_rows/rows.rs` carries `topology` and
`polyhedron`: a plane-faced body by Euler ops from named corners and
CCW face cycles, every edge a line, every face a Newell plane, every
edge described as its faces' intersection. It was copied from the
near-locus probe (`embed/near-locus-probe` @ `1ea7905248`,
`crates/topo/src/near_run_bodies/rows.rs`), which copied it from
`embed/run-probe` (`76c60cd198`, `run_probe_embed.rs`). Rows that need a
hand-built polyhedron (bodies no door builds) have no shared builder in
`topo::test_support`; each copy drifts on its own. A home there, with
the pose as a rigid map of the corners, would serve them.
