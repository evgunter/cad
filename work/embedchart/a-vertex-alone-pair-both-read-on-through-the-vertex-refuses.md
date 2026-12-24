---
id: a-vertex-alone-pair-both-read-on-through-the-vertex-refuses
kind: issue
title: A pair sharing a vertex alone whose faces are both read on through it along their conics refuses, and a past curve there is read under the graph separator only
status: open
opened: 2026-11-18
priority: P3
cost: M
---

Filed by lane `embed/conic-vertex` (2026-11-18), as what its reading
leaves out. No measured body reaches either shape today.

`Reading::Conic` reads a corner of two arcs of one conic at a vertex the
pair shares alone (`corner_of`'s `alone`), its zero the conic run on
through the vertex (`Curved::past`). Such a zero is read only against a
partner whose zero set is on the shared cell (`past_read`), and only
under the graph separator built over that conic at the vertex
(`graph_of`). So:

- **Both faces read on through the vertex** (two faces each bounded at
  the vertex by two arcs of a conic, touching there alone) is refused at
  once (`stuck`): neither is read against the other. A reading would
  need the two runs decided apart in `R` off the vertex, which is the
  same question as the shared-edge case's
  `two_faces_run_on_along_one_circle_from_both_sides_do_not_certify`.
- **No plane reads a past curve at a vertex alone.** `planes_through`
  builds a plane through the vertex listing no edge, so it vanishes on
  no curve. The conic's own plane, listing both arcs, would hold the
  whole run; on the tee it does not part the pair (the cap's line edge
  lies in it), so nothing measured needs it.
- **Charts whose image of the conic no presentation reads** (a sphere's,
  a torus's or a cone's image of an off-axis conic) keep the corner
  `Structural`, as the shared-edge reading does (the two-arc lune).

## Measured instances, read elsewhere (EMBEDCHART, lane `embedchart/vertex-curves`, 2026-12-03)

- The re-measure on main counted `a_rim_across_a_walls_ellipse…`'s
  unparted `Cylinder:Of(Curve(past)) × Plane:Of(Point)` asks at a
  vertex alone under the second bullet. Traced, they were not that
  bullet's: the graph separator over the wall's ellipse parts the
  plane's corner. The quadrant presenting that corner leaned too far
  off the arc's tangent to be parted, and with the narrow lean
  (`injective::LEANS`) every ask of that test holds.
- The first bullet now also covers a run through the vertex
  (`injective::alone_run`): two faces each read on through a vertex
  they share alone, by a conic or by a run, are typed stuck there and
  refused at once (`stuck`). Pinned by
  `a_straight_angle_of_two_conics_at_a_vertex_alone_parts_a_corner_off_it`.

## 2026-12-23: two plane faces are parted in pieces

Two plane faces each running on through the vertex are parted where they leave it along no common ray, each in two pieces (`cut_apart`). Refused still: a pair with a common ray, and a cylinder's face read on through the vertex.

## Merged from `exits-behind-the-lens-once-its-pencil-reads-it` (2026-12-24)

That row's cause B is a measured instance of this one:
`bisector_nodes::an_arc_beside_a_far_node_refuses_as_itself`, `f64`, one
`Departure` at vertex `26v1`. `3v1` is B's wall (a rod about `y`) and
`15v3` is A's cap at `z = 0`; the cap's rim touches B's ruling `x = 1` at
`26v1`, which is all that the two faces share. Both are stuck there, so
`stuck_together` refuses at once, at depth 12. It needs a reading that
parts the two runs off the vertex.
