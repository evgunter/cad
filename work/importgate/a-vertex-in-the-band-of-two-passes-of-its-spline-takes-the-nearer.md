---
id: a-vertex-in-the-band-of-two-passes-of-its-spline-takes-the-nearer
kind: issue
title: "import: an edge's vertex within the file's band of two passes of its spline takes the nearer one and says nothing"
status: closed
opened: 2026-12-26
closed: 2027-01-02
priority: P1
cost: M
---
Found by the review of PR 11562. An edge's part of its spline is read off its
two vertices (`crates/step-import/src/geometry.rs`, `spline_trim` and
`nearest_param`): each end is the vertex's nearest point on the curve. Where
the curve passes the vertex twice within ε_in (it crosses itself, or turns back
beside itself), either pass may be the edge's, and the reader takes the nearer
one. The edge can then gain or lose the bend between the two passes, and
nothing is said. `[import]`: data ambiguous at ε_in's scale fails typed.

The review's probes of `spline_trim` at 1e-9:

- on a loop that crosses itself, a vertex exactly at the crossing takes the
  first of the two passes found; from 1e-9 of the parameter either side it is
  right;
- on a hairpin, a vertex off the curve by up to 0.9 ε_in is read right at a gap
  of 30 ε_in and up, and can take the other pass at 9 ε_in and under.

No file is known whose body goes wrong by it. A loop's edge from the crossing
round to it, on two vertices, refuses today as an edge whose end is at or before
its start.

## Why it is not a few lines

The rest of the curve has to be searched for a second pass, with a stretch about
the first one left out. What to leave out is the question. A fixed parameter or
a fixed length can hide a small bend. The stretch whose control net stays
within a few bands of the vertex is one that no choice inside it can move by
more. On a closed spline that stretch runs on through the spline's own start,
where the two ends of the domain are one pass and not two. And a vertex that
stands at its own end of the domain keeps that end, or every closed spline on
two vertices would read as ambiguous.

## Done when

A vertex that the file's band places on two passes refuses, naming the vertex
and ε_in, with rows for a crossing, a hairpin, a cusp (one pass) and a closed
spline with a vertex beside its start (one pass).

## Closed

`geometry::passes` finds every stretch of the curve at the vertex, by halving the curve
down to pieces that its control points hold off the vertex or within the band's
escalation of it. Two stretches are two passes where a piece between them is proved
past that escalation, so a cusp is one. A closed curve's start is counted once.

The edge runs forward, so each pass of its start before a pass of its end is a run of
it. Where there is more than one, **the edge's own walls are asked**: a run with a point
proved past the band's escalation off either wall is not the edge. One run left is
taken. Where more are left the edge refuses, as `Refusal::TwoPasses`, which names the
edge and the vertex and says to cut the curve to the edge's stretch. Where the walls
deny every run, the edge is read from the nearest points and refused by its own miss.

**What is still taken without a word.**

- **A vertex at its own end of the domain is on that end**, though the curve passes it
  again, where the walls hold that run. So "where more are left the edge refuses" does
  not hold for it: a closed figure of eight that starts at its crossing is read from or
  to its start.
- An edge on one vertex is the whole of its curve.
- A hairpin whose two sides lie within the band along the whole edge is a curve that
  goes over itself (`runs_again`), and is handed on whole.
- A second pass in the band, past its zero, is not refused.
- A choice between runs that are all a few of the band long moves the edge by no more
  than the band's escalation, and the nearest is taken.

Rows in `crates/step-import/src/geometry.rs`, and whole prisms in
`crates/step-import/tests/a_vertex_on_two_passes_of_its_spline.rs`.
