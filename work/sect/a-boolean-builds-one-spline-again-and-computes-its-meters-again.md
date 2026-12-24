---
id: a-boolean-builds-one-spline-again-and-computes-its-meters-again
kind: issue
title: A ball × cylinder boolean builds the same spline carriers again, and each copy computes its speed meters again
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
cost: M
pr: 10297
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

## 2026-12-24: traced, and closed by PR 10297

Every curve of more than 60 controls was logged where it computed a
meter, on every thread, before and after. The trees are
`sect/certificate-over-a-span` with PR 9707 merged in locally (before), and
PR 10297's `12d5a5cb94`, which holds that PR from main (after). Computes /
distinct curves:

| | ball ∪ rod | after | ball ∖ stub | after |
|---|---|---|---|---|
| `speed`, `f64` | 8 / 8 | 8 / 8 | 6 / 6 | 5 / 5 |
| `speed_sup`, `f64` | 8 / 8 | 8 / 8 | 6 / 6 | 6 / 6 |
| `speed`, `Interval` | 16 / 4 | none | 16 / 4 | none |
| `speed_sup`, `Interval` | 16 / 4 | 4 / 4 | 16 / 4 | 4 / 4 |
| `accel`, `f64` | 4 / 4 | 4 / 4 | 1 / 1 | 1 / 1 |
| `accel_spans`, `f64` | 1 / 1 | 1 / 1 | 0 | 0 |
| all | 53 / 29 | 25 / 25 | 45 / 21 | 16 / 16 |

So no meter that a curve holds is computed again. The `f64` repeats went
with PR 9707: a trace of this branch without it (`bff4d9fb38`) has 42
computes of `speed` over 10 curves, 40 of them by the wedge's walk
(`edge_wedge`'s `carry`, through `curvature_hi_over`) on clamped views
built anew.

**Every repeat left had one door**, `quad_lane::certified_edge`, which
reads a face's loop edge at `Interval`. Four spline edges, each on two
faces, each face read twice (check 6's side, `material_sign`, and the
volume, `cut_face_lane`): four certified copies an edge, and
`length_bound` asked each for its speed. `length_bound` read
`carrier_speed::speed_range` since commit `41872e5024`, both halves of it,
and dropped the floor.

| door | what it did | what was done |
|---|---|---|
| `length_bound` and the other readers of one half of a speed bound | computed the other half and dropped it: 16 `Interval` floors | each asks its half: `carrier_speed::speed_sup`, `speed_inf`, `speed_sup_between`, `speed_inf_between`, `curve_pair::Span::speed_inf` |
| `certified_edge` | a new `Interval` curve for each face and reading: 12 of 16 | the curve holds its brackets, and the walk that reads brackets serves them wherever it meets a carrier (`geom_core::lift::Walk::shared`) |

## What is left, each on a row of its own

- **Span speeds are held by no curve**: 49 asks for 8 curves on ball ∪
  rod and 44 for 8 on ball ∖ stub, at `f64`.
  `work/tesslane/a-nets-speed-table-is-rebuilt-on-every-ask.md`.
- **An edge on a loop builds its clamped view at every certification**:
  `an-edge-on-a-loop-builds-its-clamped-view-again-at-every-certification`.
- **The side reading and the volume each build a face's terms whole**:
  `work/lathe/tier3-lane-side-reading-costs-a-second-per-transversal-body.md`.

Built twice too, and not worth a row: `projected::framed_net` (40 builds
for 16 nets, under 0.001 × 10⁹ instructions) and `projected_hull_lane`'s
nets at `Interval` (16 for 8, no meter asked).
