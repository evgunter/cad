---
id: a-face-is-read-closed-through-its-carriers-and-stored-vertex-points
kind: issue
title: A face's loops are read open at their in-band gaps, and a line edge two ways: close every loop through its carriers and its vertices' stored points, and read every face through its record
status: closed
opened: 2026-12-17
priority: P1
cost: H
closed: 2026-12-19
---


Filed by the far-point design fork; the rule is
`[geom-brep.face-anchored.closed]` and `.plane` as ratified by
`[ev]` PR 9501 (Ev, 2026-12-17: "these both sound good!"). This is the
foundation the curved-arm rows build on.

## What

- A loop is read open at its in-band gaps. `LoopEdge`
  (`crates/geom-brep/src/props/mod.rs:180`) states each edge as its
  carrier over `[t0, t1]` with loop-local vertex tags, but no vertex
  point; a curved face's vector area is summed over the evaluated
  carrier ends, so it depends on the point it is summed about.
- `loops_anchor` (`mod.rs:974`) takes the mean of
  `LoopEdge::traversal_start`, evaluated carrier ends, not the stored
  vertex points `.anchor` names.
- A line edge reads two ways in one body: `topo`'s `shell_polygons`
  (`crates/topo/src/props.rs:2271`) reads it as the segment between
  its vertex points, the fan route as its carrier between its ends.
  The tally row `a-fan-over-carrier-ends-reads-an-ulp-gap-at-the-faces-length-times-its-lever`
  is this class; it moves here.
- A plane reads the fan of its own boundary and never its record
  (`planar_face`, `mod.rs:1012`); `.plane` now reads the record
  through the anchor's offset, evaluated error-free.
- `props/mod.rs`'s Formulation header still names the plane origin and
  the cylinder axis origin as anchors (stale since PR 6505).

## Cure

Every edge contributes its carrier over its span, each end joined by a
straight segment to its vertex's one stored point (keyed by the vertex
tag, so two edges cannot state one vertex two ways; hand-built loops
state their points). `loops_anchor` reads the stored points.
`shell_polygons` stops being a second rule (on an all-line walk it is
the same reading to rounding). A plane's term is `(a − c)·A⃗` minus
the anchor's offset from the record times the projected area, the
offset evaluated with `geom_core::exact`'s error-free arithmetic.

## Measure first

- The largest edge-end-to-vertex distance over the suite, and which
  hand-built loops lack vertex points.
- Re-subdivision: insert a vertex on a line carrier with a neighbour
  stood off by ε; the reading must not move beyond rounding (the
  designers' exact-rational models: 0, or 3.7e-14 in f64; the chord
  rule moves it by about δ × length × width / 2).
- `sweep::all a_curved_keel_in_the_plane` halves against the whole at
  ε 1e-6; the `vee300 nt e1 a4 d1e-10 cp I` mixed-walk witness (the
  tally row's); a planar body with vertices stood off by ε; the
  PR 4386 sliver must not flip sign.
- `topo`'s `sliding_every_record_along_its_symmetry_moves_no_reading`
  stays green (its leaned plane records are read through the offset
  now; sliding them along the plane changes no offset).

## Closed (NEARPOINT, PR 9529, 2026-12-19)

PR 9529 merged (`361a5282`) after a paired review, two fix passes and a
confirming read (row `docs/second-reviewer-log/rows/PR-9529.md`). Every
loop is read closed through its vertices' stored points in every lane;
the anchor takes one stored point per vertex; every plane is read through
its record, its offset taken from the unmoved record before the walk
carries the loops; the exact route sums about the least corner of the
faces' anchor points; the shell is read about a stored vertex chosen by
coordinates. Left open by it:
`a-leaning-plane-faces-flux-moves-when-a-vertex-is-inserted-on-its-edge` (P2),
`a-split-donut-seam-moves-the-volume-an-ulp-through-its-closure-segments` (P3),
`the-corrupt-body-rows-name-says-the-raw-door-panics-only-where-it-did` (P4).
