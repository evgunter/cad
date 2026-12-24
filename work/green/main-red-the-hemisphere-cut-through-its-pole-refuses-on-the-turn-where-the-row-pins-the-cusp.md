---
id: main-red-the-hemisphere-cut-through-its-pole-refuses-on-the-turn-where-the-row-pins-the-cusp
kind: issue
title: Main red: the hemisphere cut through its pole refuses its measure at props_sphere_loop_turn, where a_plane_through_a_pole_cuts_a_cap pins props_sphere_loop_cusp
status: open
opened: 2026-12-23
priority: P2
cost: E
refs: [a-sphere-face-with-a-zero-angle-corner-refuses-its-measure, a-near-tangent-sphere-junction-whose-arcs-part-past-the-band-at-second-order-is-refused-on-its-turn]
---


Found by BOXFINISH's switch-deletion lane (2026-12-23), locally on main at `a886bc7eed` plus PR 9839's
arm fix, and in a hosted run of its own branch on main at `070c2daef1`.

## What

`crates/sweep/tests/a_plane_through_a_pole_cuts_a_cap.rs`,
`a_plane_through_the_pole_cuts_each_hemisphere_at_its_cap` (slow set) fails: the plain hemisphere less
the half-space along `(1, 1, 0)` is refused with `VolumeUncomputable { source: Face { source:
SphereLoop { what: "props_sphere_loop_turn" } } }`, where the row looks for `props_sphere_loop_cusp`.
The body is refused either way, so no answer turned: only the premise named has changed.

**Likely cause (read from the history, not bisected):** ONEROUND's sphere-cusp unit
(`f9dd4bcb96`, `617256b4a1`, `5435c36db4`) split the one cusp gate into two premises, the census's number
for a junction's two arcs and the first-order turn. A section circle tangent to the rim parts from it at
second order, so the junction now passes the first and refuses on the second.

The row is in the slow set and in a file no recent PR edited, so no gate ran it.

## Done when

The pin follows what main does, judged: that `props_sphere_loop_turn` is the right premise for a
zero-angle corner whose arcs part past the band at second order. Update the text of NEARPOINT's
`a-sphere-face-with-a-zero-angle-corner-refuses-its-measure`, which names the old premise, to match.
