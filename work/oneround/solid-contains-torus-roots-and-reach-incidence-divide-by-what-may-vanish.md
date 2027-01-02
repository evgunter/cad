---
id: solid-contains-torus-roots-and-reach-incidence-divide-by-what-may-vanish
kind: issue
title: Two rounding charges in solid_contain cover quotients the admission floor does not: a torus root over its vanishing incidence, and a reach's incidence over a carrier's least radius
status: closed
opened: 2026-12-24
priority: P1
cost: H
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/solid-contain-quotients
closed: 2026-12-27
pr: 11880
---


Two of the ten sites of
`world-difference-chains-exceed-the-admission-floor-at-the-diagonal`
keep their charges (`bare-rounding: re-pose`), because the interval test
of `crates/geom-core/README.md` ("Float rounding") does not hold them
within the floor's 32 u·D. Neither is of the rule's form: each divides by
a quantity that may vanish.

**A torus's roots along a ray** (`crates/topo/src/solid_contain.rs`,
`carrier_roots`' `FaceGeo::TorusPatch` arm and the crossing walk's
`FaceGeo::Torus` arm: `rounding_charge(t.abs())`). The root's place along
the ray is the carrier's rounding over the ray's incidence on it. Read at
`line_torus_roots` against a 50-digit root, at the least ε, with the ray's
start and the torus a diagonal apart and radii 1 cm to 100 m: median 0.8
u·D, 99% under 23, at most 1,670 u·D, at an incidence of 3e-4. Every root
past 32 u·D met the tube at an incidence under 0.3; at 0.3 and over the
worst of 10,288 was 13. The charge is about 7.7 u·D, so it does not cover
the shallow roots either.

**A reach's incidence** (`reach_reading`'s `+ rounding_charge(1)`, read by
`reach_margin`). The incidence carries the carrier's tilt at the root, the
residual there over the least radius of curvature, and the rise is that
times the root's distance `off` from the passage, which the box alone
bounds. On a cylinder met near its axis's direction, `off` up to 900 m,
the rise's `f64` value stands from its enclosure by:

| radius | worst, u·D |
|---|---|
| 10 m | 259 |
| 1 m | 2,602 |
| 0.1 m | 25,493 |
| 1 cm | 270,023 |
| 1 mm | 2,286,870 |

These figures are the enclosure's width; the `f64` value's own error is
smaller and was not measured.

## What would close it

- The root: the ray's tangency to the tube decided first, at the band, so
  a root is placed only at an incidence decided off zero, and its slack is
  a length over that incidence.
- The rise: read as a length without the division, for example the ray's
  climb off the carrier between the passage and the root taken from the
  two points' own distances.
- Then the two charges go, and `ray_reach incidence, rise`
  (`crates/topo/src/admission_family_rows.rs`), which is printed today, is
  held.

## 2026-12-27: what closed it, and what did not

The reach's rise is read without its division, and `ray_reach climb, clearance`
is held (`admission_family_rows.rs`). The two charges are gone.

**The torus's half is not closed here.** The count of a ray's crossings is read
on the surface, but where each root stands is the quartic's word, off by more
than the band at a thin tube or a large ring. That is
`a-lines-root-on-a-thin-ring-is-placed-tens-of-epsilon-off-its-crossing` (P0).
