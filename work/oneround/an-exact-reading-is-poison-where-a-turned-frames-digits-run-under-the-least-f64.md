---
id: an-exact-reading-is-poison-where-a-turned-frames-digits-run-under-the-least-f64
kind: issue
title: A conic or a ray turned a few times by quarter turns refuses, since an exact reading of it is poison under the least f64
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-24
branch: oneround/belly-past-the-exact-range
---

A quarter turn's matrix holds `cos(π/2)` as it rounds, 6e-17, so frames
turned several times store entries of its powers: 1e-49, 1e-66. They say
nothing of the frame's direction. Two readings that are exact at `f64`
answered NaN where a product of such entries runs under the least `f64`,
and whatever was decided on them refused.

Counted on main `179116d2c9`:

| Reading | Turned together | Quarter turns | NaN |
|---|---|---|---|
| `Real::harmonic_belly`: a circle's depth past a plane | a circle and planes | 3 (and half turns) | 0 of 4,374 |
| the same | the same | 4 (and half turns) | 48 of 39,366 |
| `Real::quartic_sign_algebra`: how often a ray crosses a torus | a torus and rays | 2 | 8 of 324 |
| the same | the same | 3 | 42 of 1,944 |

`line_torus_roots` refused every one of those rays, and answers each at
rest.

**The cure.** Past the expansions' range both read the same terms at
`exact::Dyadic`, which has no least magnitude, as `exact::line_side`
already did, by one body for each (`exact::ring`). They are poison now only where an input is not finite or the
answer overflows. Scaling the plane's normal by a power of two was tried
for the belly and left 28 NaN on ONEROUND's motion step, where it left
1,283 before.

**Not changed.**

- At `Interval` both fall back past that range to their plain enclosure,
  which is sound. No turned frame reaches that as a stated point: a lifted
  one is no stated point after its first turn
  (`work/germ/a-lifted-frames-interval-belly-reads-the-plain-enclosure.md`).
- `f64::axis_foot` reads its plain formula where a nonzero input is under
  `2^-100`, which a second quarter turn's 4e-33 is. It never refuses. The
  review read 1,600 poses with a datum 1.2e6 m along the axis: 10 fell
  back, and the worst was off by 1.1e-16.
