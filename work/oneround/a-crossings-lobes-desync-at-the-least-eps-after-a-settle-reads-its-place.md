---
id: a-crossings-lobes-desync-at-the-least-eps-after-a-settle-reads-its-place
kind: issue
title: At the least ε a cone pair's crossing lobes refuse to carry, Desync on a marched arc's end, since PR 11605
status: open
opened: 2026-12-28
priority: P2
---

`geom-brep::all cone_pair_section::a_crossings_lobes_are_carried_to_it`
turned red at ε 1.37e-12 with **ONEROUND's PR 11605** (`33a3f5633c1`, "a
settle's target is its place as well as its residual, and a rod grazing a
barrel builds at 1e-6"): it passes on the merge before (`4aa4b173b6d`, #11710)
and fails on the merge, run alone (GREEN, lane A, round 13). Main
`8f146354bcb` reads the same:

    the lobes: the carry refused: Desync("a marched arc's end names another ray than its tube's last box's sector")

A `Desync` is the march's records disagreeing with each other, not a
refusal of the geometry. At the default ε and 1e-6 the row passes. Not
traced: which settle's new target moves the arc's end into another sector.

GREEN pins the row at that stop at the least ε
(`work/green/main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa.md`).

**A Boolean reaches it too** (2026-12-30): at ε 1.37e-12 a rod tangent to a
cone's side on the cone's seam answers `JoinDesync` with the same words
(`a_rod_crossing_the_cones_side_on_its_seam_refuses_at_the_node_in_every_order`,
`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`, which takes
that answer at the least ε alone). The seam is cut at the node there; the pair
used to refuse at the seam, before the march.

**Done when** both lobes are carried at the least ε, and the pin comes out.

**Band.** P2: a desync at the least ε on one tangent crossing; it says the
march's records can disagree, which is worth tracing before it spreads.
