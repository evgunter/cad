---
id: the-census-rest-readers-take-a-region-lane-at-a-bound-a-dual-meets
kind: issue
title: The census's five rest readers take T::RegionLane by value at a bound a dual meets, held as argued exceptions of certification-interiors until they move under Certifies
status: open
opened: 2026-12-25
priority: P2
---


Filed by GREEN's lane A (round 9), from
`green/main-red-five-source-gates-name-the-censuss-new-rest-and-off-surface-readers`.

## Finding

`scripts/gates/certification-interiors.sh` was red on main from SCALAR's PRs
11106, 11129 and 11161 (11161 merged with its lint skipped): five functions of
`crates/topo/src/census.rs` take the region lane by value through the policy's
holder, `lane: T::RegionLane`, over `T: crate::props::AtRestPolicy`, which a
dual meets: `RestAsked::first`, `opposed_rest`, `opposed_area`,
`rests_over_area` and `rest_witness`. DL5.3 (`crates/geom-core/README.md`) has
a function with a lane in hand declared over `T: Certifies`, taking the lane
type itself, entered from the pass that holds `Option<…>` through the lane
trait's method.

Today the lane comes only from `T::region_lane()` (`None` at a dual, in
`census.rs`'s rest pass), and the five use it only through the sealed
`RegionLaneOf` methods (`declared_overlap`, `shares_along`) or by handing it
on. So nothing certifies at a dual. Moving them under `Certifies` is a
design move: `RegionLaneOf` would need a method that enters the rest search
(or the rest search moves into `chart_region`'s certifying impl), and the
generic rest pass would call through it.

GREEN does not make that move. It lists the five in the gate's
`CERT_HOLDER_EXCEPTIONS`, citing this row, so the lint job is green for every
PR meanwhile.

## Done when

The five are declared over `T: Certifies` and take `crate::RegionLane<T>`,
entered through the lane trait, and their five entries leave
`CERT_HOLDER_EXCEPTIONS` (the gate's STALE check then holds that they went).
