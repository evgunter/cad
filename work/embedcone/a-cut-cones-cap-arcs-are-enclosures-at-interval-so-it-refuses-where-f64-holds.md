---
id: a-cut-cones-cap-arcs-are-enclosures-at-interval-so-it-refuses-where-f64-holds
kind: issue
title: At Interval a cut cone's two section arcs are held as enclosures, which one_conic's lifted arm never reads as one value, so the body refuses on its cut cap where the f64 body holds
status: closed
opened: 2026-11-23
priority: P1
cost: M
refs: [a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading]
closed: 2026-12-09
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

## Re-measured on main (2026-12-09, embedcone/cut-remeasure)

**Narrowed: no cut through the wall alone reaches `one_conic`'s lifted
arm on main, so the seven cuts' question closes; the mechanism lives on
at a cap cut's two-arc vertex**, where the `f64` body holds by the cap's
one stated conic and the `Interval` twin refuses.

Measured on `embedcone/cut-remeasure-measure` (main `c090d42943` (and `40a4c3e886` before it, the same verdicts) with
the census door harness and read-only prints: `TMPLIFT` at the lifted
ellipse arm of `injective::one_conic_read`, `TMPBOTH` at
`injective::reading_in`'s both-shared arm; release build, ε default).

**The wall cuts.** The seven cuts' exact list is on no branch, so the
grid they were drawn from is asked whole: eight cuts, the frustum on the
grid `(1.0, 0.5, 1.0)` cut at `(0.5, 0.25, ψ)` and off it
`(0.7, 0.31, 0.9)` at `(0.43, 0.3, ψ)`, ψ = 0 (toward a ruling) and 0.7
(off it), either side kept; each as built, turned, a hundred out and
mirrored, at both scalars (`tmp_row2_wall_cuts`).

| | asks | `Embedded` | section ellipses per body | lifted-arm calls | both-shared corners |
|---|---|---|---|---|---|
| `f64` | 32 | 32 | 1 (all 32) | 0 | 0 |
| `Interval` | 32 | 32 | 1 | 0 | 0 |

Splits are the same at both scalars in every ask: 100 to 155 as built
and out, 270 to 341 turned, 328 to 501 mirrored. A full revolve's wall
is one band, so the section is one closed ellipse on one edge: no two
arcs meet, no corner of two shared arcs is formed, and `one_conic` is
never asked of two ellipses. The census door read 399 intermediate
bodies of the run, all `Embedded`.

**Where the lifted arm is still reached: a cap cut.** A cut that runs
out through the top cap leaves the wall's section in two arcs, cut by
the wrap edge, and the wall and the cut cap share both and the vertex
between them (the P1
`a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`).
At `Interval` the two arcs carry no statement (`Rim::stated` is `None`),
the lifted arm reads their frames as brackets, `one_conic` is false, the
cap's corner is not `Reading::Conic`, and `unsigned_against` holds the
cap stuck against the unread wall: `Uncertified { Departure }` at the
vertex, depth 0. At `f64` the same cone body holds where the two arcs
are one stated conic, by the cap's `Reading::Conic`. A cylinder's wall
has read the corner since PR 8747 (`cylinder_run`), so the cap's
brackets no longer refuse it:

| body (`tmp_row3_cap_cuts`) | `f64`, 4 poses | `Interval`, 4 poses |
|---|---|---|
| cone, cap cut toward a ruling `((0.7,0.31,0.9),(0.86,0.3,0.0),below)`: arcs a half turn apart | `Embedded`, 144 / 325 / 144 / 385 splits | refused at the vertex `4v3`, depth 0, 2 splits, every pose |
| cylinder `(0.7,0.7,1.9)`, cap cut `(1.75,0.3,0.7)` below | `Embedded`, 38 / 58 / 38 / 55 | `Embedded` since PR 8747, 63 / 94 / 63 / 101 (refused at `4v3` on `40a4c3e886`) |
| cylinder, cap cut toward a ruling `(1.75,0.3,0.0)` below | `Embedded`, 75 / 81 / 75 / 89 | `Embedded` since PR 8747, 89 / 116 / 89 / 127 (refused on `40a4c3e886`) |

So the `Interval` refusal this row describes is now met only where two
arcs are shared, at the vertex between them, and only on a cone. There
it takes two unread sides: the cap's corner (the lifted arm's brackets,
this row's) and the wall's corner (its arcs are `focalsection` rows,
which `reads_curve` reads as no curve, the P1's). Reading the cap's
corner as one conic at `Interval` would release the half-turn cut, as
`f64` shows. Reading the wall's corner would likely release it too. That
is not measured on a cone; on a cylinder whose wall is read, the pair
holds at `Interval` with the cap's corner still unread.

**The base cut (the 2026-12-01 section).** At the default ε `THROUGH_BASE`
reads `Embedded` at both scalars in all four poses, 188 / 374 / 188 / 386
splits, the same at both. Not re-run at 1e-12.

**Disposition, as measured.** What is left of this row is one exit: the
lifted arm's brackets at a cone cap cut's two-arc vertex at `Interval`.
Its one body, the half-turn cap cut, is also the P1's, and the wall's
reading alone would likely release it. The row adds no body of its own.

## Closed (2026-12-09, EMBEDCONE orchestrator)

Subsumed. Every wall cut is `Embedded` at both scalars, and `one_conic`'s
lifted arm is reached only at a cone cap cut's two-arc vertex, where the
refusal at `Interval` is the cone wall's unread side. That is
`a-pair-sharing-two-arcs-of-one-conic-and-the-vertex-between-them-has-no-corner-reading`,
whose fix does not rest on `one_conic` (its re-measure says why).
