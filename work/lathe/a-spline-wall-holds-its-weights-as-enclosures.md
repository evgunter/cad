---
id: a-spline-wall-holds-its-weights-as-enclosures
kind: unit
title: A spline wall holds weights that are intervals, so a loft with an arc in it builds over a parameter box
status: closed
opened: 2026-12-25
priority: P1
cost: H
closed: 2026-12-27
pr: 11808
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

- **The seam's shared row** (`seam_envelope`): where the two weight rows are not one held column, its hull charges their difference, `2·max|c − x|·max|w − w'| / min w'`, with `x` a point of the net (`weight_rows_apart`).
- **An arc rim's stated `ends`** against its column's (`iso_arc_envelope`): the difference moves the place on the row by at most a quarter of its share of the least weight, metered by the wall's stretch (`arc_places_apart`). `pcurve_cache/weights_apart_rows.rs` holds both bounds against sampled members.
- **The mark "constant along `u`, along `v`"** (`ConstantAlong`, `crates/geom/src/surfaces/nurbs.rs`): `new` sees it where the weights are one value in every channel. The skin states it for a path sweep, which places one profile on every station, and for a side beside corners; the ruled sheet states it too. The operations that keep it carry it. A loft's sections are profiles of their own, and it does not state it of them. Equal brackets are not it: two members of one bracket may differ.
- The volume takes the exact inner rule by the mark, and without it the lane for weights that vary both ways. The face's area gauge, a tripwire for a defect, is asked over numbers alone.
- **A loft builds one kind of wall at every scalar.** The skin tells a constant lane by numbers, or by one value in every channel.
- **The curvature arm beside a wall** (`patch_bound.rs`) reads the quotient at the weights as held. It read a wide one as no number, so no wall over a box had an arm, the crossing at an arc's rim was left out of the record, and every drive over an arc loft refused `Parted`.
- **A chart cell's size** (`spline_trim.rs`) counts both ends of a coordinate. It read none off an interval, so a point beside a wall over a box was never placed.
- The rows that pinned `CarrierWeightNotAPoint` ask what they name again, and the refusal is deleted.

## Still refused after it, each on a row of its own

- **A lune's tip** where its pose rounds: `work/embedsmooth/a-lunes-wall-refuses-at-its-tips-at-interval-where-its-pose-rounds.md`.
- **A section of a spline wall that needs the march**, which runs at `f64` alone, whatever the weights: `work/boxfinish/a-plane-does-not-march-against-a-curved-spline-wall-over-a-box.md`.
- **The move of a lofted arc prism's cap**, whose wall does not know that its two sections' weights are one: `work/lathe/a-loft-of-one-arc-twice-does-not-know-its-weights-are-one.md`.
- **An arc loft over a box of its bulges** wider than about a hundredth of ε, mostly in the profile's own gates: `work/profile/an-arc-loft-over-a-bulges-box-refuses-in-its-profile-from-a-thirtieth-of-epsilon.md`.
- **More than v-degree + 1 sections at v-degree 2 or above**, spaced by their measured chords: an averaged knot is a rounding wide, and knots stay points. A straight loft refuses there too: `work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`.

## Done when

- A loft with an arc in its sections builds, passes tier 3 and is measured under a box that does not touch the arc, at `Interval` and `Sym<Interval>`.
- `an_arc_loft_certifies_under_a_box_elsewhere` (it was `an_arc_loft_refuses_the_root_…`) certifies, and `a_loft_of_arcs_over_their_own_box_certifies` where the box is the arc's.
- Nothing reads a weight as one number without a refusal beside it: by the accessors' types where they can say so, and for `held_weights()` by the gate `wide-weight-readers.sh`, whose register says for each file what it does with a wide one.
