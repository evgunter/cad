# The edge stratum, on any carrier

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). Row to file: see Tracker below.

**Branch:** `embed/rest-head-edge-any-carrier`, cut from `embed/rest-head-strata` at PR 9718's reported head. PR 9718 itself stays as reported: nothing of this goes on it.

## The defect

`farthest_from_edge` (`crates/topo/src/clearance/part_distance.rs`) reads a line and a circle, and `None` on any other carrier. With the rest ask wired (`embed/rest-ask-wired`), `topo::all` `a_sliver_whose_wall_closes_a_lens_at_one_vertex::at_f64::…_reads_it_in_every_pose` refuses a pair main reads `Embedded`. The rim circle `2v3` leaves the section plane `5v1` tangentially at a shared vertex. Its feet fall outside the section's ellipse, so the surface stratum cannot take them, and the head stops at the vertex's reach, 1.1e-8. By closed form the edge passes the level at a chord of about 2.4e-4, and is past the band beyond it. Any valid body with an edge leaving a face beside an ellipse or a spline edge refuses the same way.

## The reading (a hypothesis to test, not a finding)

The stratum bounds the greatest distance **from above, to points of the face**. So it needs, for each point of the piece, *some* point of the edge, not the nearest. For any map `s(t)` of the piece's parameter into the edge's span strictly past its end brackets, `|c(t) − e(s(t))|` bounds the distance at `t`. With `s` affine through approximate feet at the piece's two ends, the difference reads by the mean value, `|D(mid)| + reach·|D′|`, with no closed-form foot and no uniqueness of one. An approximate foot only costs tightness.

- Check it against the witness, and an ellipse and a spline edge by hand, before building.
- If it is as tight as the line's and circle's readings on the bodies measured in PR 9718, **it replaces them**: one reading, not a third arm. If it is looser, say where and by how much, and keep only the arms that earn their place.
- What it promises has to hold at every scalar the reading runs at. Say what `s` must satisfy, where that is decided, and what happens at a closed edge's seam, at an edge whose parametrisation stalls, and where the approximate foot falls past the span.

**A wrong `true` is a silent wrong verdict**: the head runs past the leave, and that stretch is never read as a rest. Every row is written with that in mind.

## Rows and mutants

- The lens wall's head reaches its leave on the ellipse, in the row's poses, at f64 and `Interval`; and the same shape beside a spline edge.
- A piece whose nearest edge point is past the span reads no edge stratum.
- A sampled check: over the pieces read `true` on the lens, a spline body and PR 9718's bodies, no sampled point stands farther than the level from the face, with the counts.
- PR 9718's table (stops, cuts, time per body) before and after.
- Mutants, each red on a named row: the span check off; `s` allowed past the brackets; the mean value's step dropped; the piece's middle read alone; the difference read at one end.

## Tracker

File a row under `work/embed/` for the defect, P1, with the witness, and close it on the branch. Make `the-rest-of-an-edge-that-meets-…` blocked on it.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-22, before any draw): a mistake is a silent wrong verdict, on one function with a short argument. Copy this line into the row.

Marker: `EDGE STRATUM READY <head>`. Then hold the head still.
