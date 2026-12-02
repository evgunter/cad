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

Such a chain would meet two links on one support surface at a valence-2 vertex inside a mixed chain. Both the open and the closed door read the junction verdict (`battery::SupportPairs`, a support being its surface record) through `junction::admit`, which refuses two consecutive links on one support pair as `BlendError::SeamCrossing` under both verbs, with the recourse to request the whole closed rim (STRUT, `strut/blend-support-is-its-surface-record`). So the case would refuse today, typed, whichever verb asks. It is untried rather than wrong.

A public-door witness of the same refusal exists across a period cut rather than a cocircular split: `sweep::test_support::slot_on_a_post` (a three-arc post united with a block over its upper half) keeps the post's cut at `(1, 0, 1)` inside its top rim, and its open run, its whole top loop and `stadium_on_a_post`'s whole closed rim all refuse `SeamCrossing` there (`blend_junction_verdict::a_band_crossing_a_period_cut_refuses_at_the_cut`). The closed mixed rim's carve has no crossing move either, so requesting the whole rim does not build.

Building it needs a fixture that leaves the split, such as a boolean or a lattice-drawn profile that keeps its pieces, and then a carve that joins the pieces of one band across the split.
