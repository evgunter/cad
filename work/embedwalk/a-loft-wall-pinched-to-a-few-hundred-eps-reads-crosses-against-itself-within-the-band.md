---
id: a-loft-wall-pinched-to-a-few-hundred-eps-reads-crosses-against-itself-within-the-band
kind: issue
title: A loft wall pinched to a few hundred ε at a circle elbow reads Crosses against itself at under the band, and its self pairs spend the pair budget: two chart points one short ruling apart, and monotone fails across the pinch
status: closed
opened: 2026-12-10
priority: P1
closed: 2026-12-15
branch: embedwalk/loft-cut
cost: H
pr: 9448
---


## Finding

From EMBEDWALK's second residue trace of
`budget-refusals-on-valid-bodies-at-the-merged-gate` (2026-12-11),
harness `embedwalk/umbrella-trace-2-probe` (MEASUREMENT ONLY; what it
logs is on that row's `## Traced (2026-12-11, …)`). Hosted `probe.yml`
run 48704418242 (`sweep`, slow set, default ε; the test ran whole in
288 s). Run 48707744177 traced more and timed out at 360 s.

**The body.** `sweep`
`pinned_corners_at_the_loft_door::a_tilted_circle_elbow_just_clear_of_its_tangent_builds_unless_its_wall_turns`:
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

## Traced (2026-12-11, validity, cause and PR 8948, `embedwalk/three-p1-probe-*`, MEASUREMENT ONLY)

**Harness.** As on
`two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget`'s
section of this date. `sweep`'s probe file `three_p1_probe` builds the
test's 36 lofts, logs each one's `(tilt, angle, d)`, and asks each
`clearance::embedded` at the gate's budgets. Hosted `probe.yml`, `sweep`,
slow set, default ε: main 48828295598, main + PR 8948 48828514529, the
monotone arm read as a sign 48828301448, that and one face's chart-apart
cells read by `monotone` over their hull 48828308184.

**Which ask is which** (main): 26 `Crosses` on Nurbs `6v1` against
itself, at `5.9e-10` to `9.9e-10`, and 10 `Budget(Pairs)` on the same
self pair. The 10 are `d = 3000 ε` at tilt 0 (angle 0.1, 0.4, 1.2),
tilt 0.3 (0.4, 1.2), tilt 0.6 and tilt 1 (1.2), and `d = 1000 ε` at
tilt 0 (0.4, 1.2) and tilt 0.3 (1.2). So the budget refusals are on the
widest pinches, not the narrowest.

**The pinch, in closed form.** The wall is ruled between the unit
circle and its image under the turn. Its shortest ruling is at
`(1, 0, 0)`, `2d·sin(angle/2)`, and the two rims' least distance is that
ruling's component off the rims' tangent (computed from the turn, not
read from the body):

| `d` | shortest ruling | rims' least distance |
|---|---|---|
| 300 ε | 3.0 to 33.9 bands | 1.6 (tilt 1, angle 0.1) to 33.9 bands |
| 1000 ε | 10.0 to 112.9 bands | 5.4 to 112.9 bands |
| 3000 ε | 30.0 to 338.8 bands | 16.2 to 338.8 bands |

The rulings 0.05 rad off the pinch are already `1.2e-4` to `4.8e-2` m
long. Two different rulings are `Δφ` apart along the circle.

**Every `Crosses` is two points of one ruling.** Each verdict's stations
are at `u = 0.5` (the pinch) and differ in `v` alone: `(0.5, 1/32)`
against `(0.5, 1/16)` at `d = 300 ε`, angle 0.1, `9.37e-10` apart, which
is `Δv` × the shortest ruling `3.0e-8` exactly. `d = 1000 ε`, angle
0.1: `Δv = 1/128` × `1.0e-7` = `7.81e-10`. The widest-pinch `Crosses`
(`d = 3000 ε`) are at `v ≈ 0.51`, `Δv ≈ 2⁻⁸` to `2⁻¹⁰`, the same reading.
The two points are joined in the face by the ruling's segment between
them, which is shorter than ε.

**The body is valid.** The face's two rims, the only pieces of its
boundary that do not meet, are at least 1.6 bands apart (16 ε, the
test's stated bound, read here at tilt 1, angle 0.1, `d = 300 ε`). The
wall is injective at tilt 0: a turn about an axis in the circle's
plane keeps each point in its plane `y = sin φ`, and the two rulings in
one such plane are chords at different distances from the axis. For the
tilted axes this was not shown off the pinch, but no `Crosses` station
is off it. Every
`Crosses` here is a pair of points the face joins within ε, so none of
them is a meeting. These are wrong answers on a valid body, not in-band
contact. No re-banding to by-design.

**Cause.**
- **`Crosses`.** The exhibit arm (`clearance.rs`, the offer at a fresh
  root or at the floor) confirms a self pair from two stations of
  chart-disjoint cells whose separation is under the band. It never asks
  whether the face itself joins the two stations within the band. For
  one face read against itself, chart-disjoint is not apart in the face.
- **`Budget(Pairs)`.** Neither monotone reading certifies the pinch cells.
  Reading `monotone`'s least eigenvalue as a sign, not at the band, moved
  no verdict (48828301448: the same 26 and 10; certified up to 11,625
  from 7,379 on a budget ask). Adding `monotone` over the chart hull of
  two chart-apart cells of the face moved none either (48828308184:
  certified up to 22,207, every verdict and every `Crosses` station
  unchanged). So the band on `SELF_INTERSECTION_MONOTONE` is not what
  stops it. The arm's frame is the centre's polar factor. Over a
  rectangle that crosses the pinch, the `u` column turns by more than the
  `v` column's length (a ruling of `3e-8` to `3e-6` m) can carry, so the
  symmetric part's least eigenvalue is not positive. That is a reading,
  not a log.

**Proposed fix.**
- EMBEDWALK, `clearance.rs`'s exhibit arm (`offer` / `confirms` for a
  self pair): before confirming a crossing between two stations of one
  face, bound the length of the image of the chart segment between them
  where that segment lies in the face (an enclosure of `∫|S′|` along
  it). Where it is within the band, the stations are one point at the
  band, and the pair is not a crossing. This is the arm's own definition,
  "two points of the boundary that are not one point of it". It turns the
  26 wrong `Crosses` into the walk's other answers. On its own it makes
  them refusals, not `Embedded`.
- A certificate for a short-ruled wall's own chart is a design question
  (EMBED for `injective::monotone`'s frame, EMBEDWALK for the cut). The
  two candidates read here: `monotone` over rectangles cut narrow in `u`
  at the pinch, which the metric rule does not choose since `u` is the
  long side only away from the pinch; or a ruled-surface reading, two
  points of one ruling being apart by their `Δv` × the ruling's length,
  decided by a sign.

**PR 8948 moves none of the 36** (48828514529: the same verdicts, the
same stations, the same receipts). A Nurbs wall has no level about a
locus.

**Not verified.** No fix was built. The closed-form table assumes the
loft's rulings pair the two sections at equal parameters (the sections
are one profile placed twice). The monotone arm's failing eigenvalue
across the pinch was not logged on these heads. The residue trace
measured `9.3e-9` at one cell.

## Fixed in part (2026-12-11, `embedwalk/loft-crosses`): no `Crosses`; the 36 asks refuse `Budget(Pairs)`

**The change** (`clearance.rs`, the verdict door's verifier in
`embedded`, and `Enclosure::joins`). The verifier takes the station
pairs in order of their separation's upper end, as before, and passes
over a pair the face itself joins within the band: one face read
against its own whole patch (`Region::Whole`, so every chart rectangle
between two of its points lies in the face), whose chart path from one
station to the other, read as 1, 4, 16 or 64 legs, has every
restricted control point of every leg's rectangle (`rect_net`) decided
within the band of the path's middle point at `SELF_INTERSECTION_GAP`.
The first pair it does not pass over is confirmed or declined as
before. A declined offer is what it was: the exhibit arm splits on, and
the definite-reading arm keeps `WitnessUnverified`. So the guard never
yields `Embedded`. Within the one cell pair offered, the verifier keeps
any pair whose path leaves the band, or that it cannot read. That is a
claim about the verifier on that offer, not about the walk: where every
confirming pair of an offered cell pair is joined, the offer declines,
and whether the walk then reaches a cell pair holding a true crossing
within its budget is the walk's own matter (the regression below).

**A ball, not a path length.** "Proposed fix" above bounds the image's
length, an enclosure of `∫|S′|` along the segment. The criterion built
departs from it: it asks that the image lie in the ball of radius
`band.zero()` about the path's middle point. That containment is what
"one point at the band" says, a length bound is only a sufficient
condition for it, and the hulls of `rect_net`'s restricted control
points decide it with no enclosure of the derivative.

**Cost.** One `joins` call reads at most 85 leg rectangles (1 + 4 + 16
+ 64), each afresh (`NurbsSurface::without_rect_memo`), so the walk's
per-question memo does not grow by them. An offer calls `joins` once
per confirming station pair; on the pinch every pair confirms and
joins. Measured on the elbow row's three asks (probe counters,
48903741742): 833 to 12,408 `joins` calls an ask, at most 23 in one
offer, and one leg read a call bar 56, against about 65,500 splits.

