---
id: suite-rows-compare-a-resolution-sized-volume-against-a-fixed-window
kind: issue
title: Suite rows compare a pinned_resolution volume's midpoint against a fixed window instead of asking the comparison as a predicate
status: open
opened: 2026-12-15
priority: P3
cost: H
refs: [a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first]
---


## What

`[tolerance.measure]`: a consumer that compares a measured result
"passes that comparison as its predicate instead". Many suite rows
read `topo::test_support::pinned_volume(..).volume`, a midpoint sized
by `pinned_resolution` (1024·ε of mean displacement over the whole
surface), and assert it within a fixed window of a closed form or a
pin. Where the window is narrower than `resolution · A / 3`, the row
asks more than its question bought. It passes only while round 0, or
the walk's surplus, happens to land closer, and it goes red when the
allocation moves without anything going wrong.
`union_fold_face_face_touch`'s slab rows were one such case (closed
row `a-plate-rod-slab-unions-volume-reads-1-3e-7-off-its-closed-form-since-widest-first`):
since PR 7884, a 1e-7 window against a ~1.8e-5 promise.

## Hit list (shape, not symbol)

`rg -n pinned_volume crates/*/tests` (origin/main a41ea9fd6c): 629
call sites in 334 files. The most hits are in `sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`
(15), `topo/tests/a_keel_on_the_floor_subtracts_as_a_slit.rs` (12),
`step-import/tests/review_probes.rs` (12), `topo/tests/three_solids_on_one_line.rs` (8)
and `sweep/tests/review_m5_pr9_boss_probe.rs` (8). Only 4 test files use
`assert_volume_near`, the bracket-aware comparison. The hits are not triaged:
many compare with a window wide enough for the promise, or are
determinism checks of one body read twice, and those are in contract.

**Blind spot:** rows that call `mass_properties` with a resolution
directly, or `volume_at`, and then compare the midpoint. Those calls
do not spell `pinned_volume`.

## Owed

Triage the hits. For each row whose window is under
`resolution · A / 3`, ask the comparison as `Settle::Contains`
(within `2·K·ε·A`, the nearest claim the funnel decides) or widen it
to what the resolution promises. A shared Contains door in
`topo::test_support` would serve the converted rows; the slab rows'
file-local `volume_holds` is the shape.
