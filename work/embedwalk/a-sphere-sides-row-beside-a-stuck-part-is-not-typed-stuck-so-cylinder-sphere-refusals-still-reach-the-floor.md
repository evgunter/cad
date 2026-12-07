---
id: a-sphere-sides-row-beside-a-stuck-part-is-not-typed-stuck-so-cylinder-sphere-refusals-still-reach-the-floor
kind: issue
title: A sphere face's row beside a part stuck at a vertex is not typed stuck (its poses may read a smaller cell), so the Cylinder/Sphere departure refusals of the gate still spend minutes before they refuse
status: open
opened: 2026-12-07
priority: P0
cost: M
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
