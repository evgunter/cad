---
id: a-sphere-sides-row-beside-a-stuck-part-is-not-typed-stuck-so-cylinder-sphere-refusals-still-reach-the-floor
kind: issue
title: A sphere face's row beside a part stuck at a vertex is not typed stuck (its poses may read a smaller cell), so the Cylinder/Sphere departure refusals of the gate still spend minutes before they refuse
status: closed
opened: 2026-12-07
closed: 2026-12-07
priority: P0
cost: M
pr: 8749
---


## Finding

Split out of `a-refusing-departure-ask-spends-minutes-before-it-refuses`
by PR 8703. That PR types a partner's row, read alone beside a part
stuck at the row's vertex, as stuck there (`unsigned_by_row`,
`crates/topo/src/injective.rs`), and so ends the drum union's ask at
depth 6 instead of 40. It leaves out a sphere face on purpose. `present`
reads a sphere face beside a row in one of its circles' poses
(`present_posed`) wherever a pose presents it, and a pose reads the
circle as a parallel, which a carrier signs. So a smaller cell at the
same vertex may be signed, and the row is no locus of every smaller
cell.

The finding's dearest rows are Cylinder/Sphere and Sphere/Cylinder, all
at the Boolean `gate` (measured by lane C, 2026-12-06):

| s | splits | faces' kinds | test |
|---:|---:|---|---|
| 639 | 1,969 | Cylinder/Sphere | `sweep::all` `cylinder_sphere_frame` rows |
| 373 | 2,506 | Sphere/Cylinder | `a_ringed_wall_divided_by_a_carried_chord` |
| 353 | 703 | Cylinder/Sphere | `a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op` |

PR 8703 did not trace them. A probe acting on its rule over the
tube-through-a-ball ops (run 47796558368, the asks `clearance::embedded`
of each op's solids on main) was still in its test step after 2 h 15 min
and was cancelled. Which side is stuck there, and which zero the other
side is read by, is not known.

## What is needed

- First, trace one of these asks cell by cell, as PR 8703 traced the
  drum (its instrument is on `embedwalk/departure-probe`, `CAD_DEP_TRACE`
  via `topo::DEP_TRACE`).
- If the refusing lineage is a sphere face's row beside a stuck part,
  a ground needs to show that no pose presents a smaller cell holding
  the vertex. One candidate: `poses_of` finds no circle in reach of any
  cell holding the vertex. Then the stored chart's reading stands at
  every depth, and the row is the locus again.
- Otherwise the lineage is another shape, which the sibling row
  `a-partner-zero-no-carrier-signs-beside-a-stuck-part-is-not-typed-stuck`
  or `a-failed-local-certificate-answers-split-with-no-ground` may hold.

## Measured (EMBEDWALK, 2026-12-07)

Traced on main with the departure probe (`embedwalk/sphere-probe`,
`clearance::embedded` of each op's solids at the gate's budget). Both
rows measured refuse for another cause. A sphere's row beside a stuck
part does not occur in either.

- **The tube through the ball**: every op, to depth 14 (run
  47904538468), and `A ∖ B` to the floor (run 47914614481: 12,889
  splits and 1,932 s for each solid). No part is `Structural` at any
  depth. Along the shared edge, both faces are presented by their rows
  (`Form::Row`, the edge no circle). A plane through the cell signs
  them apart at a rate of about 0.6 each. `parts` levers that rate at
  the pair's extent, and the extent is `0` to `1.1e-16`: the ball's cap
  is bounded by that one closed edge, so its run from it is a rounding.
  That is `work/embed/a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run.md`,
  and the measurement is added there. The ∩ asks and `A ∖ B` read it.
  ∪ and `B ∖ A` read extents of 1.8 and 2.9 and had not refused by
  depth 14.
- **The ringed wall**: four ops to depth 14 (run 47929651305). The
  ∩ and `B ∖ A` asks refuse after 381 to 442 splits on Sphere/Cylinder
  pairs whose extent is `0` or `2.8e-17`, the same cause. The few
  `Structural` parts are a sphere beside a `Local` cylinder, or both
  stuck, and never a row.
- **`cylinder_sphere_frame`**: not traced.
- **Where a sphere case would fire**: a census build typed a sphere's
  row along an edge no pose reads (a non-circle). It panics wherever
  that makes a pair stuck together that was not stuck before, and it fired on no ask over `sweep` and `topo`, fast
  and slow (9,546 tests, run 47929801481).

## Closed (2026-12-07, PR 8749)

The sphere-row shape is not what costs the measured asks, so nothing
is typed here. A narrower sphere guard was built and tested, then
withdrawn: it fired on no ask (PR 8749's body has the account). The
minutes are the near-zero extent of a face bounded by one closed
spline edge. Two rows carry them:
`work/embed/a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run.md`
(the extent) and
`work/embedwalk/a-pair-whose-extent-no-rate-can-lever-past-the-threshold-is-halved-to-the-depth-floor.md`
(the walk).
