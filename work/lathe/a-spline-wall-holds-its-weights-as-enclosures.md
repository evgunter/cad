---
id: a-spline-wall-holds-its-weights-as-enclosures
kind: unit
title: A spline wall holds weights that are intervals, so a loft with an arc in it builds over a parameter box
status: open
opened: 2026-12-25
priority: P1
cost: H
parent: an-enclosure-carrier-holds-point-weights-and-knots
---

INLANE's `an-enclosure-carrier-holds-point-weights-and-knots` lets a carrier hold knots and weights that are intervals, and stopped before its last slices (S5d to S5z). LATHE takes the weights of it, and leaves the knots as points. C6 (`crates/geom-brep/README.md`) already says that weights are the scalar's and may be intervals, so no ratified text changes.

## Why

An arc's weight is `cos(Δ/2)`, an enclosure at `Interval` from rounding alone. A carrier's door refuses it (`CarrierWeightNotAPoint`, `weight_channel` in `crates/geom/src/net.rs`). So no loft with an arc in a section builds in any drive, though the box touches nothing of the arc (`an_arc_loft_refuses_the_root_under_a_box_elsewhere`, `crates/editor-core/tests/e6_drive_over_a_loft_at_interval.rs`).

## What a probe showed, 2026-12-25

Main's walls, the door open for weights, on `86366678bd` and never pushed. Seconds to build, for tier 3 and for the volume, release, one run each; sections one unit apart, v-degree 1.

| arcs' bulges | `f64` | `Interval` | `Sym<Interval>` | volume pad, `f64` and `Interval` |
|---|---|---|---|---|
| a lens, 0.4 0.4 | 0.03, 0.02, 0.16 | 0.01, 0.07, 0.47 | 1.5, 0.6, 0.9 | 1.02639e-6, 1.02641e-6 |
| 0.4 0.4 0.4 | 0.03, 0.03, 0.09 | 0.02, 0.08, 0.16 | 1.4, 1.7, 0.6 | 5.64505e-6, 5.64506e-6 |
| 0.4 0.6 0.5 | 0.04, 0.03, 0.16 | 0.02, 0.09, 0.17 | 6, 124, 0.5 | 7.05049e-6, the same |
| 3.0 2.9 | 0.04, 0.02, 1.1 | 0.01, 0.08, 0.9 | 1.4, 201, 1.8 | 7.2348e-6, the same |

- Every volume meets its target, on the lane for weights that vary both ways.
- With the first bulge over 0.4 ± w against 0.5, at `Sym<Interval>`: it builds and passes tier 3 at w = 1e-12 and 1e-9. At 1e-6 check 4 is undecided (`SecondOrder`), and at 1e-5 the profile is (`ArcSpan`).
- Tier 3's minutes at a symbol are check 4's, and are a row of their own.

## The plan

**(a) The readers take enclosed weights, and the door stays shut.** Every `f64` result is main's bit for bit.

- `CurveCertData`, `SurfaceCertData`, `ComposedCurve`, `CarrierNet` and `PatchNet` take a weight as an `Interval`. `new` still takes numbers.
- **A forgotten reader does not compile.** `weights_f64_interim` is deleted, and `weights()` is on an `f64` carrier alone. A generic reader says which it means: `held_weights()`, the scalar's own, for arithmetic; `certified_weights()`, enclosures, for certification; `point_weights()`, an `Option`, for a reader that compares weights and so writes its refusal. `PatchNet` hands out no lower end.
- These pass a refusal on: `interior_iso_u`, `offset_derive` (two readers), a line seam on a rational column, a trim image, `quotient_weights`, the surface's knot operations.

**(b) The door lifts for weights.**

- **The seam's shared row** (`seam_envelope`): where the two weight rows are not one held column, its hull charges their difference, `2·max|b − x|·max|w − w'| / min w'`, with `x` a point of the net.
- **An arc rim's stated `ends`** against its column's (`iso_arc_envelope`): the difference moves the place on the row by at most a quarter of its share of the least weight, metered by the wall's stretch.
- **The mark "one column for the whole wall"** is set where the skin writes one column to every row, and carried by the operations that keep it. It answers whether the weights are constant along `v`. Equal brackets do not: two members of one bracket may differ.
- The volume takes the exact inner rule by the mark, and without it the lane for weights that vary both ways.
- **A loft builds one kind of wall at every scalar.** On `lathe/loft-exact-wall` the skin counts a strip's distinct weights by comparing values, which a wide one always fails, so equal arcs count apart and the wall's degree differs from `f64`'s. It counts by the mark.
- The rows that pin `CarrierWeightNotAPoint` ask what they name again: ten files in `sweep`, `editor-core` and `demos/tour`. The fixture of points goes where only weights kept it (`the-point-carrier-fixture-goes-when-the-carriers-door-lifts`).
- A row on the seam rows of `props/quad/cover.rs`. They compare brackets, and the one row kept encloses both laps' weights, so each lap's spans enclose their own member.

Not settled: the two charges are derived by hand and have no row yet.

## Still refused after it

More than v-degree + 1 sections at v-degree 2 or above: an averaged knot is a rounding wide, and knots stay points. A straight loft refuses there too.

## Done when

- A loft with an arc in its sections builds, passes tier 3 and is measured under a box that does not touch the arc, at `Interval` and `Sym<Interval>`.
- `an_arc_loft_refuses_the_root_under_a_box_elsewhere` certifies.
- Nothing reads a weight as one number without a refusal beside it: by the accessors' types where they can say so, and for `held_weights()` by the gate `wide-weight-readers.sh`, whose register says for each file what it does with a wide one.
