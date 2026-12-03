---
id: a-spline-crossing-on-a-trim-edge-within-its-reach-refuses
kind: issue
title: A spline edge's crossing whose reach holds a trim edge refuses, where an edge-edge meeting over the reach would place it
status: open
opened: 2026-11-24
---


Found by the crossing-parameter unit (`a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge`), 2026-11-25; restated 2026-12-02 on main's rebuilt readers. The row `contain::reach_rows::a_shallow_crossings_containment_answers_one_way_or_refuses` pins the refusal.

`topo::contain::placed_within_reach` reads a searched crossing against a face's trim for every parameter its check admits: an interior or exterior answer holds where the point is off every boundary cell by the band's escalation plus the reach, and a boundary answer (`OnEdge`, `OnVertex`) holds only where the reach is inside the band's zero and the point reads zero with the zero moved in by it. Its callers are `boolean::face_reading::face_crossings` (every crossing the curve × face table finds strictly inside a span, on a plane and on a curved face) and `boolean::reduce`'s `spline_interior`.

A ring composite's reach is the stretch on which a point reads ON, the band's zero over the crossing's sine or more (`geom_brep::curve_face::composite::walk`'s `reach`), so it is never inside the zero: **every spline edge's crossing that lands on a trim edge or a trim vertex of an analytic face refuses** (`Unsettled::Reach`), and one within about `(1 + 1/sin)` escalations of the trim escalates. Before the reach was carried these read `OnEdge` or `OnVertex` at whichever parameter the search stopped on. The same holds for a crossing an end's run joins to its edge's end where the face's boundary cuts the run (`face_reading::joined_on_face`, SPLICE's reading, unchanged): the run from an ON end to the root is inside the root's reach, so an edge that cuts the run is within it, and the containment that follows refuses. SPLICE's rows `boolean::reduce::end_rule_rows::the_spline_count_reads_a_joined_end_through_the_trim` and `a_joined_ends_searched_root_reads_at_a_dual_as_its_base_build` read a pierce `2K·ε` inside the edge there and now state the refusal (the containment's escalation at the band the reach moved out, at the default bands). The design of that reading (a joined end the trim cuts is read at the root's own place) and DL5.2 pull apart on every fixture of that shape; which gives is SPLICE's and Ev's to say, and the re-posing below is the way both hold.

That is the allowance reading of DL5.2. The other reading the rule offers builds these bodies: ask the model whether the TRIM EDGE lies within the band of the carrier over the crossing's stretch (an edge against edge meeting, `geom_brep::curve_pair`), and if it does, store THAT meeting's parameter, a place the model determines up to its own band, in place of the crossing's. What it costs: the face reading calls the curve-pair meeting on the stretch and re-poses the split point, and that meeting's own readers (the split's interiority on both edges) take its reach.
