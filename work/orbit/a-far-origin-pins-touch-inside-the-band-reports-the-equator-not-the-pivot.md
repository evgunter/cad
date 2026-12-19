---
id: a-far-origin-pins-touch-inside-the-band-reports-the-equator-not-the-pivot
kind: issue
title: at eps 1e-6 the far-origin pin's touch reads at the outer equator, 8e-8 from the pivot the row asks to 1e-9
status: open
opened: 2026-12-17
priority: P1
cost: M
---



Filed by GREEN's lane A (`green/eps-1e-6-trio`), which pinned the row red
at ε 1e-6 (`work/green/main-red-a-far-origin-moves-a-pins-touch-off-the-pivot-at-1e-6.md`).

## Measured

`topo boolean::section_cert::section_cert_rows::a_far_origin_does_not_move_a_pins_offset`
(`crates/topo/src/boolean/section_cert_rows.rs:1734`; its `1e-9` bound at `:1762`), at `CAD_TOLERANCE_EPS=1e-6`:

```
the touch is read off the pivot: Touch { name: "ct_critical_gap", at: Point3 { x: 2.5, y: 0.0, z: -9.500972523989054e-11 }, apex: false }
```

- Bisected to PR 7611's merge `a3f44d57c5` (`orbit/torus-touch-build`):
  hosted probe 50000131131 on its first parent passes, probe 50000133977 on
  the merge reads the message above. The nightly saw it first on main
  `6a680cb845` (2026-11-24), green the night before on `dc263f8553`.
- Red with the same message on main `5e043ae29` (probe 49999632623,
  2026-12-17).
- Green at the default ε.

The touch is named at `geom_brep::rows` (`crates/geom-brep/src/rows.rs:421`, `gap: "ct_critical_gap"`). The row asks the touch within `1e-9` of the pivot's reading
`(2.5 − 8e-8, 0, 0)`. Since 7611 the touch reads at the outer equator,
`x = 2.5`: `8e-8` from the pivot's reading and `1.1e-7` from the origin's.

## The question

A bound at the band's width could not tell the pivot from the origin, so
re-binding the row to the band is not the answer. Read which point a touch
inside the band should report once 7611 reads it by its near band: the
pivot's nearest ruling (the row's claim), or the equator, in which case the
row's claim moves with it. When it is settled, take the pin off the row
(`test_utils::pinned_red::row` at `&[1e-6]`) in the same PR.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p topo -E 'test(=boolean::section_cert::section_cert_rows::a_far_origin_does_not_move_a_pins_offset)'`
