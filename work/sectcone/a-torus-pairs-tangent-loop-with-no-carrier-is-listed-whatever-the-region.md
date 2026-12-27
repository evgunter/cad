---
id: a-torus-pairs-tangent-loop-with-no-carrier-is-listed-whatever-the-region
kind: issue
title: A torus pair's tangent loop with no carrier is listed whatever the region, its tangency with it
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Filed by the tangent-circle-clear lane (`sectcone/tangent-circle-clear`), the remainder of `a-tangent-circle-listed-whatever-the-region-reads-r-tan-past-it`. The torus arms are SECTTORUS ground (`work/secttorus/`).

## What

That item's arms now list a tangent circle or loop, and keep its tangency, only where the operation's region is not decided clear of the ball that holds it (`pair_section::locus_listed`, with `where_reached`). Cone × torus's tangent component, a loop with no carrier whose sweep names no point, is read against the torus's own ball there (`cone_torus.rs`, `cone_torus`).

The other torus arms' tangent component (`torus::tangent_component`) is still listed whatever the region, its tangency among the verdicts, wherever it is a loop with no carrier (no touch point):

- torus × torus, parallel or general with a tangent gap (`torus.rs` `torus_torus`, ~1725). Its coaxial pose with the tube row `Zero` is no longer this row: main now computes that tangent parallel, and PR 10843 lists it through `tangent_parallel_component` against the region, as sphere × torus's;
- cylinder × torus, square or general with a tangent gap, and parallel where the arm reads no touch (`cylinder_torus`, `tangent(None)` and `tangent(touch)`, ~1354 and ~1347);
- sphere × torus off the axis with a tangent gap and no touch read (`sphere_torus`, ~943);
- plane × torus, tilted and tangent at a saddle (`plane_torus.rs` `plane_torus`, ~563).

Line cites against main `5e4db1abc3` with PR 10843 merged.

The guard (`section_cert::of_pair_section`) reads such a loop beside its tangency as R-tan whatever the region. A touch point listed there reads as a `Touch` and is not this row.

## Done when

Each such arm lists its tangent loop, and keeps its tangency, only where the region is not decided clear of a ball that holds it, as cone × torus does (`locus_listed` over the torus's ball, or the smaller torus's for two tori), with a row per arm, both operand orders, on the identity and an oblique placement, at ε 1e-6, 1e-9 and 1e-12. The test is coarse while the sweeps name no cell of the tangency (a region clear of the whole torus); a sweep that names one would let it be tighter.
