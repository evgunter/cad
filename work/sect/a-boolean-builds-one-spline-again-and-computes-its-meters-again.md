---
id: a-boolean-builds-one-spline-again-and-computes-its-meters-again
kind: issue
title: A ball × cylinder boolean builds the same spline carriers again, and each copy computes its speed meters again
status: open
opened: 2026-12-23
priority: P1
cost: M
---


Found by the `sect/projected-certificate-cost` lane (PR 10138,
2026-12-23). The counts are in
`work/nurbs/a-curve-cloned-before-its-speed-meters-first-read-computes-them-again.md`,
"counted again, and clones share their cells".

With PR 9707 in, ball ∪ rod computes a curve's meters 57 times for 29
distinct pairs of curve and meter. Clones share their meters, so the 28
repeats are curves built anew from the same numbers: each of the four
`Interval` carriers four times, and six of the ten `f64` carriers two or
three times. A compute is about 0.09 × 10⁹ instructions at `f64` and
0.16 × 10⁹ at `Interval`, so the repeats are about 3 × 10⁹ of the
operation's 30.5 × 10⁹, a tenth. Ball ∖ stub repeats 28 too (53 over 25).

Which doors rebuild the curves is not traced. That comes first: a rebuild
that nobody needs is dropped, and one that lifts or cuts a curve is asked
whether it can keep the original. A cache keyed by a curve's numbers is
not the aim.

It is P1 because it stands between
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`
and its target. Trace it on `sect/certificate-over-a-span` (or on main
once that is in), which stops proving some edges again and may remove
part of these builds with it.

## 2026-12-24: traced (`sect/one-spline-built-once`)

Counted again on `sect/certificate-over-a-span` with main (PR 10138) and,
locally, PR 9707 merged in. Every curve of more than 60 controls was
logged where it was built and where it computed a meter, on every thread.
Computes / distinct curves:

| | ball ∪ rod | now | ball ∖ stub | now |
|---|---|---|---|---|
| `speed`, `f64` | 8 / 8 | 8 / 8 | 6 / 6 | 6 / 6 |
| `speed_sup`, `f64` | 8 / 8 | 8 / 8 | 6 / 6 | 6 / 6 |
| `speed`, `Interval` | 16 / 4 | none | 16 / 4 | none |
| `speed_sup`, `Interval` | 16 / 4 | 4 / 4 | 16 / 4 | 4 / 4 |
| `accel`, `f64` | 4 / 4 | 4 / 4 | 1 / 1 | 1 / 1 |
| `accel_spans`, `f64` | 1 / 1 | 1 / 1 | 0 | 0 |
| all | 53 / 29 | 25 / 25 | 45 / 21 | 17 / 17 |

**The `f64` repeats were gone already** on that branch. It proves fewer
edges again, which is the likely cause; which of its changes took them was
not traced. **Every repeat left had one
door**, `quad_lane::certified_edge`, which reads a face's loop edge at
`Interval`. Four spline edges, each on two faces, each face read twice
(check 6's side, `material_sign`, and the volume, `cut_face_lane`): four
certified copies an edge, and `length_bound` asked each for its speed.
Main had made that dearer since the count above: `length_bound` reads
`carrier_speed::speed_range` since commit `41872e5024`, both halves of it,
and drops the floor.

| door | what it did | what was done |
|---|---|---|
| `length_bound` and 20 more readers of one half of `speed_range` | computed the other half and dropped it: 16 `Interval` floors | they ask `carrier_speed::speed_sup` or `speed_inf` |
| `certified_edge` (`LoopEdge::read_brackets`) | a new `Interval` curve for each face and reading: 12 of 16 | the curve holds its brackets, as it holds its projection, and the read serves them |
| `certified_traversed` | the same, for a winding's edges | the same |

Callgrind, `--release`, whole process, 10⁹ instructions:

| | main thread | all threads |
|---|---|---|
| ball ∪ rod | 35.03 → 31.42 | 43.63 → 35.32 |
| ball ∖ stub | 25.81 → 23.80 | 30.57 → 25.97 |

`length_bound` alone is 9.31 → 1.01 on ball ∪ rod. The base is this
branch's, so the figures are not to be set against the 30.5 of the
section above.

**Rebuilt still, with no meter of the four computed again**:

| door | builds / distinct | why |
|---|---|---|
| `PeriodicNurbs3::clamped_view`, by check 0 and `ReadSpec::of` | 82 / 8 views, 0.54 | the edge stores the loop and a span, and a check's view is dropped with it. Several good answers: `an-edge-on-a-loop-builds-its-clamped-view-again-at-every-certification`, which also has the span speeds that PR 9707 reads on each |
| `projected::framed_net` | 40 / 16, under 0.001 | the carrier in the chart's frame: another curve by right, built at the mint and again at its certificate |
| `projected_hull_lane`'s nets at `Interval` | 16 / 8 | the same net read twice in one certificate; no meter is asked |
| `ProjectedEdgeQ::of_image`'s net at `Interval` | 16 / 8, 0.57 a thread | the side reading and the volume each build the face's terms whole: `work/lathe/tier3-lane-side-reading-costs-a-second-per-transversal-body.md` |
| `ring_path::SplineArc::of_section` | 8 views, 0.05 | clamped views again |
