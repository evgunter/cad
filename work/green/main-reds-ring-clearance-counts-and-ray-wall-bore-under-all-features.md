---
id: main-reds-ring-clearance-counts-and-ray-wall-bore-under-all-features
kind: issue
title: main is red under --all-features on r1_ring_clearance counts and the ray-wall bore twin
status: dispatched
priority: P2
cost: M
opened: 2026-12-09
branch: green/main-reds-12-10
---


Filed by VERDICT (2026-12-09). PR 8815's review reproduced these reds on
origin/main 566f96e979 with `cargo test -p sweep --all-features`. That
PR does not cause them. Nightly `k-lint (dev-probe)` has been red on the
first two since at least 2026-12-07 (job 147232993985). The 12-09
`--all-features` job was killed by its runner.

- `crates/sweep/tests/review_ring_clearance_r1_probes.rs`
  `r1_ring_clearance_decisions_per_carve`: per-carve counts left
  [1,2,1], right [2,3,1]. The closed row
  `work/green/tests-red-under-all-features-never-run-by-ci.md` fixed an
  earlier drift of the same pin, so this one is new.
- `crates/sweep/tests/ray_wall_margin_twins.rs`
  `the_bores_carrier_directions…`: "the bore decides
  bool_germ_plane_normal at 1e-3". The closed
  `work/onecopy/the-ray-wall-twins-read-the-angle-predicates-off-scale.md`
  is a different assertion.
- `a_closed_conic…::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`
  fails with `TiedVertexUnread`.

A local run also saw many tests hit the topo tier-1 debug assertion in
`surgery.rs`. That one is the open
`work/topo/mfkrh-leaves-an-orphan-surface-under-the-per-op-scalpel.md`,
so it is not re-filed here.

Next step: bisect each pin to the commit that moved it, then decide
whether the pin is stale (re-baseline it and say what moved) or the
change is wrong.
