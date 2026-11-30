---
id: no-walk-asks-the-face-extent-gate
kind: issue
title: the one-cell lanes' walks ask no quadrature face's extent gate since a resolution is read over the whole surface
status: open
opened: 2026-11-29
priority: P3
cost: M
---



## What

`geom_brep::props::quad::face_extent` (`props_quad_face_extent`: the
area enclosure must be definitely positive, metered as `area/perimeter`)
is asked only of a round a lane's caller ACCEPTS (`quad::Run::ask`, its
`gate`). Since `the-measurement-spends-a-question-budget-widest-first`,
`topo::props`' walks read every face through single-round windows or
per-cell reads and accept none, so no walk asks it: not a sign walk (it
never did), and now not a resolution either. Before, `resolution_runs`
ran each face over its schedule with an accepting `resolution`, so every
measured quadrature face asked it at its met round.

What stands instead: the whole-surface meter
(`topo::props::whole_width_len`) refuses a summed area that is not
positive, and an exhausted resolution refuses the first face whose own
width does not meter (`resolution_stop`, `FaceRun::width_len`, which
reaches `DegenerateFace` on a non-positive lever). A face with no
certified extent inside a body whose other faces carry the area is
therefore no longer refused by a measurement that meets its resolution.

The rectangle lane's cell door (`quad::nurbs_patch_face_cells`) asks it
of the reading that carries the face's area, its first, in both its
cell and its exact per-span arm; no round changes that area. What
remains open is the one-cell lanes (rotational, trimmed, the Taylor
and spiric lanes), which a walk reads through single-round windows and
whose `Run::ask` gate fires only on an accepted round.

Measured: before the cell door asked it, `sweep`'s
`mass_props_are_thread_count_invariant::the_roster_records_the_props_lanes_own_verdicts`
found no `props_quad_*` verdict in the loft prism's walk (its walls take
the exact per-span arm, whose one pass the walk never accepts).

Owed: decide whether a measurement should ask each quadrature face's
extent where it stops (at its kept round, through the lane), or whether
tier 3 owns the question and the gate should leave the measurement path.

Signed: (QUAD lane, `quad/widest-first`)
