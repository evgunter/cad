---
id: a-two-chart-tube-refuses-a-clean-span-where-its-wall-crosses-elsewhere-on-the-chart
kind: issue
title: The two-chart tube refuses one-arc on a clean span of a NURBS x NURBS edge whose section crosses itself elsewhere on the chart, where the chart tube certifies the same geometry
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found by `oneround/spline-tube-check` (PR 9842) while it built the
NURBS × NURBS tube's transversality row.

## Measured

The fixtures are in
`crates/geom-brep/tests/an_intersections_crossing_between_samples_is_read_over_its_span.rs`.
The geometry:
- **The flat chart** is `bilinear` over `[−0.1, 1.1]²` at `z = 0`: the plane `z = 0`, presented as a chart.
- **The wall** is `ruled_wall(k)`, a bilinear wall ruled through the diagonal carrier `diagonal()`.
- **The second branch.** The wall's ruling at chart `u = 1/(1 − k)`, carrier `t = −0.1 + 1.2·u`, lies flat in `z = 0`. That ruling is a second branch of the section, crossing the diagonal there. For `k = −1` it is at `u = t = 0.5`; for `k = −½`, at chart `u = ⅔`, carrier `t = 0.7`. For `k = ½` there is none on the chart.

The run was `EdgeCurve::certify` of an `Intersection`, witnessed at mid-span, at `f64`:

| `k` | span | flat chart × wall (two-chart tube) | plane `z = 0` × wall (chart tube) |
|---|---|---|---|
| −1 | (0, 0.2), (0, 0.4), (0.7, 1), (0.8, 0.95) | `TubeNotOneArc { rungs: 20, Undecided(ssi_tube_one_arc, MarginDiag(Invalid)) }` | `Ok` |
| −½ | (0, 0.2), (0, 0.4), (0.8, 0.95) | the same | `Ok` |
| ½ | all four | `Ok` (~0.36 s) | `Ok` |

- **Reproduced by PR 9842's review.** k ∈ {−1, −½, −0.01, 0} refuse a clean span with `TubeNotOneArc { rungs: 20, .. }` in 3–5 s while plane × wall certifies; k ∈ {0.01, 0.1, ½} certify.
- **The same at every ε run.** At ε 1e-12 it is identical. At ε 1e-6 it is identical, except that the ladder stops at 12–13 rungs.
- **The cost.** Each refusal costs 3–5.5 s in a local debug build.
- **The spans are clean.** Each lies at least 0.1 of the parameter from the crossing; (0, 0.2) lies 0.3 from it at `k = −1` and 0.5 at `k = −½`, so its locus is one arc, transverse throughout. The chart tube proves that on the identical point set.
- **What it shares with other rows.** An invalid margin is an enclosure that went NaN, not a verdict. The symptom is the one `work/pcert/the-tube-reads-an-invalid-margin-on-a-steinmetz-branch-clear-of-its-crossing.md` records for the analytic rung-3 tube: a clean branch, with a crossing elsewhere on the pair.
- **How it differs from `a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary`.** No end of these spans is on a chart side, and no rim lies along a boundary row.

## Doors

Tried: `topo::section_near` (the import path's section door) on the flat chart and the wall, seeded with the diagonal over (0, 0.2), at ε 1e-9.
- **At `k = −1` it refuses first:** `FromMiddle(PairBoundaryUnresolved { pieces: 262144, cause: Unresolved })`. That refusal comes before the tube, and is of a different kind.
- **At `k = ½`** it builds a NURBS section.

So no public door tried reaches this refusal today. The section door's own refusal of the same pair is worth reading together with it.

## What closing it takes

1. Find which box of the two-chart one-arc walk reads NaN on a clean span, and whether the pads or the walk reach the crossing branch.
2. Then either certify the clean spans, as the chart tube does, or close the row with the reason the two-chart walk cannot.
