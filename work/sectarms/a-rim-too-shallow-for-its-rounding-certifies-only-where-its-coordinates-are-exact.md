---
id: a-rim-too-shallow-for-its-rounding-certifies-only-where-its-coordinates-are-exact
kind: issue
title: A rim leaning too little for its rounding certifies only where f64 holds its coordinates exactly
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Filed by the `sectarms/spline-node-at-rest-osculating` lane, from a probe
of 480 leaning rims (a lofted wall whose rim lies on a sphere or a
cylinder, along a side of the wall).

## What

At ε 1e-9 and size 100 (a 22.5 m rim), 17 rims whose wall leans by 1e-4
(spheres; the evenly leaning cylinder) or 1e-5 (cylinder) at its
shallowest certify upright. Turned about an axis they refuse
`TubeNotOneArc { cause: Undecided }`, and 11 of them do with the
sphere's or cylinder's stored frame alone spun. Smaller sizes, and every
size at ε 1e-6, answer alike.

The rim is read as the side's piece where every zero beside it lies within
ε of it (`ssi::boundary::side_cover`): within `|φ|`'s bound along the side
over the slope across it. That bound is rounding. Measured at the
shallowest window:

| rim | held | bound on the distance to the partner, m | cover's distance, m |
|---|---|---|---|
| sphere, 1e-4 at an end | upright | 8.2e-15 | 9.2e-10 |
| | turned | 2.7e-14 | 2.0e-9 |
| | spun | 2.7e-14 | 2.0e-9 |
| cylinder, leaning 1e-4 | upright | 8.5e-15 | 5.0e-10 |
| | turned | 2.3e-14 | 1.1e-9 |
| | spun | 2.1e-14 | 1.1e-9 |

PR 9826's reviewer separated the rounding of the stored coordinates from
the turned axes: an exact quarter turn changes none of 160 answers, and a
turn of 1e-7 rad changes the same family as a large one. By their count 11
to 19 of the upright certificates at size 100 rest on coordinates `f64`
holds exactly.

Upright, some of the pair's coordinates are exact in `f64` and round
less. Both answers are sound, and the refusal is typed. The turned pose's
own net is rounded too, so its rim does stand off the partner by a few
1e-15 m. How much of the bound is that and how much is the interval
reading's own width was not measured.

`pair_section::spline_implicit::rest_rows::a_leaning_rims_answer_does_not_turn`
leaves these poses out (`covered`).

## Done when

The rows ask these poses and they answer alike however held, or the
reading's width is shown to be no more than the coordinates' own rounding,
and this item says so and is dropped.
