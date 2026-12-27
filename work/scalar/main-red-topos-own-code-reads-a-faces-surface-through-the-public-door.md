---
id: main-red-topos-own-code-reads-a-faces-surface-through-the-public-door
kind: issue
title: Main red: five reads inside topo take a face's surface through the public door
status: closed
opened: 2026-12-26
priority: P3
cost: E
closed: 2026-12-27
pr: 11813
---

Found by SCALAR on 2026-12-26, in a run of `topo`'s slow set on main at
`02e2b622d81`: `live::tests::the_public_surface_door_is_read_only_outside_the_crate`
is red. Inside the crate a face is read through its resolved view, and
five lines call `Body::face_surface`, each of them SCALAR's:

- `crates/topo/src/census.rs:10854` (`spline_closed_both_ways`, the one in
  production), with PR 11129;
- `crates/topo/src/census.rs:21803` (a test), with PR 11305;
- `crates/topo/src/census/standing_rows.rs:436` and
  `crates/topo/src/tier3_tests.rs:4110` (tests), with PR 11219;
- `crates/topo/src/spline_trim/side/revolved_rows.rs:348` (a test), with
  PR 11204.

The scan is in the slow set, so no PR's gate runs it.

**What done is.** The five read the face's view, and the test passes. Beside
it, `production_reads_an_edges_curve_only_through_the_view` is red for a line of
another program's (`main-red-two-topo-source-scans-name-read-loop-and-a-test-in-validate`).

Red still at `09db013bdf` (2026-12-27), which names two files more:
`crates/topo/src/boolean/off_touch_rows.rs` and
`crates/topo/src/boolean/point_touch.rs`.

- 2026-12-26 — The line in `revolved_rows.rs` reads the view, with PR 11362.
