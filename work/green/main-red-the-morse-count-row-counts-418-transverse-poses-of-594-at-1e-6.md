---
id: main-red-the-morse-count-row-counts-418-transverse-poses-of-594-at-1e-6
kind: issue
title: main red at eps 1e-6: the Morse count row counts 418 transverse poses where it asks 500
status: open
opened: 2026-11-30
priority: P1
cost: M
---



Filed by SECTARMS's `sectarms/limb3-halves-cover` lane (PR 7776), which met the row red while running its own.

## Measured

`geom-brep::all pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height`
(`crates/geom-brep/tests/pair_section.rs`) at `CAD_TOLERANCE_EPS=1e-6`:

```
418 transverse poses counted of 594
```

against the row's floor of 500.

- Red on main `556dcd1c6c` (2026-11-25), run alone, 226 s.
- Red with the same count on PR 7776's merge with main `5c8dcc4210`
  (2026-11-30).
- It was not run at the default ε on main by this lane.

The count is taken before any carry: it is the poses whose value builds
and decides no tangency, so at 1e-6 more of the row's near-critical
heights (offsets of `1e-4` and `1e-6` from a critical value) escalate or
decide a tangency than the floor allows for. The floor is one number
for every band.

## What would answer it

Read the 176 poses that are not counted at 1e-6 against the band: the
offsets under the band's reach cannot be decided transverse there, so
the floor is either the band's own count or a row per band.

PR 7776 also moves this row's cost at 1e-6, on the carries it runs after
the count
(`work/ssiarith/a-near-critical-plane-torus-pose-proves-its-tube-and-then-spends-the-cell-budget-at-1e-6.md`).

## Re-read on main (PICKUP, 2026-12-15)

Still red at ε 1e-6 on main `8b86c811aa` (hosted probe 49638768357). Not taken: whether the floor is one number for every band or scales with the band's reach is the row's open question.
