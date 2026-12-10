---
id: main-reds-ring-clearance-counts-and-ray-wall-bore-under-all-features
kind: issue
title: main is red under --all-features on r1_ring_clearance counts and the ray-wall bore twin
status: review
priority: P2
cost: M
opened: 2026-12-09
branch: green/main-reds-12-10
pr: 8887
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

Next step (as filed): bisect each pin to the commit that moved it,
then decide whether the pin is stale or the change is wrong. Done
below.

## Greened (2026-12-10, `green/main-reds-12-10`)

Read on nightly 48479865826 (main `4b00dc4`), jobs "suite under
--all-features" and "k-lint (dev-probe)"; both rows were red there and
on every nightly back to 2026-12-01.

- **`r1_ring_clearance_decisions_per_carve` is re-blessed.** PR 7414
  (`lathe/full-revolve-one-band`, merged 2026-11-27 06:51Z) sweeps a full
  revolve's wall in one band, so the boss's wall is one cylinder face
  and each circle one closed edge. The carve reads one clearance per
  distinct support, so the wall's two halves' readings are one reading
  now: `[0.9]`, `[0.4, 0.9]`, `[1 − √0.35]`, which is what main prints
  (`[r1] rim …` lines in the job log). That PR re-baselined the
  revolved-rim blend probes the default build runs; this row is
  `probe`-gated and was missed. Bisected on the nightlies: green on
  45945580083 (main `71e8c546fb`, 2026-11-27 05:24Z), red from
  46111899439 (`91f1ee7873`, 2026-11-28); PR 7414's merge is in that
  window and its subject is this change. Counts, readings and the doc's
  two-half story re-cut in
  `crates/sweep/tests/review_ring_clearance_r1_probes.rs`.
- **`the_bores_carrier_directions_…` is pinned red at every row**
  (`test_utils::pinned_red::row` on "the bore decides
  bool_germ_plane_normal at 1e-3"): the millimetre bore decides no
  `bool_germ_plane_normal` at all, so the pin's levering claim is
  vacuous there. Red since at least nightly 45117679717 (2026-11-23),
  so it predates SPLICE's PR 8579 (2026-12-06), which reworked the
  sector side readings and not this read. The fix is filed on
  HONEJOIN, whose ground is `join.rs`'s germ-normal read and which
  holds the ray-wall twins' other row:
  `work/honejoin/the-millimetre-bore-decides-no-germ-plane-normal.md`.
- The third item (`a_closed_conic…::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`)
  is not red on that nightly: no row by that name failed in either job.
