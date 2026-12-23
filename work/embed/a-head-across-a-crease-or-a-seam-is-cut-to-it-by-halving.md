---
id: a-head-across-a-crease-or-a-seam-is-cut-to-it-by-halving
kind: issue
title: A head that crosses a crease or a spline's seam finds it by halving, in about fifty pieces
status: open
opened: 2026-12-23
priority: P3
cost: E
---


A head is cut before anything is certified where one stratum is guessed to
give way to the next: the face's vertices, its trim, and where the edge runs
off the face (`course`, `crates/topo/src/clearance/part_distance.rs`). Three
places that part a path of the chart are not guessed, and a head across one
is halved down to it:

- a crease of the face, where the chart's partials jump
  (`path_rows::a_head_ends_where_a_spline_face_does_and_not_at_a_seam`, the
  roof: 51 pieces);
- a closed spline's seam (the tube of the same row: 52 pieces);
- a crease of the edge itself, a knot where its curve turns
  (`path_rows::a_head_ends_at_its_first_leave_whatever_is_guessed`, 21 to 23
  pieces).

It costs time and no verdict. None is met on the first bodies of the demo
tour, where no head reads twenty pieces.

**What would mend it.** Each place is known without a search: a crease is a
knot, of the face or of the edge, and a seam is the end of the domain. The
edge's own knots can go into the course as they are. The face's need the
parameter where the foot crosses the knot, by a bisection of the foot's
chart place in plain values.
