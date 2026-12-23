---
id: two-plane-horns-meeting-tip-to-tip-at-a-vertex-shared-alone-are-not-parted
kind: issue
title: Two coplanar plane faces whose horns meet tip to tip at a vertex they share alone (a bar's face cut by a pipe tangent to the bar's side) are not parted, so the pair refuses Departure at that vertex
status: closed
opened: 2026-12-17
priority: P0
cost: M
closed: 2026-12-20
---


## Finding

Found by `embedcorner/horn-beside-vertex`. That lane reads a plane's horn
whose curve is the shared edge (`horn_graph` in `crates/topo/src/injective.rs`).
After it, the witness of
`a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure`
gets past its Cylinder/Plane pairs (`4v1 × 10v3` across `13v3`, and
`6v5 × 10v3` across `28v1`). It now refuses one step on:

`verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`
(pipe ∪ bar): `Uncertified { a: 10v3, b: 16v1, shared: Vertex(14v1), arm: Departure }`.

Measured on `embedcorner/horn-beside-vertex-measure` `190aec3e62`, which is
main `8bb750d9d5` merged with `embedgate/gate` `1d77c0819f`, plus the
lane's fix. The run used `--profile ci` (probe run 49997861301) with the
ported `CC_TRACE` trace. The trace is measurement only.

## The shape

`10v3` and `16v1` are planes that lie on one plane: the bar's face, cut
by the pipe. The pipe's circle is tangent to both of the bar's side lines,
at `14v1` and `16v1`. The two faces share those two vertices and no edge.
At each of these vertices, each face is a horn:
- On `10v3` at `14v1`: line `12v5` and arc `13v3`.
- On `16v1` at `14v1`: line `29v1` and arc `18v5`.

The two lines are collinear and leave the vertex in opposite directions.
The bar's side face `9v5` holds both lines and keeps a tie at `14v1`.
Each face keeps two ties at each of the two vertices.

## The body row and a second pair

The row `a_bar_tangent_to_a_pipe_is_read_at_its_horns` (in
`crates/sweep/tests/`) builds this union and pins it. Measured on
2026-12-19 (hosted probe run 50510656942, `--profile ci`), at f64 and at
Interval, in five poses (as built, two moves, a turn and a mirror):

- The whole body refuses `Uncertified` `Departure` at a vertex, at this exit.
- Of the 91 face pairs, 89 are `Embedded`. The two that refuse are both
  tip-to-tip pairs of plane horns:
  - `10v3 × 16v1` at `14v1`, the pair above;
  - `14v1 × 15v1` at `18v1` (at `20v1` in the mirrored pose), the same
    shape on the bar's other face.
- Bar ∪ pipe (measured in the same run, not pinned) refuses the same two
  pairs under its own keys: `1v1 × 11v3` at `11v1` (`12v1` mirrored), and
  `2v1 × 8v3` at `9v1`.
- All 40 pairs of a pipe face with a bar face are `Embedded`.

The row asserts these counts. When this exit is fixed, the row's
`refused == 2` and its whole-body assertion are what move.

## Cells at the depth floor

- **At `14v1`:** both faces are presented. `10v3` is presented as
  `Through(YLo, [its line], 14v1)` and `16v1` as `Point(XHi, YLo, 14v1)`.
  The pair is still not parted (60 of 60 traced cells).
- **At `16v1`:** `10v3` is refused `Structural(Vertices([16v1]))`, and
  `16v1` is presented as `Point(XLo, YLo, 16v1)`. The trace shows
  `Stuck::at 16v1` on `10v3`'s side. It does not say which reader
  refused.

## The open question

This is close to form 2 of the parked
`a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`:
a horn's tip at a vertex shared alone, whose tie is kept but which no
reading parts. Here the partner is a coplanar horn, not a tangent cylinder.

Two things are not yet traced:
- which reading parts two horns that meet tip to tip, if any (`tied_side`
  or `tied_parted` at a vertex shared alone);
- why `10v3`'s corner at `16v1` is refused while its mirror at `14v1` is
  presented. `16v1` is the end where the arc arrives at the vertex. At
  `14v1` the arc leaves it.

This exit blocks the gate's landing, like the row it was found under.

## Beside it in editor-core

The same lane probed editor-core's `intent_s6_d_tangency` and
`intent_s6_e_traced_on_a_face` through the gate (probe run 50005662779,
measure branch `318e7949da`), a measurement of 2026-12-17 not re-taken
since: after the fix, 9 unions still refuse, against 19 without it.
- Eight are `Departure` refusals. Six of them are at a vertex two faces
  share alone:
  - `5v5×11v1` at `10v1` (3) and at `11v1`;
  - `10v1×11v1` at `11v1`;
  - `10v1×12v1` at `10v1`.
- The other two are across an edge: `5v5×11v1` across `21v1`, and
  `7v3×8v3` across `14v3`.
- The ninth refuses `Crosses` at 1.4e-17 m. It refused the same way
  before the fix.

These were not traced, so it is not known whether they are the
tip-to-tip shape.
