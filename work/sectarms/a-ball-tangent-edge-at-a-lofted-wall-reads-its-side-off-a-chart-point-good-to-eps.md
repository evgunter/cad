---
id: a-ball-tangent-edge-at-a-lofted-wall-reads-its-side-off-a-chart-point-good-to-eps
kind: issue
title: An edge tangent to a lofted wall reads its side of the wall off a chart point good to eps only, so a ball of radius 0.3 with its pole on the wall escalates at a sector side
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `sectarms/a-loop-on-a-spline-chart` (PR 10281) and measured on
main `3e5f297869`.

## What

The host is a loft of squares of half-widths 1, 1.25, 1 at `z = 0, ½, 1`,
degree 2, whose wall stands at `x = 1.25 − (z − ½)²`. A ball of radius 0.3
at `(1.25, 0, 0.5)`, poled along `y`, has both poles on the wall. Every op
refuses

```
Escalated { Coincidence(SectorSide, Moot), geom_brep::EntersRead::Enters }
```

| ε | margin |
|---|---|
| 1e-6 | `−1.1444e-6` = `−1.2 · 2⁻²⁰` |
| 1e-9 | `−1.1176e-9` = `−1.2 · 2⁻³⁰` |
| 1e-12 | `−1.0914e-12`, about `−1.2 · 2⁻⁴⁰` |

At ε 5e-10 the reading passes, and so do radius 0.2 at every ε above and
0.25 at 1e-9: each then stops at
[[a-marched-arc-ending-on-a-balls-pole-has-no-image-on-the-sphere-chart]].
The same ball on a round post of radius 1 passes it at 1e-6, 1e-9,
5e-10 and 1e-12.

Raised to `(1.25, 0.03, 0.5)`, the ball of radius 0.3 refuses alike at 1e-9
and builds at 1e-6, in every op and order (PR 10689). The margin is about ε
at every ε, so which side of the band's edge it lands on is rounding. The
poses are the rows `a_larger_ball_with_its_poles_at_a_barrels_middle_is_undecided`
and `a_larger_ball_with_its_poles_beside_a_barrels_middle_is_undecided_at_1e_9`
(`crates/sweep/tests/a_rod_through_a_lofted_wall.rs`), each of which names the
refusal at the ε it has it at. At `y = -0.3` the same ball builds.

## Cause: inferred, not instrumented

The margin follows ε, so it is not rounding. An edge of the ball that
leaves the pole in the wall's tangent plane has a first-order side of
exactly zero. Were the wall's normal read at a chart point off by `δ` in
`z`, it would lean by `2δ`, and over the ball's diameter as the arm the
zero would read `0.6 · 2δ = 1.2δ`: the table, with `δ` a power of two just
under ε. So a point good to within ε is levered by the arm and read
against the same ε. Which reading supplies the point is not found: the
face's normal at a corner is read off a pcurve
(`crates/topo/src/sector_face.rs`, `spline_normal`), and a vertex inside
the face off a recorded foot (`contacts.chart_point`,
`crates/topo/src/boolean/reduce.rs`).

## Done when

The chart point is named, and either it is placed as finely as its reader
levers it or the reader charges its error, so that the pose passes on to
the second-order reading at every ε above.
