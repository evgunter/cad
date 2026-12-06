---
id: a-cut-cones-cap-arcs-are-enclosures-at-interval-so-it-refuses-where-f64-holds
kind: issue
title: At Interval a cut cone's two section arcs are held as enclosures, which one_conic's lifted arm never reads as one value, so the body refuses on its cut cap where the f64 body holds
status: open
opened: 2026-11-23
priority: P1
cost: M
refs: [two-arcs-of-one-ellipse-stated-a-quarter-turn-apart-are-not-one-conic, a-balls-seam-meridians-in-one-bracket-are-not-one-plane-so-its-pole-refuses-at-interval, 7605]
---


## Finding

From `embed/conic-symmetry` (2026-11-23), measured on a scratch tree:
`embed/cone-image` `a56c9702c` (PR 7605, on the landing branch) with
this unit's commit `e2a356833` picked onto it, never pushed.

On that tree seven frustum cuts through the wall alone (on and off the
grid, tilted toward a ruling and off it, either side kept), each as
built, turned about a generic axis, a hundred units out and mirrored,
read `Embedded` at `f64` in 28 of 28 asks through
`topo::clearance::embedded`. Built at `Interval` the same 28 refuse:
`Uncertified { Departure }` in 27 and a depth `Budget` in one. For the
two cuts tilted toward a ruling and kept above the plane, as built,
turned and moved out (6 asks), the `Interval` refusal is on the cut cap against a half-cone across a section arc
(`a: 5v1, b: 8v3, shared: Edge(11v1)`), the pair and exit the `f64` body
refuses at with the stored reading off. The others refuse first on
another pair: `2v1, 5v1, Edge(9v1)` (9, the cuts tilted off a ruling),
`5v1, 7v1, Edge(7v1)` (4, mirrored), `1v3, 3v1, Edge(13v1)` (8, the
side below); the kinds of those pairs were not read.

At `f64` the two arcs are one stated conic (`one_stated_conic`: one is
the other's exact restatement). A body held as enclosures stores no
statement (`Rim::stated` is `None`), and `one_conic`'s lifted arm reads
two lifted ellipses as one only where every component of their centres,
axes and semi-axes is a point: an ellipse held on its arc derives its
centre in interval arithmetic, so it is a bracket, and a bracket is not
one value even against itself.

**Not checked:** that the cap's corner is the cause of the `Interval`
refusal on the cut cap, rather than the cone image's own reading at
`Interval`: the payload matches the `f64` body's with the stored arm
off, and no probe told the two apart. The refusals on the other pairs are not this row's and were not
traced.

## What a fix needs

A reading of "one conic" for two enclosures that is exact per member:
the same question
`a-balls-seam-meridians-in-one-bracket-are-not-one-plane-so-its-pole-refuses-at-interval`
asks of two circles (identical brackets read as one value was measured
there and not taken).

## Pin

None on main: the cone's section image is PR 7605's. On main every
split cone refuses at both scalars
(`self_intersection_proves_injectivity::a_split_cone_refuses_on_a_pair_holding_its_wall`).

## 2026-12-01: a cone cut out through its base, at Interval below 1e-11 (`embed/stuck-typing`)

Evidence added, with the refusing exit traced. The suite's
`a_cone_cut_out_through_its_base_holds_in_every_placement`
(`THROUGH_BASE`, `THROUGH_BASE_ON_GRID`) holds at both scalars in four
placements at the default ε and at 1e-6. At ε = 1e-12 the `f64` legs
hold (206 to 420 splits) and the `Interval` twin holds in one leg (off
the grid, as built, 221 splits); in six legs it refuses
`Uncertified { Departure }` at an edge after a walk to the depth floor
(13,536 to 34,096 splits), and the on-grid mirror's rows are not
completed (the pcurve envelope limit the split cone's row already
reads).

On the base those `Interval` legs refused too, at the both-stuck return
after one split, on the wall against the BASE piece (`3v1`, `6v1`).
That return no longer fires there (the two parts are stuck at different
vertices). What refuses now is another pair: the wall against the CUT
CAP (`3v1`, `7v3`) across their shared section edge. Traced on the grid
as built (the reviewer's trace of PR 7974, reproduced by the lane):
of 22,400 asks with a stuck part, 22,290 (99.5%) are the wall typed
`Structural(Edge(4))`, stuck along the section edge, against the cap
PRESENTED, with no shared vertex near, in cells about 0.003 wide; the
walk ends at its depth floor after 22,470 splits. So it is this row's
edge (a section arc the wall does not read at `Interval` at this band)
met by the one-stuck-one-presented walk of
`a-face-with-no-chart-is-split-to-the-depth-floor-beside-a-local-partner`.
The row pins each leg by what it reads, and costs about 170 s at 1e-12.
