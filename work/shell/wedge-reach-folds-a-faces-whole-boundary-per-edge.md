---
id: wedge-reach-folds-a-faces-whole-boundary-per-edge
kind: issue
title: The attach setter's wedge reach folds each listed edge's faces' whole boundaries, so a face with n edges costs n² across its rim
status: open
opened: 2026-10-24
priority: P3
cost: E
---

Found by `a-staging-doors-end-derives-tier1-once-and-its-orphan-sweep-is-batched`
(OFFSET, 2026-10-24) while profiling an n-gon prism offset.

`Body::set_face_surfaces_certifying` (`crates/topo/src/attach.rs`)
asks a wedge reach of every listed edge: the largest distance from the
edge's midpoint to any boundary point of its two faces
(`wedge_reach::WedgeReach::reach`, `crates/topo/src/wedge_reach.rs`).
The setter now holds one `WedgeReach` for the call, so a face's boundary
points are collected once, but each edge still folds over all of them.
A rim edge of an n-gon prism lies on a cap with n boundary points, and
there are 2n rim edges, so the call costs O(n²) for that fold alone:
callgrind, release, `ngon_prism_offset_scaling` at n = 64 / 256 / 1024,
about 0.9 G of the door's 1.8 G instructions, and the reason the door
is 1.15 / 6.0 / 49 ms rather than linear.

The fold is exact and order-free (a max), so a bound that answers in
less than O(boundary) per edge has to give the same number, or the
certification that reads the reach has to be shown to accept an upper
bound. Which one is a design question about what `reach` is for: read
its callers (`policy_lane::certify`) before choosing.

- 2026-11-02 — moved from OFFSET to SHELL by `git mv` when OFFSET merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and OFFSET had fallen far under it).
- 2026-12-24 — (PERF) A cut pays the same fold: 8M instructions of one cut through a plate with 99 holes and 28M with 199, 0.7% of it, over the description pass and tier 3 together. The walk that collected the points for each edge is gone there too (`wedge_reach::Describing`); the fold is what is left. `BoundaryStations` holds a face's stations in blocks and passes over those that cannot hold the farthest (`crates/geom-brep/src/extent/far_points.rs`), giving the number that a read of all gives, so the design question above may not need asking.
