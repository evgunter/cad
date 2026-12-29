---
id: a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner
kind: issue
title: A corner divided past a half turn refuses where the dividing ray, no edge of either solid, leaves within the band of along the partner's edge
status: parked
opened: 2026-12-24
priority: P0
cost: M
blocked_on: [a-corner-is-divided-by-a-direction-that-the-kernel-draws]
---


Found by the lane on `a-ball-cut-by-a-rod-combines-with-neither-again`,
2026-12-24.

## Since PR 10478

A corner is cut clear of the partner's edges, so at 1e-6 and 1e-9 the
cylinder answers the rod again, and its row holds it. What is left is at the
least ε. The cylinder refuses `PierceCurvature`, on a curvature whose bound
runs to infinity at a point, and is not followed. The ball still refuses the
side of the divider, and why its corner is not cut clear is not followed
either. The rest of this row is as it was found.

## What

A cylinder of radius 1 about `y` (from -2 to 2) less a rod of radius 0.4
along `z` at `(0.3, 0.1)` builds, 11.631373. **The same rod subtracted
again refuses**:
`Escalated { decision: Coincidence(SectorSide, Moot), .. }` on
`geom_brep::EntersRead::Enters`, its margin -1.5e-6 at ε 1e-6 and 2.9e-9
at 1e-9. At 1e-12 the cylinder is undecided at
`PierceCurvature`, on `BoundSideRead::SectorSideCurved`, with no upper
margin (`CurvedSectorSideUnsupported` until 341c34bfe2e, which reads a
charge at a lever that is a bound as undecided); that is not followed.

A ball of radius 1 at the origin, by the rod at `(0.3, 0)`, refuses the
same reading at 1e-12 (margin 1.4e-12; 6.0e-12 with the rod
from 0 to 2). It builds at 1e-6 and 1e-9, where the fit's error falls in the zero
band: at that pose the answer turns on the fit's error, not on the bodies.
The rows are in
`crates/sweep/tests/a_cut_body_answers_its_own_tool_again.rs`.

## Why

The refusing call is followed in a run: `sector_overlap`,
`bounds_overlap`, `within_curve_signs`, `curve_side`, `charged_side`. The
two sectors were printed at the refusal. `A`'s is a quarter turn of the
hole's wall between the seam and the hole's edge; `B`'s is a quarter turn of
the rod's wall between the seam and the star's divider
(`BoundSupport::Bisector`). The two walls are glued.

| Pose | `A`'s sector | `B`'s sector | The edge against the divider |
| --- | --- | --- | --- |
| cylinder, 1e-6 | `+z` to the edge, `(-7.4e-7, 1, -1.2e-6)` | divider `+y` to `+z` | -1.53e-6 |
| cylinder, 1e-9 | `-z` to the edge, `(1.3e-9, -1, -2.2e-9)` | divider `-y` to `-z` | 2.87e-9 |
| ball, 1e-12 | `+z` to the edge, `(8.7e-12, -1, 1.8e-12)` | `-z` to divider `-y` | 1.41e-12 |
| ball, rod from 0, 1e-12 | the edge, `(-1.2e-11, 1, 7.3e-12)`, to `-z` | `-z` to divider `+y` | 6.02e-12 |

The rod's wall is one half turn at a point of its seam, so the star divides
it by the ray square to the seam. The hole's edge leaves square to the seam
too, up to the error of the edge's fit, which is of the band's size. In
three of the poses the two quarters are the same one, and in the long rod's
ball they are neighbours that share the divider alone. No other bound
decides either: the seam is common to both, and the edge against the divider
is in band.

The divider is no edge of either solid. The rod's undivided half turn
overlaps the hole's quarter in every row, whichever side of the divider the
edge falls: a question whose answer turns on the divider is posed on the
wrong ray.

## Done when

Both poses answer `A ∖ B` again at 1e-6, 1e-9 and 1e-12, by a
dividing ray that is not near the partner's bounds (or lies on one of
them by construction), or by an overlap read on the undivided sectors.
Past this corner the pose may meet
`the-uncut-shell-witness-reads-no-curved-face-interior`, which stopped it
in a run whose sector readings were loosened by hand.

## Read 2026-12-26 (nothing run)

Where could a divider be chosen with the partner's bounds in hand? In
`pair_sectors` (`crates/topo/src/boolean/sectors.rs`): it walks both stars
first, holds both, and only then refines each (`Star::refine`) and builds the
sectors.

- `Star::walk` itself knows no partner, and `corner_shape` gives it `n × b̂`
  for a straight corner, so the ray square to the seam is fixed there.
- What `pair_sectors` hands to `refine` are the partner's faces (`datums_of`),
  not its bounds, so a redraw here needs the partner's bounds as well.
- `work/sectarms/a-divider-the-star-picks-itself-refuses-where-it-lies-a-few-eps-off-the-plane.md`
  is the same choice of ray against a plane; its fix as written (away from the
  datum's trace) does not see an edge.
