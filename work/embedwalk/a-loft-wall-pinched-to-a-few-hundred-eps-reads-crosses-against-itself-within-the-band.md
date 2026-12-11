---
id: a-loft-wall-pinched-to-a-few-hundred-eps-reads-crosses-against-itself-within-the-band
kind: issue
title: A loft wall pinched to a few hundred ε at a circle elbow reads Crosses against itself at under the band, and its self pairs spend the pair budget: two chart points one short ruling apart, and monotone fails across the pinch
status: open
opened: 2026-12-10
priority: P1
---


## Finding

From EMBEDWALK's second residue trace of
`budget-refusals-on-valid-bodies-at-the-merged-gate` (2026-12-11),
harness `embedwalk/umbrella-trace-2-probe` (MEASUREMENT ONLY; what it
logs is on that row's `## Traced (2026-12-11, …)`). Hosted `probe.yml`
run 48704418242 (`sweep`, slow set, default ε; the test ran whole in
288 s). Run 48707744177 traced more and timed out at 360 s.

**The body.** `sweep`
`pinned_corners_at_the_loft_door::a_tilted_circle_elbow_just_clear_of_its_tangent_builds`:
`loft_body` between the unit circle and the same circle turned by
`0.1`, `0.4` or `1.2` rad about an axis through `(1 + d, 0, 0)`, tilted
`0` to `1` rad out of the plane, with `d` of 300, 1000 and 3000 ε. The
test's doc says the rims are at least 16 ε apart and the caps are apart.
Each lofted wall is ruled, and near `(1, 0, 0)` its rulings are about
`d · angle` long: the wall pinches there.

**What the gate's ask reads on it** (36 asks, all on the wall Nurbs
`6v1` against itself):
- 26 asks read `Crosses` at a distance of `5.9e-10` to `9.9e-10`, under
  the band. The walk's distance arm finds a pair of cells that do not
  meet in the chart and whose upper bound is under the band
  (`violated: 1`). The gate refuses these `BoundaryMeetsItself`, and it
  meets them first in the test.
- 10 asks refuse `Budget(Pairs)`, for example 65,518 splits, 29,279
  discharged, 7,379 certified. In run 48707744177's trace the self pair's
  splits are 46,028 on the distance arm with a lower bound at or below
  zero (cells apart in the chart, `shares-nothing`), and 41,026 at the
  monotone arm, which fails.

**The cells.** At the budget, two cells of `6v1` with one `u`
(`[0.5078, 0.5156]`) and `v` `[0.6563, 0.6719]` against
`[0.6875, 0.7031]` are both `Inside`. Their carrier samples meet within
`3.0e-7` at the same `u`, `1.6e-2` apart in `v`, with parallel normals.
That makes the wall's speed along `v` about `2e-5` there. A cell that
meets itself at `u ≈ 0.5`, `v ≈ 0.13` fails `monotone`: the least
eigenvalue it reads is `9.3e-9`, and sampled it is the same.

## Reading

Two chart points one short ruling apart are near in space because the
ruling is short, not because the wall comes back to itself. The
distance arm reads two such cells, apart in the chart, as a crossing
once their upper bound is under the band. The monotone arm, which would
read the wall's own chart as injective there, fails where the ruling's
length is under the band's reach. The rows on a collapsed side
(`a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate`)
are the limit of this shape, with the ruling's length zero.

## Not determined

- Whether the wall is clear of itself by more than the band anywhere
  off the rulings, that is whether some `Crosses` here is a true
  in-band self-contact. The loft door builds the body, and the test's
  doc states its rims and caps apart. The wall's own pinch is not
  measured.
- Which `(tilt, angle, d)` each refusal belongs to (the log does not
  carry them).
