---
id: a-cylinders-shared-arc-running-on-along-an-unshared-arc-at-a-straight-angle-is-read-by-no-run
kind: issue
title: A cylinder's shared arc meeting an unshared conic arc at a straight angle is read by no run: reading_in's one-shared curved arm and graph_read's runs_on still gate the run on runs_through
status: closed
closed: 2026-12-23
pr: 9967
branch: embedgate/one-shared-run
opened: 2026-12-07
priority: P3
cost: M
refs: [a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run, a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run]
---

## Finding

Found by `embedchart/periodic-both-shared`'s sweep (pattern: `runs_through(`
and the `Surface::Plane | Surface::Cylinder` scopes in
`crates/topo/src/injective.rs`). That unit lets a cylinder read a corner of
two **shared** conic arcs as one run (`shared_run`, then `cylinder_run`, in `reading_in`'s
both-shared arm and in `graph_read`'s `runs_on`). The one-shared arm beside
it is unchanged: in `reading_in`, a curved next edge is admitted only
`runs_through(s) || lean() == Some(Lean::Decided)`. In `graph_read`, the run
is admitted only `runs_through || Alone || walls_run`, or by the new
both-shared scope.

So on a cylinder, a shared conic arc whose next edge is an **unshared** conic
arc leaving at a straight angle or a G1 joint (the lean undecided) gets no
reading at any depth. The face is `Structural` at the vertex.

On a plane the same corner is read as one run whose part past the vertex is
off the shared cell (`past`). It is read only under a graph separator run on
along the next edge (`past_read`, `graph_run`). A cylinder at a vertex the
pair shares alone already reads that past run (`alone_run`). So the
machinery exists, but its argument for an edge-shared corner on a periodic
chart is not made.

**No measured body is known to refuse here.** None of the
periodic-both-shared witnesses do. This is the sweep's hit, not a
measurement. First step: find a body (a rod cut obliquely through its seam,
with the cut's ellipse shared on one side only) and measure it at the census
door.

## Closed (2026-12-23, PR 9967)

Read as one run, or alone where the next arc bends onto the face within the
depth. The measured bodies this row lacked are section splines, not conics:
a rod through a drum wall, a drum pair near a right angle, a curved mate with
a ring (`probes/landing-census` on `embedgate/landing-census`, JUNCTION-A).
