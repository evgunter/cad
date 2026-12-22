---
id: a-quadrants-side-test-decides-a-cusps-side-at-a-rounding
kind: issue
title: A vertex quadrant's side test decides a cusp's side at a rounding, so a tangent corner's typing is a rounding's
status: open
opened: 2026-12-22
priority: P3
cost: E
---


## Finding

`injective::vertex_side` (`crates/topo/src/injective.rs:15942`) reads the
side `B` of a line's and a curve's corner at `V` lies on as
`n·B / |n|` (`:15990`). Here `B` is built from mid-point directions:
`d1`, `d2` come out of `unit2` over `mid`/`vmid` values (`:15965`–`:15973`),
and `lean_dir` over `at(..)` of them (`:15981`). Where the line's own
direction `a` is exact, `side` is a point interval, so
`enclosure_sign_as(side, SELF_INTERSECTION_CORNER)` decides a sign
wherever `side` is not exactly zero.

At a cusp, the curve leaving `V` on the line's own heading, the true side
is zero. It is read as a rounding's sign instead. The probe
`probes/oblique-trihedron/sphere-cusp-side-probe.patch` (a meridian and
a small circle tangent to it at the vertex, on PR 9757's head) reads
`−2.9e-17` on the sphere's stored chart and `+2.0e-17` in the small
circle's pose at tilt `−0.2`, never undecided. So:

- `present_vertex_corner`'s `Some(Sign::Negative)` arm (`:16108`) types
  such a cusp `Structural` on one chart, while its
  `_ => Local(None)` arm, the one that names a tangent corner, is reached
  only where the side is exactly zero.
- `sphere_admits` (`:10528`) admits or refuses the same cusp by the
  same rounding, chart by chart. At tilt `+0.2` every chart refuses it
  and it is typed `Structural`; at `−0.2` the pose admits it, so
  `corner_read` credits it there and it is `Local`.

Soundness does not rest on the side: `B` is whatever it is, and the
quadrant is held by `leaves_line`, decided over enclosures, which reads
a cusp at no depth. What the rounding decides is only the typing,
`Structural` or `Local`, of a corner no quadrant reads. That costs depth
at worst, and it decides whether a tie's reading of a horn
(`present_vertex_corner`'s horn arm) is left open.

## Fix

Read the side at the band. For example, give `side` the width of its
inputs' rounding, or ask it against the tolerance the corner's tangency
is read at, so that a cusp is undecided and lands on the tangent arm
(`Local(None)`) or on `sphere_admits`'s refusal consistently, chart by
chart. Whether a cusp should be `Structural` or `Local` is the open part.
