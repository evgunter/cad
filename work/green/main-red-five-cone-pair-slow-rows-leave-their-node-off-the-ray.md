---
id: main-red-five-cone-pair-slow-rows-leave-their-node-off-the-ray
kind: issue
title: main red (slow set): five rows of cone_pair_section read a carried arc's tangent at its node off the node's ray
status: open
opened: 2026-12-26
priority: P1
---

Five slow rows of `geom-brep::all`, `cone_pair_section`, fail at one check (`crates/geom-brep/tests/cone_pair_section.rs:2007`): the
tangent of a carried arc at its node is to run along the node's ray, with a cosine over 0.99.

| row | the first arc that fails | the cosine |
|---|---|---|
| `a_crossing_tangencys_arcs_are_carried_to_it` | the graze, end 0 | 0.989 |
| `a_crossing_near_the_generator_is_carried_to_it` | the rod at 60°, end 0 | 0.953 |
| `a_moved_crossing_is_carried_to_it` | the moved lobes, the partner first, end 1 | 0.988 |
| `a_moved_cone_pairs_crossing_is_carried_to_it` | the narrow cone under motion 0, the partner first, end 0 | 0.982 |
| `moved_grazes_and_lobes_carry_or_refuse_their_seeds_in_a_node` | the graze under motion 0, end 1 | 0.965 |

All fail on main `39e90ddc6f2` at the default ε, and in the same words in a run of the crate's whole slow set on PR 11731's branch. One check and one message, so read as one cause; that is not shown. Not looked for: which merge turned them, and whether
the arc or the ray is the one that is off.
