---
id: departure-rows-on-a-placeholder-carrier-can-take-their-refusal-from-the-heading
kind: issue
title: injective's presentation rows store a placeholder carrier on every edge rim() builds, so a separator built through it is not the edge's plane and a negative row can take its refusal from the heading alone; and 'a heading never forges' rests on the stored carrier lying on the chart edge, which nothing checks
status: open
opened: 2026-12-02
priority: P3
cost: E
---


## Finding (EMBEDSMOOTH lane sliver-heading, PR 8027's review, 2026-12-02)

Latent unsoundness in a guard, not in the kernel.

`crates/topo/src/injective.rs`, `presentation_rows::rim` stores every
edge's carrier as `Curve3::line(origin(), exact_x())`, whatever chart
line the edge's `Iso` names. A separator built from that carrier
(`planes_through`'s `about` through a `Zero::Through` side's
`named_edge`, the line plane, `graph_of`) holds the x-axis, not the
edge. A row whose expected outcome is a refusal can then refuse only
because the heading happened to orient that plane badly, and a heading
change can turn it green without the reading it guards changing.

**The witness, fixed in PR 8027.**
`a_face_through_the_unshared_arc_of_a_side_is_not_certified` built its
ruling `u = 0.3` with `rim()`. With `heading` replaced by a seeded random
unit vector, the pair certified on 201 of 300 seeds (the reviewer's run)
and 53 of 100 (this lane's run). With the ruling's own line stored
(`Curve3::line(on_cyl(0.3, 0.0), exact_z())`), 0 of 300.

**The sweep.**
- **Static.** Rows in `presentation_rows` that reach `rim()`, directly or
  through a helper (80 helpers and rows reach it), and assert a negative
  outcome (`!matches!(.., Certified)`, `!parted`, a split or a refusal):
  1. `a_face_through_the_unshared_arc_of_a_side_is_not_certified`: fixed
     (above).
  2. `two_faces_run_on_along_one_circle_from_both_sides_do_not_certify`.
  3. `two_arcs_of_one_circle_at_a_vertex_alone_are_read_on_through_it`.
  4. `the_graph_through_a_vertex_alone_parts_a_corner_off_the_disc_and_not_one_across_it`
     (its "runs into the disc" half).
  5. `a_crossing_quadrant_tangent_to_the_conic_at_a_vertex_alone_is_not_parted`
     (its crossing and inside halves).
  6. `a_wedge_plane_holding_the_cones_second_ruling_is_not_parted`.
- **Dynamic**, over every `injective::` test with the seeded random
  heading (20 seeds, then 100 on rows 2 to 6 and on
  `a_rim_folded_on_itself_is_a_cusp_and_across_it_certifies`): no
  negative assertion of rows 2 to 6 failed on any seed. Every failure
  was a positive assertion: a certificate lost, which is the heading's
  only legitimate effect. Rows 2 to 6 are left as they are: their
  negatives do not rest on the heading.
- **Blind spots.** The random heading replaces `heading` only, not
  `wedges_apart`'s normal or a conic's own plane. A row whose negative
  rests on the placeholder through some other reader is not caught.
  Fixtures outside `presentation_rows` that build `Rim`s by hand were
  not read for placeholder carriers. A seeded run is a sample, not a
  proof.

**What is wanted.** `rim()` should store the edge's true carrier for the
chart line its `Iso` names: a ruling's line or a parallel's circle on
`cylinder()`, the image line on a plane. Then no row can take its
outcome from a separator that does not hold its edge.

## A premise neither `heading` nor `sign_on` checks

"A wrong heading costs a certificate and never forges one" (PR 8027's
soundness argument) rests on each separator vanishing on the shared
cell. That holds because the separator is built from the stored carrier
(`planes_through`, `graph_of`) and the zero side is read zero by
membership (`On::holds`), on the premise that the stored carrier lies
on the chart edge the side is. Neither `heading` nor `sign_on` checks
that premise. A tier-3-valid body establishes it: check 8 re-certifies
the pcurve rows against their edges' carriers through the chart
(`ValidationError::Pcurve`, `Along::of`'s doc). A fixture that is not
such a body, like `rim()`'s, does not have it, and that is how the
witness above certified under a random heading.
