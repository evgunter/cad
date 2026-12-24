---
id: a-loft-caps-plane-is-summed-in-the-authored-vertex-order
kind: issue
title: A loft cap's Newell plane is summed from the authored start vertex, so re-spelling a section moves the cap's bits
status: open
opened: 2026-10-06
priority: P2
cost: M
---


A loft's cap is its station's frame (`swept::cap_plane`, since PR 6972),
so nothing is summed over the ring any more: written from any start
vertex and in either sense, the caps' `(origin, normal, u_ref)` are
bit-identical, on an irregular pentagon over tilted stations too
(`crates/sweep/tests/loft_v_is_the_section_set.rs`,
`a_tilted_irregular_loft_keeps_its_caps_from_every_corner`, which goes red
where the origin is the ring's mean summed in the authored order).

## What is left

**A placement rolled by one of its section's own symmetries still moves
the cap's `u_ref`.** The origin and normal hold bit for bit, but `u_ref`
is the placement's own first axis, so a square rolled a quarter turn
stores a cap whose chart is turned a quarter
(`a_loft_whose_sections_are_rolled_by_their_own_symmetry_builds_the_same_body`
pins it). It is no rounding: the crate README's rule that a cap is its
station's frame ("A sweep's carriers come from its frames") says so. Either
this row closes on that reading, or a cap's `u_ref` is to be a function
of the point set, which would change that rule.
