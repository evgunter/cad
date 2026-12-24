---
id: a-loft-caps-plane-is-summed-in-the-authored-vertex-order
kind: issue
title: A loft cap's Newell plane is summed from the authored start vertex, so re-spelling a section moves the cap's bits
status: closed
opened: 2026-10-06
closed: 2026-12-24
pr: 10404
priority: P2
cost: M
---


## Closed (2026-12-24): a cap is its station's frame

Nothing is summed over the ring any more. Since PR 6972 a loft's cap is its
station's frame (`swept::cap_plane`; the crate README, "A sweep's carriers
come from its frames"). Written from any start vertex and in either sense, a
section's caps keep `(origin, normal, u_ref)` bit for bit, held over an
irregular pentagon on stations turned about two axes, from all five corners
in both senses (`crates/sweep/tests/loft_v_is_the_section_set.rs`,
`a_tilted_irregular_loft_keeps_its_caps_from_every_corner` and
`a_tilted_irregular_loft_keeps_its_caps_in_the_other_sense_from_every_corner`).

**A placement rolled by one of its section's own symmetries still turns the
cap's `u_ref`, and that is right.** A rolled placement is another station
frame, and a cap is its station's frame, so its `u_ref` follows what the
author wrote. The origin and normal keep their bits.
`a_loft_whose_sections_are_rolled_by_their_own_symmetry_builds_the_same_body`
pins both.
