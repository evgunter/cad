---
id: an-oblique-circle-touching-a-cylinder-is-read-as-no-touch
kind: issue
title: The edge-face confirm does not read the touch of an oblique circle on a cylinder, so its record makes no tie
status: open
opened: 2026-12-28
priority: P2
---

## Finding

A circle whose plane leans across a cylinder's axis can touch the cylinder at
one point. `geom_brep::curve_face`'s pose has no closed form for the pair and
answers `Pose::Isolated`, so the solver is asked for their meetings. Two things
then happen in `census::point::edge_touch`, and neither reads a touch:

- **The solver leaves the double meeting in band**
  (`ConicQuadricRead::SubSide`), and the confirm escalates. So it goes at each ε
  for the two arcs of
  `census::edge_touch_rows::an_oblique_arc_on_a_wall_makes_no_tie`, one that
  stays clear of the wall all along and one that goes through it further round.
- **The solver answers, and `Isolated` is taken for apart**, so that the record is
  stale. That is by reading the code, and a review of PR 12067 reports a disc
  that never goes through the wall refused so.

No tie is made in either case. `Isolated` says nothing of whether the two meet,
so "apart" is more than was read, though it only refuses.

**What stays untested until this is read.** The two facts of a touch certify the
bend at the point and one clear point each way, and nothing of the rest of the
arc (`edge_in_corner::touch_sides`). An arc that comes back through the face
inside its arm has both facts: a review found 11 such arcs on a wall. What
refuses it is the confirm, which must read one touch and no crossing. On a plane
no circle comes back, and on a cylinder the confirm settles no oblique one that
was tried, so no row shows it yet.

## Next

Read the touch from the solver's meetings of the pair, decided to be one and a
tangency. The row above then splits: the clear arc is a tie, and the one that
goes through is none.
