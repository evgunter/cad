---
id: main-red-bounds-census-misses-reach-rs-crossing-and-separation-rs-misses
kind: issue
title: Main red: bounds_census reports blend/reach.rs's crossing and topo separation.rs's misses as sole-bracket-bound doors missing from its roster
status: closed
opened: 2026-11-25
closed: 2026-12-24
---


Found by the `sectarms/one-image-function` lane (PR 7537), whose diff
edits `crates/geom-core/tests/bounds_census.rs` and so runs it per PR.

`geom-core::all bounds_census::every_sole_bracket_bound_door_is_in_the_roster`
is red on main at `8174716d36`'s merge base and at `origin/main` on
2026-11-25: "arrived or moved" names

- `crates/sweep/src/blend/reach.rs`: `crossing`
- `crates/topo/src/separation.rs`: `misses`

Neither has a roster line in `bounds_census.rs` on `origin/main`.
`work/doctail/main-red-bounds-census-misses-reach-rs-crossing-and-sure-below.md`
is closed and named `crossing`; the test still reports it. Hosted runs:
PR 7537's `test (kernel)` jobs on heads `68e8d3c249` and `8174716d36`.

## Done when

The roster holds both doors with their dispositions, or the doors are
no longer sole-bracket bounds.

## 2026-12-14

On `origin/main` at `56fc46e64b` the row names one other door instead:
`crates/sweep/src/blend/battery.rs`, `impl<T: Bounds> NotRegulated<T>`,
which has no roster line on main. Hosted: PR 7537's slow-set job on
head `91c47a8ca8`.

## Closed (2026-12-24, tracker clean-up): moot

`bounds_census.rs` is gone. `scripts/gates/sole-bounds.sh` now holds a marker at each site.
