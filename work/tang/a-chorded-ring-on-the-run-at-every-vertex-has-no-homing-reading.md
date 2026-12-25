---
id: a-chorded-ring-on-the-run-at-every-vertex-has-no-homing-reading
kind: issue
title: A ring already chorded with every vertex on the run, or a chart ring every vertex of which has a degenerate ray, refuses RingHomingAmbiguous though a point of it decides
status: closed
closed: 2026-12-25
opened: 2026-10-03
priority: P3
cost: M
refs: [a-pierce-strut-at-a-pinch-has-no-vertex-off-the-run]
---

**Closed** (2026-12-25, BOXFINISH). `ChordJoiner::rehome_rings`
(`crates/topo/src/chord_join.rs`) sends a ring that still has a segment to
come to the face that its partners are in. A finished one is read at its
vertices and then at the middles of its own edges: against the run on a
plane, and in the new face on a cylinder, cone, sphere or torus
(`loop_side::side_of_an_uncrossed_ring`). A ring whose middles all lie on
the run too, with no partner, still refuses, and so does one on a spline
wall, whose point-in-face door cannot say yet
(`the-spline-placement-read-certifies-no-second-in-trim-foot`).

Two of its lines are of their dates. A body does reach it: a plug in a
square frame's hole, its corners on the hole's sides, flush with a plate's
top (`a_ring_joined_along_its_face_goes_with_its_partner::a_plug_in_a_frames_hole_meets_the_plate_they_are_flush_with`).
And a polygon of struts that are all pending no longer refuses at its last
join where the middle of a straight segment of it says its side
(`ChordJoiner::home_by_segments`); the curved case is
`boxfinish/a-polygon-of-curved-segments-with-every-site-on-a-run-is-placed-by-nothing`.

## What it was filed as

`ChordJoiner::rehome_rings` (`crates/topo/src/chord_join.rs`) defers a
ring every vertex of which lands `OnBoundary` only when the ring is still
all null edges, an unjoined pierce ring (`is_pierce_ring`). Once a
pierce ring has been chorded to another site by a `mekr`, it carries a
real chord edge. If every vertex it then has sits on a later run, it
refuses `RingHomingAmbiguous` as before, although the chord's interior
is off the run and says which side the ring is on. `ring_side` reads
vertices only.

The shape needs a polygon with at least two sites on another polygon's
outline. Its chorded sites would all have to lie on that outline, which
takes a non-convex neighbour: say, a triangle in a U's concavity
touching it at its corners. No body has been built that reaches it. A
polygon that completes inside a ring still pending refuses through
`place_pending` instead (`a_mef_inside_a_pending_loop_refuses`).

## The chart lane's degenerate rays (TANG review, 2026-10-03)

On a wall's chart, `chart_ring_side` skips a vertex whose azimuth ray
is degenerate: the ray passes a run vertex, or the vertex sits at a
crossing's height. A ring with every vertex skipped is
`RingSide::Undecided` and refuses `RingHomingAmbiguous`. That happens
even when the ring is decidably off the run, for example a vertex at
the same azimuth as a run vertex but at another height. The refusal
predates the strut fix. A pierce strut at a pinch on a wall always
reads this way, because its point is a run vertex. So the chart lane
defers nothing, and a declared curved union there falls through to the
REST door. `full_turn_bore_mate`'s shaft off the bore's seam is the
reachable case, where the strut at (−0.25, 0.433, 2.0) shares its
azimuth with the run at heights 0.5 and 1.0. Reading a degenerate
vertex's height against the run vertex's own height would separate
"on the run" from "off it at that azimuth". After that, a strut that is
genuinely on the run could defer on a chart too.

## Candidate

Read a chord edge's midpoint after the vertices, in `ring_side` and
`chart_ring_side`. The first job is a body that reaches the shape. On
the chart, split a degenerate ray's verdict by the endpoint's height
(above).

## Evidence (2026-10-07, TANG `tang/sphere-ring-island-winding`)

A sphere face's ring re-homing, `chord_join::path_ring_side`, reads
the same way: a path from a ring vertex on the run lands
in the zero band and says nothing, so a ring every vertex of which is
on the run (a pierce strut at a pinch included) reads `Undecided` and
refuses. No row reaches it on a sphere either.

## Evidence (2026-10-29, SECT `sect/rehome-by-path`)

The chart lane is gone: a cylinder face re-homes its rings by the
path (`chord_join::path_ring_side`), as the sphere, cone and torus
faces do. So the degenerate-ray half above retires: a vertex at a run
vertex's azimuth but off the run reads its side
(`chord_join::wall_ring_rows::a_vertex_at_a_run_vertexs_azimuth_reads_its_side`).
What remains is this row's first half on every curved face: a ring
every vertex of which is on the run reads `Undecided` and refuses
(`a_ring_vertex_on_the_run_says_nothing`), since `path_ring_side`
asks only vertices; a chord edge's midpoint would decide.

## Evidence (2026-11-20, SECT `sect/coaxial-rehome`)

SECT's `a-union-of-two-axis-placed-revolves-refuses-ring-homing-ambiguous-since-rehome-by-path`
is not this row's shape. Its refusing ring was a pierce ring at
(0.5, 1, 0) on the shaft's half-wall, strictly inside the run
y ∈ [0, 1.5], and off the run. Every ruled path from it ran through a
run vertex. Its ruling passed the section vertex (0.5, 0, 0), and its
parallel passed the run's vertices at height 1 on the wall's two
rulings. Detours (`ring_path::Carrier::detours`) now read it. A ring
every vertex of which is on the run still reads `Undecided`
(`wall_ring_rows::a_ring_vertex_on_the_run_says_nothing`), so this row
stays open.

Moved from TANGTAIL to TANG on 2026-11-20, by `git mv`, when TANGTAIL merged into TANG: TANGTAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TANG carries.
