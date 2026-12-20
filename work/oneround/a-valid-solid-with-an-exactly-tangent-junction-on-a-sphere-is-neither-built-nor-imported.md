---
id: a-valid-solid-with-an-exactly-tangent-junction-on-a-sphere-is-neither-built-nor-imported
kind: issue
title: A valid solid with an exactly tangent junction on a sphere is neither built nor imported
status: open
opened: 2026-12-18
priority: P3
cost: M
design: true
---


## The body

A ball with two flat faces whose circles touch at one point: the two
planes meet along a line tangent to the sphere there, so each cuts off a
cap and the caps touch only at that point. V=1, E=2, F=3: the vertex,
the two circles (each a closed edge from the vertex to itself), the two
discs and the sphere face, whose one loop runs both circles and has two
exact cusps at the vertex. It is a valid solid, and a shape someone
draws on purpose (tangent trims are drawn, Ev, PR 8299).

## What the kernel does with it, base and head of PR 9032

Measured on the merge base `71ff35a37c` and on PR 9032's head
`130d7e84d1` (2026-12-18), and re-run on the PR's third fix pass
(2026-12-19), with identical results at every door that produces a body:

- **The Boolean** (editor-core: the unit ball revolved about y, less
  two bricks whose near faces are the two planes; cap pairs of 0.5 and
  0.5, 0.3 and 0.9, 0.8 and 0.2 rad): refuses, "whether a corner is
  straight or folds back on itself is undecided … Recourse: reshape that
  corner so its edges span clearly more than the tolerance and are
  clearly not in line", margins 0.959, 0.591 and 1.414 alike on both.
  Moving the second plane 1e-3 off the tangent line either way builds,
  passes tier 3, measures and tessellates, identically on both.
- **Import** (`import_step`, 36 hand-written files: radius 10 mm and
  1 km, centred at the origin and 300 mm out, three sphere-axis poses,
  four cap pairs): refused on both. The base refuses at tier 3 ("a
  sphere face's boundary does not bound a region of its sphere … this is
  a kernel defect or a damaged file"); the head refuses earlier, at the
  pole reading, as a tangent junction.
- **Props** (`curved_face`, `boundary_material_sign`): refused on both;
  the turn at the junction reads zero at any lever.
- Tessellation, tier 3 and mass properties are not reached, since no
  door builds the body.

The probes are a pncad example and an editor-core test, in
`analysis/oneround/a-tangent-junction-ball/` with how to run them; the
sphere face's loop is pinned in
`crates/geom-brep/tests/sphere_loop_junctions.rs`
(`a_ball_with_two_touching_flats_ends_on_reshaping_its_corner`).

## The question

Whether the kernel should read this body. Its sphere face's side is
well defined: the two cusps are exact, and the face lies outside both
caps. What refuses it is that every reading of a sphere face's side
through a turning sum needs each junction's turn to have a sign, and an
exact cusp's turn is ±π. A reading that took a tangent junction's turn
from the arcs' second-order separation (the curvature difference, as
NEARPOINT's
`a-near-tangent-sphere-junction-whose-arcs-part-past-the-band-at-second-order-is-refused-on-its-turn`
asks for a near-tangent one), or a point-in-face door that needs no
turning sum, would read it. The Boolean's refusal at the same junction
is its own reading of the corner, and moves with the same question.
