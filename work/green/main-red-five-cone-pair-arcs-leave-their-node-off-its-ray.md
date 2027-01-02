---
id: main-red-five-cone-pair-arcs-leave-their-node-off-its-ray
kind: issue
title: main red: five cone-pair rows carry an arc that leaves its node off its ray, and the sliver's march refuses by its tube
status: open
opened: 2026-12-27
---

Found by IMPORTGATE, on main at d5627c47558, at ε 1e-9 (the slow set). All six
fail the same way, with the same numbers, on `importgate/section-past-the-edge`.

`crates/geom-brep/tests/cone_pair_section.rs`, each at `crossings_carried`'s
"leaves its node along ..., not its ray ...":

- `a_crossing_near_the_generator_is_carried_to_it`
- `a_crossing_tangencys_arcs_are_carried_to_it`
- `a_moved_cone_pairs_crossing_is_carried_to_it`
- `a_moved_crossing_is_carried_to_it`
- `moved_grazes_and_lobes_carry_or_refuse_their_seeds_in_a_node`

`crates/geom-brep/tests/m5_pr7_ssi.rs`:

- `a_sliver_the_march_could_step_through_refuses_as_near_tangent` reads
  `CertificateEscalated` at limb 3's tube where it asks for the march's step in
  the band.

Which merge turned them red was not looked for. PR 11605 changed how a march's
settle ends and is the last to touch `ssi/march.rs`, so it is the first to try.

## Done when

The six pass on main, or each asserts what the kernel now answers, with a reason.
