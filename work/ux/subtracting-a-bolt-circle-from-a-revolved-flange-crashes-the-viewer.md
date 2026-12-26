---
id: subtracting-a-bolt-circle-from-a-revolved-flange-crashes-the-viewer
kind: issue
title: subtracting a circular pattern of four holes from a revolved flange crashes the viewer: the coincidence door's worker panics 'a held value differs from the one derived again'
status: open
opened: 2026-12-26
priority: P0
cost: H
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
script. Whatever the cut's answer, the replay that proves the checks reads
a different one, and the window closes on the person with their work.

Filed at P0: a normal verb on normal geometry takes the app down. The
ground is the kernel's (`crates/topo/src/boolean/section_table.rs` is
owned by several programs; `python3 scripts/work.py territory`), and the
row is here because the daily drive files on ux; whoever orchestrates ux
moves it to the program that takes it.

Filed by the daily UX drive.
