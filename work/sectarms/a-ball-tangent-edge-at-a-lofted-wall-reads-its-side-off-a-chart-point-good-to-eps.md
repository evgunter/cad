---
id: a-ball-tangent-edge-at-a-lofted-wall-reads-its-side-off-a-chart-point-good-to-eps
kind: issue
title: An edge tangent to a lofted wall reads its side of the wall off a chart point good to eps only, so a ball of radius 0.3 with its pole on the wall escalates at a sector side
status: closed
opened: 2026-12-24
closed: 2026-12-28
pr: 10689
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

**Read again on 2026-12-26** (PR 10689), `∩`, host first, the ball poled
along `y` at the bulge `b` of the barrel, six heights `y` from -0.3 to 0.5,
at 1e-6, 1e-9 and 1.37e-12:

- `b = 1.25`, radius 0.1 to 0.25: builds at every height and ε.
- `b = 1.25`, radius 0.3 to 0.45: the reading is 1.1 to 1.8 ε at some
  heights and passes at others, and which moves with ε and with main. At
  `y = 0`, radius 0.3, it refuses at 1e-6 and 1e-9 and builds at 1.37e-12,
  where it refused two days before. No height is far from the band's edge.
- `b = 2`, radius 0.3, `y = 0`: refuses at all three, at 3.4, 3.4 and 3.2 ε.
  Of the other poses of radius 0.1 to 0.4 there, all but a few refuse, at 1.1
  to 5.3 ε.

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

## Closed: the point is placed finer than its reader levers it

**Read again on 2026-12-28**, on main `26c7ca4352b` with PR 10689, `∩`, host
first, the same six heights, at 1e-6, 1e-9 and 1.37e-12: `b = 1.25` at radius
0.3 and 0.4, and `b = 2` at radius 0.1, 0.2, 0.3 and 0.4. All 108 build.

**Why, inferred and not shown by a mutant:** main's PR 11605 has a march's
settle end only where the correction it would take next is within 1% of ε,
and not at a residual within ε. A point so placed is levered to a few
hundredths of ε, which reads as the zero it is. The first merge that builds
`b = 2` at 1.37e-12 is the first here that has that PR.

The row is `a_ball_with_its_poles_on_a_barrels_wall_builds`
(`crates/sweep/tests/a_rod_through_a_lofted_wall.rs`), which holds `b = 2`,
radius 0.3, `y = 0` beside `b = 1.25`.
