---
id: an-arc-split-into-several-rim-edges-on-one-circle-is-untried
kind: issue
title: A rounded outline's arc split into several rim edges on one circle is untried under either verb
status: open
opened: 2026-11-17
priority: P3
cost: E
---

Found by the band-stripfru lane (PR 7050) while pinning the chamfer over rounded outlines.

A rounded outline whose quarter arc is drawn as 2, 3 or 4 arcs of one circle extrudes to one wall face and one rim edge per circle. So `band_closed_mixed_chain_shapes::rounded_outlines_drawn_in_arc_pieces_chamfer_whole` carves each quarter as one link and builds at Pappus. No door available to a test today leaves a circle's arc as several rim edges on several faces of one surface.

Such a chain would meet two links on one support surface at a valence-2 vertex inside a mixed chain. Both the open and the closed door read the junction verdict (`battery::SupportPairs`, a support being its surface record) through `junction::admit`, which reads two consecutive links on two faces of one support pair as a crossing, and both carves carry the band through it as one face (`junction::carry_through`) under both verbs. So the case would take that move, whichever verb asks. It is untried rather than wrong.

The move is witnessed across a period cut rather than a cocircular split: `sweep::test_support::slot_on_a_post` (a three-arc post united with a block over its upper half) keeps the post's cut at `(1, 0, 1)` inside its top rim, and its open run, its whole top loop and `stadium_on_a_post`'s whole closed rim all carve one band face across it (`blend_junction_verdict::a_band_crossing_a_period_cut_carries_on_as_one_face`, `band_mixed_chain_across_a_cut`).

Trying it needs a fixture that leaves the split, such as a boolean or a lattice-drawn profile that keeps its pieces.
