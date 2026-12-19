---
id: a-conics-walk-against-a-torus-a-sphere-or-a-wall-reads-its-distance-from-the-surface
kind: unit
title: a conic's walk against a torus, a sphere or a wall reads its distance from the surface
status: closed
opened: 2026-12-11
priority: P1
cost: H
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/conic-distance-walk
refs: [9001, 8299, 7523]
closed: 2026-12-19
---


Cut from the re-posing census's torus-walk unit (U3b), the ellipse rows
of its harmonic-noise unit (U3a) and the readers of PR 7523's third
decision, on the answer two designers reached after five rounds
(`[ev]` PR 9001, whose body carries both reports' sections for Ev).
**It builds before Ev answers PR 9001 and merges only after**: it
replaces a decision Ev approved, and it may newly refuse a class.

## What is built

The readers that certify where a circle or an ellipse meets a torus,
a sphere or a cylinder's wall walk one function: the conic's distance
from the surface, in metres, read at the conic's point.

- **Torus:** `δ = hypot(ρ − R, z) − r`, with `ρ` the point's distance
  from the axis and `z` its height over the equator plane. **Sphere and
  wall:** the distance from the centre or the axis, less the radius.
- **The order is the walk's present one** (`half_angle::Local`: the
  value and three derivatives at a cell's middle, read signed, and a
  bound on the fourth derivative over the cell).
- **One rates helper** bounds, over a cell, the derivatives of `ρ` (or
  of the distance from a sphere's centre) and of the height, from the
  amplitudes of two simple forms along the conic: a squared distance
  (from a point or an axis) and a height. Each amplitude is a short
  chain on the stored numbers, a difference of squares formed as
  `(a − b)(a + b)`. The fourth-derivative bound of `δ` is built from
  those rates and the least distance to the torus's core circle over
  the cell; the designers' bound and its derivation are in PR 9001's
  body and are their claim, to be re-derived and sample-checked on the
  crate against a high-precision oracle before anything rests on it.
- **A cell that may reach the axis, the core circle or the sphere's
  centre is decided on its value alone.**
- **Signs, where a root is placed and clear margins are in metres**,
  from the distance at the point.
- **A crossing too shallow to place is the tangent pose, decided
  first**, its band reaching to the run's rounding reach, read through
  the one `Tolerance` door ("Float rounding", "Re-posing, never
  charging"). That replaces the root slack's rounding share.
- **What goes, each with the re-posing that replaces it, never before
  it:** the harmonics read as walked values (their `noise` and `terms`),
  the torus quartic and its jet as the walked function
  (`implicit::{conic_torus_jet, conic_torus_residual,
  conic_torus_implicit, conic_torus_split}`), the `Rounded` in the
  jets, the circle walk's 16× charge, `CEILING_PAD`, `ring_floor` and
  the ratios that convert the quartic to metres. `conic_torus_jet`'s
  charge is load-bearing until the torus reads the distance: a pinned
  row certifies a false miss without it.
- **The half-angle ladder leaves these doors**
  (`work/hone/half-angle-ladder-escalates-in-its-own-metric.md`).

## What it must show

- **Main answers carriers winding round a tube today** (the designers
  measured it on the crate: 169 of 192 on large tubes, 45 of 48 and 57
  of 66 on two other sets), **and head keeps answering them.** A
  base-against-head battery on bodies the suite does not hold: carriers
  along the tube, winding round it at stand-offs of 1e-7 to 1e-5 m,
  Villarceau circles, thin and fat rings, tubes of 0.25 to 300 m, at
  ε = 1e-8, 1e-9 and 1e-12; spheres and walls beside the anchor and far
  from it; counts of verdicts that differ, by direction.
- **The class that newly refuses is counted on the crate and sent to
  the orchestrator before the PR branch is pushed.** A prototype put it
  at 3 of 38 rows on nearly closed rings (`R = 100, r = 99.9` at 1e-7
  inside; `R = 300, r = 299.99` at 1e-5 and 1e-7 inside).
- **The walk's cost on hugging carriers**, in cells and in time,
  beside main's.

## Not this unit

- The cone's doors: Ev rules on PR 9001 whether the cone reads the same
  distance or its own degree-two form.
- `parallel_roots`' `acos` argument
  (`work/germ/` holds its row); `meridian`'s charge measured from the
  world origin; `CircleSphereHarmonic::frame_error`: each is filed or
  left where it is, with evidence.

**Tier:** dual review (H: a certified bound new to the tree, on four
programs' shared ground, replacing a decision Ev approved).

## Closed

PR 9591 merged to main on 2026-12-19 (`ab8d774cae`), on head `4f2bd9f7c6`: the second-reviewer row, after fix pass 3 at `188fa1b71e`. PR 9001, the walk's sentence that Ev approved on 2026-12-18, merged right after it (`913914ee40`). Two newly refusing classes are disclosed and pinned: D3, and E1, the line door, filed P1 as `the-line-door-refuses-a-near-tangent-line-whose-end-stands-on-the-wall`.
