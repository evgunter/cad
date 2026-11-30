---
id: main-red-a-far-origin-moves-a-pins-touch-off-the-pivot-at-1e-6
kind: issue
title: main red at eps 1e-6: section_cert_rows' far-origin row reads its touch off the pivot
status: open
opened: 2026-11-30
priority: P1
cost: M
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