**What moved** (hosted `probe.yml`, `sweep`, harness
`embedwalk/loft-crosses-probe36b`, 48862784070): all 36 asks refuse
`Budget(Pairs)` on Nurbs `6v1` against itself. None reads `Crosses`.
Each takes about 7 s to reach the budget. The 26 that read `Crosses`
on main (this row's 48828295598) are refusals now, as expected.

**A single rectangle was not enough.** The first cut read the one chart
rectangle the two stations span, about the first station
(48856516099). That withdrew the in-plane asks. The tilted ones still
read `Crosses` (17 of 36), at stations a few `1e-10` apart in `u` and a
few `1e-3` in `v`. There the ruling is oblique to the `u` iso, so the
rectangle's corner stands past the band while the path does not.

**Still open.** All 36 now spend the pair budget at the pinch: the
`Budget(Pairs)` half of this row, a design question (`## Traced`,
"Proposed fix", second bullet), is unchanged and is now the whole
residue.

**A regression it brings.** A true crossing of one face whose nearest
exhibit is a joined artifact now costs more, and can refuse: on a thin
fold (`thin_fold`, a loop a few bands high) asked against itself the
guard withdraws the artifact pair that main confirmed, and the genuine
pair sits in a cell pair the walk reaches late or not at all (PR 8991's
review: at ε `1e-12` it refuses `Uncertified { arm: Monotone }` after
about 64,760 splits where main read `Crosses`; at the default ε it
still reads `Crosses`, after 60,269 splits, about 21 s an ask). Filed
as `work/embedwalk/a-one-face-crossing-beside-a-joined-pair-refuses-or-costs-the-walk.md`.

## Closed (2026-12-15, `embedwalk/loft-cut`): the touching split cuts across the rulings

**The decision.** The `Budget(Pairs)` residue went through a
three-designer weighing (record on branch
`analysis/design-fork/a-short-ruled-walls-own-chart`, `record.md`). The
cause, agreed by all three: `split_axis`'s collapse reading under
`Axes::Metric` (`clearance.rs`). Where the nine stations' axis speeds
differed by more than 8×, it took the relative rule, which at the pinch
halves `v` along the short rulings. Two halves of a ruling are apart in
the chart and within the band in space; distance cannot clear them and
the monotone arm is not asked of cells that do not touch, so the walk
spent the pair budget on them. The converged rule, taken as an
implementation decision (an axis choice decides no verdict): the turn
rule first; the relative rule only where the cell meets the chart's
singular set (`geom_brep::chart_singularity::singular_points`: a pole,
an apex, a spline net's collapsed side), keyed per cell
(`Window::singular`, `meets_singular_set`); else metres at the centre.
The 8× ratio is gone. The row's "Proposed fix" second bullet (a frame
for `monotone`, or a ruled reading) is superseded: the existing monotone
arm certifies the narrow strips across the rulings.

**What moved.** `sweep`'s
`pinned_corners_at_the_loft_door::a_circle_elbows_pinched_wall_is_embedded`
asks all 21 elbows that build (the 15 others refuse `MixedDihedral` at
the door, as before):
- default ε: all 21 `Embedded`, 13 s for the row (`probe.yml`
  49711385545); on main all 21 refuse `Budget(Pairs)` on `6v1`/`6v1`,
  158 s (49711402536);
- `1e-6`: all `Embedded` (49711393907; main red, 49713631268);
- `1e-9`: all `Embedded` (49717668759);
- `1e-12`: the 9 untilted `Embedded`; the 12 tilted refuse
  `Uncertified { 1v1, 6v1, Edge(12v1), Departure }`, a cap against the
  wall, in 30 s (49711113414). On main they spend `Budget(Pairs)` on the
  self pair, 426 s (49713640766), and behind it the same cap/wall
  refusal (designer B, 49694064750). Filed as
  `a-tilted-circle-elbows-cap-against-its-wall-refuses-departure-at-1e-12`;
  the row admits exactly that refusal on a tilted pose below `1e-10`
  (green at `1e-12`, 49718838217).

**Not done here.** A certificate that names the axis it fails on
(`a-monotone-failure-names-no-axis-to-halve`), and an arm for one face's
chart-apart in-band pair (`one-faces-chart-apart-in-band-pair-that-does-not-cross-has-no-arm`),
each filed, neither needed by this row.
