---
id: a-far-origin-pins-touch-inside-the-band-reports-the-equator-not-the-pivot
kind: issue
title: at eps 1e-6 the far-origin pin's touch reads at the outer equator, 8e-8 from the pivot the row asks to 1e-9
status: closed
opened: 2026-12-17
priority: P1
cost: M
closed: 2026-12-22
branch: orbit/far-origin-touch
pr: 9762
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

## Closed

The equator is right, so the row's claim moved; no kernel change. PR
7611 made a torus touch's `at` the actual pose's deepest point, on the
torus. Its body says so ("Its `at` is the actual pose's deepest point"),
and so do topo's `section_cert` module docs, "A touch": "read off its
own axis rather than the parallel reading's pivot". So does
`parallel_cylinder_touch` in `geom-brep/src/pair_section/torus_arms.rs`:
the tube point about the core point toward the wall, on that point's
normal through the wall's own axis. The row was written when `at` was
the wall's nearest ruling at the pivot (`c + toward·(e − rc)`, the
point 7611 replaced), and its `2.5 − 8e-8` was that reading.

Measured at the old pose, at 1e-6: `at = (2.5, 0, −9.50097e-11)`,
`9.7e-15` from the torus point nearest the pin's axis,
`(R + r cos t, 0, −r sin t)`. The `−r·t` is the tilt's shift around the
tube, which a reading off the parallel pose drops.

**The row was also vacuous at every ε but 1e-6.** At the default ε,
1e-9 and 1e-12 it read `Unmarched` and passed through its silent
refusal arm, because the `1.9e-10` tilt is not `Zero` at the pair's
lever at the default ε. Tilts of `7e-11` and less read the parallel
pose, and the scrape loop with its witness at `x = 2.5 − 8e-8`.

What landed in
`topo boolean::section_cert::section_cert_rows::a_far_origin_does_not_move_a_pins_offset`:
- The pose is tilted `5e-11` with its origin 3.8 km out, so the drift is
  still `1.9e-7` and the tilt is `Zero` at the default ε. It reads
  `Components`, the one null loop.
- At 1e-6 and 1e-7 the touch must stand within `1e-12` of the deepest
  point (measured `1.1e-14`; the tilt's shift is `2.5e-11`).
- A refusal is red at the default ε. Elsewhere it stands down: R-tan at
  1e-8, R-march at 1e-10 and 1e-12.
- The `&[1e-6]` pin is off.

Mutants, run locally:
- The pivot read at the partner's stored origin
  (`axis_pose`'s `at = partner.origin`): red at the default ε, as a
  refusal there.
- The touch read off the parallel pose (`to_wall = toward`): red at
  1e-6, `z: 0.0` against `−2.5e-11`.

Sweep for the same mistake, a torus touch's `at` asserted at a point
read off the partner or the pivot rather than the deepest point: every
`t.at` assertion in topo's `section_cert*_rows.rs`. Each other hit is
an exact pose, where both carriers hold the point, or the `centres`
check on a pushed pose, which reads `at` as the loop's centre on the
torus. The second pass looked for a touch read by destructuring, or as
geom-brep's tangent component in a test, and found none. Case B
(`a_far_origin_does_not_make_a_wall_coaxial`) is the row's sibling with
a tiny tilt and silent arms. It reads `Components` at the default ε, so
it is not vacuous.

