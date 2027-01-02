---
id: a-bolt-circle-cut-from-a-revolved-flange-stops-the-drive-at-the-held-value-check
kind: issue
title: subtracting a bolt circle from a revolved flange stops a test build of the viewer (the drive) at the check that a held value is derived again alike
status: closed
opened: 2026-12-26
priority: P2
cost: H
closed: 2026-12-27
pr: 11700
---


Found by the daily UX drive of 2026-12-26 (a flanged bushing: a path half-section from (5, 0) to (14, 0), (14, 3), (8, 3), (8, 20), (5, 20), closed, revolved a whole turn about the profile's y axis, with a bolt circle of four 3 mm holes at radius 11 mm in the flange), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `dc7e37f3b0`.

## Finding

After the revolve (`click "Revolve…"`, a click on the profile's dashed y
axis):

1. `clickat 260 500` on the flange's band face, `click "Add"`,
   `click "New profile on a face…"`, `click "New profile on a face"`,
   `click "Add circle loop"`; the circle's centre x `11 mm`, radius
   `1.5 mm`.
2. `click "Extrude" 0`, `type "-3 mm"`, `key Enter`: a cutter through
   the 3 mm flange.
3. `click "Combine"`, `click "Pattern tool…"`, `click "circular"`,
   `click "fused"`, `click "Commit pattern"`: four cutters (Union 1).
4. `click "Combine"`, `click "Boolean tool…"`, `click "subtract"`,
   `click "Clear picks"`, a click on the bushing (Revolve 1) and one on a
   cutter (`body kept: Revolve 1; body removed: Union 1`), then
   `click "Commit boolean"`.

The app stops:

```text
thread 'viewer-door' panicked at crates/geom-core/src/k_stats.rs:4769:9:
a held value differs from the one derived again
thread 'main' panicked at crates/viewer/src/evalseam.rs:1607:13:
the coincidence door worker thread crashed. This is a bug in the viewer: …
```

The backtrace runs from the checks' door job (`checks::door_findings`,
`coincide::Door::prove`, `coincide::replay::Session::replay`) through
the subtract's evaluation (`eval::wire::wire_subtract`,
`topo::boolean::glue::section_door`) to
`topo::boolean::section_table::SectionReader::read`, whose held
`Kept<…PairSection…>` disagrees with the section derived again
(`geom_core::k_stats::leave_once`). It reproduces on every run of the
script. The check that stops it compares a held reading with one
derived again (below).

**Only a test build stops here.** The assertion is in
`geom_core::k_stats::replay_or_derive` under
`cfg(any(test, feature = "read-pins-testing"))`; the drive example is built
with the viewer's dev-dependencies, which turn `read-pins-testing` on, and the
viewer's own binary does not. So the app a person runs is not taken down; a
drive, and any test that cuts the same shape, is.

**Likely the panic BOXFINISH is curing.** BOXFINISH's PR 11700 (open on
2026-12-26) describes this assertion firing in a symbolic session where a
held value with no expression is named afresh when derived again, so equal
values read as different, and closes
`main-red-a-held-marched-section-differs-in-the-node-of-its-witness-point`
and ATTEMPTS' `a-held-sections-witness-is-named-afresh-so-the-held-reading-check-panics-at-sym`.
This backtrace is a held pair section (`section_table::SectionReader::read`)
in the coincidence door's replay, which fits. Parked on BOXFINISH's row:
when it lands, replay the script; if it still stops, this is a further cause
and goes back to open, banded by what it then is. Filed at P2 since it
stops the tool that finds the other rows.

The ground is the kernel's (`crates/topo/src/boolean/section_table.rs` is
owned by several programs; `python3 scripts/work.py territory`), and the
row is here because the daily drive files on ux; whoever orchestrates ux
moves it to the program that takes it.

Filed by the daily UX drive.

## Closed (2026-12-27)

PR 11700 (BOXFINISH) landed on 2026-12-26. The same script, replayed by the
daily drive on main `0f3f16624b`, commits the subtract with no stop: the
held-value check was this row's whole cause. The bushing now reads
**checks: 9 cautions, 1 note**, which is
`a-through-hole-cut-to-the-walls-thickness-lights-six-cautions`.
