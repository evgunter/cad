---
id: the-morse-count-rows-floor-is-one-number-for-every-band
kind: issue
title: the Morse count row asks 500 transverse poses of 594 at every band, and 418 count at eps 1e-6
status: closed
opened: 2026-12-17
priority: P1
cost: M
closed: 2026-12-22
branch: orbit/morse-floor-per-band
pr: 9761
---



Filed by GREEN's lane A (`green/eps-1e-6-trio`), which pinned the row red
at ε 1e-6 (`work/green/main-red-the-morse-count-row-counts-418-transverse-poses-of-594-at-1e-6.md`).

## Measured

`geom-brep::all pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height`
(`crates/geom-brep/tests/pair_section.rs:1283`; its floor, `checked >= 500`, at `:1364`), at `CAD_TOLERANCE_EPS=1e-6`:

```
418 transverse poses counted of 594
```

against the row's floor of 500.

- Red at its own landing: hosted probe 50000139607 on PR 7617's merge
  `621f2ace06` (`orbit/tilted-torus-rim`, which added the row) counts 418.
  The PR gate ran it at the default ε only (it is a slow row).
- Red with the same count on main `5e043ae29` (probe 49999632623,
  2026-12-17), 82 s there.

The count is the poses whose value builds and decides no tangency. The row's
heights include critical values offset by `±1e-4` and `±1e-6` (`pair_section.rs:1322`), and at a
band of 1e-6 more of those escalate or decide a tangency than the floor of
500 allows. The floor is one number for every band.

## The question

Read the 176 poses not counted at 1e-6 against the band: an offset under
the band's reach cannot be decided transverse there, so the floor is either
the band's own count or a floor per band. When it is settled, take the pin
off the row (`test_utils::pinned_red::row` at `&[1e-6]`) in the same PR.

The row's cost at 1e-6 is SSIARITH's
(`work/ssiarith/a-near-critical-plane-torus-pose-proves-its-tube-and-then-spends-the-cell-budget-at-1e-6.md`).

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p geom-brep --ignore-default-filter -E 'test(=pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height)'`

## Closed (2026-12-22)

The floor follows from the band. A pose whose height lies within the
band's reach (its escalation, `K·ε`) of a critical value cannot be read
transverse; every pose past that reach must count its loops, with no
escalation and no tangency. The row now holds all of those to it, and
holds the reach under the offset `1e-4`, so the poses it checks are
never fewer than the 418 at the plain heights and the offsets `±1e-2`
and `±1e-4`. The pin at `&[1e-6]` is off.

The 176 poses not counted at 1e-6 are exactly the offsets `±1e-6`
(11 sines × 4 critical values × 2 signs × 2 orders), each under the
reach `1e-5`: 94 decide a tangency, 82 escalate. Measured with the
branch's row, release profile, on this box:

| ε | past the reach, counted | under it | time |
|---|---|---|---|
| 1e-9 (default) | 594 of 594 | none | 363 s |
| 1e-6 | 418 of 418 | 176: 94 tangency, 82 escalated | 153 s |
| 1e-12 | 594 of 594 | none | 1142 s |

With the reach halved below the zero band, the row goes red at 1e-6
naming all 176 poses (a `Tangency` margin reads the offset,
`9.99e-7`), so the check bites.

Pinned by `geom-brep::all pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height`.

Sweep for floors that are one number at every band (an
`assert!(count >= N)` over poses whose reading may escalate), and its
second pass (`>`/`<=` forms): no sibling outside an existing row. The
hit list and dispositions are on the PR. The one sibling-shaped red,
the spinning top's 97% floor at 1e-12, is already GREEN's open row
`main-red-the-spinning-top-lands-248-of-272-apex-planes-at-1e-12`.
