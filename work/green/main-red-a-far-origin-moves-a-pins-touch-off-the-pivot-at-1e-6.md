---
id: main-red-a-far-origin-moves-a-pins-touch-off-the-pivot-at-1e-6
kind: issue
title: main red at eps 1e-6: section_cert_rows' far-origin row reads its touch off the pivot
status: closed
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-12-17
---



Filed by SECTARMS's `sectarms/limb3-halves-cover` lane (PR 7776), which met the row red while running its own.

## Measured

`topo boolean::section_cert::section_cert_rows::a_far_origin_does_not_move_a_pins_offset`
(`crates/topo/src/boolean/section_cert_rows.rs`) at
`CAD_TOLERANCE_EPS=1e-6`:

```
the touch is read off the pivot: Touch { name: "ct_critical_gap", at: Point3 { x: 2.5, y: 0.0, z: -9.500972523989054e-11 }, apex: false }
```

- Red on main `6003877ad8` (2026-11-25), 0.2 s.
- Red with the same message on PR 7776's merge with main `5c8dcc4210`
  (2026-11-30).
- It passes at the default ε on both.

## What would answer it

The touch is read 9.5e-11 off the pivot's plane. Read whether the row's
comparison is exact where the reading is the band's, at a band four
orders wider than that offset.

## Re-read on main (PICKUP, 2026-12-15)

Still red at ε 1e-6 on main `8b86c811aa` (hosted probe 49638762305), the same message. Not taken: the touch reads at `x = 2.5` (the torus's outer equator), `8e-8` from the pivot's reading against the row's `1e-9`, and `1.1e-7` from the origin's; a bound at the band's width could not tell the pivot from the origin, so which point a touch inside the band reports is the row's question, not a re-pin.

## Closed (2026-12-17)

Pinned red at ε 1e-6 by GREEN's lane A (PR 9523) with `test_utils::pinned_red::row` on the touch's name and reading; it runs as written at every other ε. Bisected to ORBIT's PR 7611 (`orbit/torus-touch-build`): probe 50000131131 on its first parent passes, probe 50000133977 on the merge `a3f44d57c5` fails with this message. Which point a touch inside the band reports, and the pin's lifting, are ORBIT's: `work/orbit/a-far-origin-pins-touch-inside-the-band-reports-the-equator-not-the-pivot.md`.
