---
id: a-junction-under-subtract-or-intersect-refuses-at-the-fallbacks-extent
kind: issue
title: A G1 tube chain under ∖ or ∩ passes the crossing layer and refuses at the fallback's extent: tangent carriers with no crossing event leave the section's component count uncertified
status: open
opened: 2026-11-22
priority: P2
cost: M
---


Found by the elbow lane's crossing-layer change (`heldrecords/elbow-ends`,
2026-11-22). Once an edge that ends on a glued junction's rim has that
end's root factored (`reduce::junction_window`,
`geom_brep::curve_face::end_root`), the G1 tube chain of
`crates/sweep/tests/mate7a_torus_rest.rs` (two `tube_along_arc`
segments sharing their terminal meridian G1) gets through the crossing
layer under every op. The union stops at the finish on its seam's
stand-in descriptions (the elbow lane's PR 3). Under A ∖ B, B ∖ A and
A ∩ B all three refuse

> `FallbackExtentUnsupported { operand: A, face: …, what: "a curved
> face and a face of the other solid have tangent or near-tangent
> carriers and no crossing layer saw an event; the section's component
> count is not certified there" }`

pinned in `subtract_and_intersect_on_the_torus_rest_fixtures`. The two
solids share no interior, so ∖ is each minuend whole and ∩ is empty.
The fallback's extent reads the junction's tangent carriers as a
section it cannot count, though the glue door decided the pair a
junction whose interiors do not meet.

Not traced: the raising site's reading, and whether it reads the
glue's junction record at all. Not measured: the elbow's ∖ and ∩.

## A ball on a cone (2026-12-25, BOXFINISH)

The same sentence stops both differences and both intersections of a cone and a zone of a ball
that leaves its rim along it, the ball's centre on the cone's axis. The unions build
(`a_ball_on_a_cone_meets_it_at_the_rim_alone`,
`crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs`). Of 383 such poses drawn by
the review of PR 11116, none builds a ∖ or a ∩ (`one_circle cones`,
`probes/review-one-circle/one_circle.rs` on `review/one-circle`, 65e7224815). A rod with a ball
or a bell on its cap builds all six. The junction there already holds that the two surfaces meet
at the rim alone (`meet_at_the_rim_alone`, `crates/topo/src/boolean/mod.rs`).
