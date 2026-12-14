---
id: the-contact-depth-has-no-must-refuse-body-on-the-live-path
kind: issue
title: No body built through the engine reaches the contact-depth readings and must refuse there: the must-refuse neighbours are presentation fixtures
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found by contact-depth (PR 8634), against its brief's rule that each
newly certifying reading refuses a must-refuse neighbour on the live
path.

## Finding

The readings beside a tangent contact (`injective::contact_depth`,
`corner_depth`, `tied_parted`, `lens_bends`, `seam_parted` over
`order_two::depth_within`) each have must-refuse rows, red under a
mutant by name, but every one is a presented piece or a hand-stated
pair, not a body the engine builds:
`contact_depth_rows::a_contact_leaving_at_an_angle_refuses_at_its_point`,
`a_curvature_changing_sign_over_the_cell_splits`,
`tied_rows::a_tie_leaving_at_an_angle_is_read_by_the_depth_it_concedes`,
`a_creases_curve_is_read_by_its_bend_and_its_depth` and
`an_end_beside_a_pinched_vertex_refuses_at_its_point` (all in
`crates/topo/src/injective.rs`).

## What was tried

- **An end whose tangency is broken by a real angle α.** Tier 3 classes
  the edge `End` only where α times the faces' reach stays under the
  band, so the depth is at most (band/reach)²/(2κ); it passes ε only
  where κ·reach² < band²/(2ε), about 5e-8 m at K = 10. On a body of any
  millimetre reach and a curvature near 1/m the neighbour is a
  `Crease`, read at first order, and never reaches the depth; at the
  reach where it would, a part lies within the band and the asks
  (`clearance::part_distance`) refuse the pair first.
- **A curvature changing sign along the contact**: only the presented
  row; no swept or revolved body was built with an inflecting contact.
- **A tie whose edges cross**: not built. The tie body the engine
  builds, `a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn`
  (`crates/sweep/tests/`), is a valid tie; its pair is parted and the
  whole body refuses at its horn, which no reading of this unit reads.
- **The cusp**: no body in the census population reaches `cusp`
  (0 fires at default ε and 1e-12).
- **The lens node**: the pencil's bodies (`a_nodes_lens_is_parted_by_its_pencil`)
  are valid; no crossing lens was built.

## Open

A body that holds a tangent contact the engine accepts at tier 3 and
crosses beside it by more than ε, built through the verbs, so that the
depth's refusal is pinned on the live path. Until then the rule is met
at fixture level, as the corner unit's is (PR 9110).
