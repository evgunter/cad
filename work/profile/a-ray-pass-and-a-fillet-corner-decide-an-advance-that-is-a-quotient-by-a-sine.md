---
id: a-ray-pass-and-a-fillet-corner-decide-an-advance-that-is-a-quotient-by-a-sine
kind: issue
title: profile decides a ray's advance to a segment and a fillet corner's advance along its rays from quotients by a decided sine, which the ends' rounding moves past the band at a small angle
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the sweep of CHARTTAIL's
`a-chart-region-crossing-is-placed-by-a-quotient-by-the-segments-sine`.
Read, nothing run.

Two sites in `crates/profile` decide a place along a line that is a
quotient by a sine decided past the band just before, so the ends' own
rounding (`u·C`, `C` the distance out) moves it by about `u·C / sin φ`,
uncharged:

- **The ray pass**, `crates/profile/src/seg.rs`, the line arm of the ray's
  crossing count (beside `Gate::RayAdvance`): the segment's ends are
  decided on opposite sides of the ray's line, then
  `Line2::meet_transversal` places the crossing at the ray's advance `s`,
  and `Gate::RayAdvance` decides `s`. At a small angle between the ray and
  the segment a crossing near the ray's origin can be read ahead or behind
  wrongly.
- **The fillet corner**, `crates/profile/src/path.rs`, where a corner
  between an incoming ray and an arrival is placed (`Line2::meet` under
  `Gate::PathCornerTurn`, levered by the anchors' separation), and
  `Gate::PathCornerAdvance` then decides `t_ray` and `−s_arr`. A small
  turn far from the origin moves both past the band.

**What would close it**, as `seg.rs`'s `line_line` already does for two
segments and the census's `crossing_run` for two edges: decide the side,
not the place. For the ray pass, whether the crossing is ahead of the
origin is which side of the segment's line the origin stands on, read
against the band. For the corner, whether it is ahead of the ray's origin
and behind the arrival's anchor is which side of the other line each of
those points stands on.

Neither site was measured: how small a turn a profile meets in practice,
and so whether this is reachable from a drawn sketch, is the first thing
to find.
