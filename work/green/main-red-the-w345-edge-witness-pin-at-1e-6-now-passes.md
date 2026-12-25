---
id: main-red-the-w345-edge-witness-pin-at-1e-6-now-passes
kind: issue
title: Main red at 1e-6: the_edge_and_twin_witnesses_build's pin fails because the pinned witness now builds
status: open
opened: 2026-12-25
priority: P2
cost: E
---


Found by SECTCONE's tangent-circle-clear lane (PR 10843's fix pass) in a hosted probe, and reproduced on main alone.

`sweep` `near_tangent_pierce_poses::the_edge_and_twin_witnesses_build` (`crates/sweep/tests/near_tangent_pierce_poses.rs`, the `test_utils::pinned_red::row` at ~600) is pinned red at ε 1e-6 by `the-345-wedges-edge-witness-refuses-three-runs-since-pr-10097`: the witness `w345 nt e1 a11.7 d-1e-7` was to build three of its six runs, the prism-first ones refusing `Escalated { decision: Crossing(OnEdge) }` named by `topo::ContainRead::Vertex`. On main `ab90ee59d2` the row passes, so the pin fails: "pinned to stop on [...] at ε = 1e-6, and it passed".

- probe 51833117134 (`sweep`, filter `test(/near_tangent_pierce_poses/)`, ε 1e-6) on main `ab90ee59d2` alone: 1 failed of 3.
- probe 51830692162 on PR 10843's head `888266ae5a` (main `ab90ee59d2` merged in): the same failure, the only one of 3722.

**Not traced**: which merge made the witness build again. `the-345-wedges-edge-witness-refuses-three-runs-since-pr-10097` owns the pose.

## Done when

The pin is lifted (or moved to what the row reads now) with the cause named, and the row is green on main at 1e-6.
